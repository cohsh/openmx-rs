// Original source: source/TRAN_Main_Analysis.c.
// /**********************************************************************
//   TRAN_Main_Analysis.c:
//
//   TRAN_Main_Analysis.c is a subroutine to analyze transport properties
//   such as electronic transmission, current, eigen channel, and current
//   distribution in real space based on the colliear density functional
//   theories and the non-equilibrium Green's function method.
//
//   Log of TRAN_Main_Analysis.c:
//
//      11/Dec/2005  released by H.Kino
//      26/Feb/2006  modified by T.Ozaki
//      2/June/2015  integrated in OpenMX by T.Ozaki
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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    #[link_name = "port_fread"]
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_string2int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        nvals: ::core::ffi::c_int,
        strval: *mut *mut ::core::ffi::c_char,
        ivals: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;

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
    #[link_name = "port_MPI_Bcast"]
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn TRAN_Calc_CentGreen(
        w: dcomplex,
        nc: ::core::ffi::c_int,
        sigmaL: *mut dcomplex,
        sigmaR: *mut dcomplex,
        HCC: *mut dcomplex,
        SCC: *mut dcomplex,
        GC: *mut dcomplex,
    );
    fn TRAN_Calc_OneTransmission(
        nc: ::core::ffi::c_int,
        SigmaL_R: *mut dcomplex,
        SigmaL_A: *mut dcomplex,
        SigmaR_R: *mut dcomplex,
        SigmaR_A: *mut dcomplex,
        GC_R: *mut dcomplex,
        GC_A: *mut dcomplex,
        v1: *mut dcomplex,
        v2: *mut dcomplex,
        value: *mut dcomplex,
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
    fn TRAN_Calc_Sinv(NUM_c: ::core::ffi::c_int, SCC: *mut dcomplex, Sinv: *mut dcomplex);
    fn TRAN_Calc_CurrentDensity(
        NUM_c: ::core::ffi::c_int,
        GC: *mut dcomplex,
        SigmaL: *mut dcomplex,
        SigmaR: *mut dcomplex,
        VCC: *mut dcomplex,
        Sinv: *mut dcomplex,
        kvec: *mut ::core::ffi::c_double,
        fL: ::core::ffi::c_double,
        fR: ::core::ffi::c_double,
        Tran_current_energy_step: ::core::ffi::c_double,
        JLocSym: *mut *mut *mut ::core::ffi::c_double,
        JLocAsym: *mut *mut ::core::ffi::c_double,
        RhoNLNL: *mut *mut ::core::ffi::c_double,
        Jmat: *mut *mut *mut ::core::ffi::c_double,
    );
    fn TRAN_CDen_Main(
        NUM_c: ::core::ffi::c_int,
        MP: *mut ::core::ffi::c_int,
        JLocSym: *mut *mut *mut *mut ::core::ffi::c_double,
        JLocASym: *mut *mut *mut ::core::ffi::c_double,
        Rho: *mut *mut *mut ::core::ffi::c_double,
        Jmat: *mut *mut *mut *mut ::core::ffi::c_double,
        SCC: *mut dcomplex,
        TRAN_OffDiagonalCurrent: ::core::ffi::c_int,
    );
    fn MTRAN_EigenChannel(
        comm1: MPI_Comm,
        numprocs: ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        myid0: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ChemP_e: *mut ::core::ffi::c_double,
        NUM_c: ::core::ffi::c_int,
        NUM_e: *mut ::core::ffi::c_int,
        H00_e: *mut *mut *mut dcomplex,
        S00_e: *mut *mut dcomplex,
        H01_e: *mut *mut *mut dcomplex,
        S01_e: *mut *mut dcomplex,
        HCC: *mut *mut dcomplex,
        HCL: *mut *mut dcomplex,
        HCR: *mut *mut dcomplex,
        SCC: *mut dcomplex,
        SCL: *mut dcomplex,
        SCR: *mut dcomplex,
        tran_surfgreen_iteration_max: ::core::ffi::c_double,
        tran_surfgreen_eps: ::core::ffi::c_double,
        tran_transmission_energyrange: *mut ::core::ffi::c_double,
        TRAN_Channel_Nenergy: ::core::ffi::c_int,
        TRAN_Channel_energy: *mut ::core::ffi::c_double,
        TRAN_Channel_Num: ::core::ffi::c_int,
        kloop: ::core::ffi::c_int,
        TRAN_Channel_kpoint: *mut ::core::ffi::c_double,
        EChannel: *mut *mut *mut *mut dcomplex,
        eigentrans: *mut *mut *mut ::core::ffi::c_double,
        eigentrans_sum: *mut *mut ::core::ffi::c_double,
    );
    fn TRAN_Output_eigentrans_sum(
        TRAN_Channel_Nkpoint: ::core::ffi::c_int,
        TRAN_Channel_Nenergy: ::core::ffi::c_int,
        eigentrans_sum: *mut *mut *mut ::core::ffi::c_double,
    );
    fn TRAN_Output_ChannelCube(
        kloop: ::core::ffi::c_int,
        iw: ::core::ffi::c_int,
        ispin: ::core::ffi::c_int,
        orbit: ::core::ffi::c_int,
        NUM_c: ::core::ffi::c_int,
        TRAN_Channel_kpoint: *mut ::core::ffi::c_double,
        EChannel: *mut dcomplex,
        MP: *mut ::core::ffi::c_int,
        eigentrans: ::core::ffi::c_double,
        TRAN_Channel_energy: ::core::ffi::c_double,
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
pub struct ompi_status_public_t {
    pub MPI_SOURCE: ::core::ffi::c_int,
    pub MPI_TAG: ::core::ffi::c_int,
    pub MPI_ERROR: ::core::ffi::c_int,
    pub _cancelled: ::core::ffi::c_int,
    pub _ucount: size_t,
}
pub type MPI_Status = ompi_status_public_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type Type_Orbs_Grid = ::core::ffi::c_float;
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
pub const MPI_IN_PLACE: *mut ::core::ffi::c_void =
    1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;
pub const Shift_K_Point: ::core::ffi::c_double = 1.0e-12f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PrintLevel: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const BUFSIZE: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn TRAN_Main_Analysis(
    mut comm1: MPI_Comm,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
    mut Matomnum: ::core::ffi::c_int,
    mut M2G: *mut ::core::ffi::c_int,
    mut GridN_Atom: *mut ::core::ffi::c_int,
    mut GridListAtom: *mut *mut ::core::ffi::c_int,
    mut CellListAtom: *mut *mut ::core::ffi::c_int,
    mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid,
    mut TNumGrid: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut ii2: ::core::ffi::c_int = 0;
    let mut ii3: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut iw: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut kloop0: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut k_op: ::core::ffi::c_int = 0;
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut myworld2: ::core::ffi::c_int = 0;
    let mut parallel_mode: ::core::ffi::c_int = 0;
    let mut num_kloop0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myid_tmp: ::core::ffi::c_int = 0;
    let mut numprocs_tmp: ::core::ffi::c_int = 0;
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut op_flag: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut T_op_flag: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_k_ID: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut T_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut T_IGrids2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_IGrids3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut Num_Comm_World2: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_ID2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID2: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut MPI_CommWD2: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut eigentrans: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut eigentrans_sum: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut EChannel: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut *mut dcomplex>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut comm_tmp: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut fnameout: [::core::ffi::c_char; 100] = [0; 100];
    MPI_Comm_size(comm1, &raw mut numprocs0);
    MPI_Comm_rank(comm1, &raw mut myid0);
    if myid0 == Host_ID {
        'port_c_scope_34827: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Welcome to TRAN_Main_Analysis.                        \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This is a post-processing code of OpenMX to analyze   \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" transport properties such as electronic transmission, \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" current, eigen channel, and current distribution in   \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" real space based on NEGF.                             \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Copyright (C), 2002-2026, H. Kino and T. Ozaki        \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" TRAN_Main_Analysis comes with ABSOLUTELY NO WARRANTY. \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This is free software, and you are welcome to         \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" redistribute it under the constitution of the GNU-GPL.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    MTRAN_Input_Sys(
        argc,
        *argv.offset(1 as ::core::ffi::c_int as isize),
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::tran_interpolate,
        &raw mut CGlobals::interpolate_filename1 as *mut ::core::ffi::c_char,
        &raw mut CGlobals::interpolate_filename2 as *mut ::core::ffi::c_char,
        &raw mut CGlobals::tranbfilename as *mut ::core::ffi::c_char,
    );
    MTRAN_Read_Tran_HS(
        comm1,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::tranbfilename as *mut ::core::ffi::c_char,
        b"tranb\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    MTRAN_Input(
        comm1,
        argc,
        *argv.offset(1 as ::core::ffi::c_int as isize),
        &raw mut CGlobals::ChemP_e as *mut ::core::ffi::c_double,
        &raw mut CGlobals::TRAN_TKspace_grid2,
        &raw mut CGlobals::TRAN_TKspace_grid3,
        &raw mut CGlobals::SpinP_switch2,
        &raw mut CGlobals::E_Temp,
        &raw mut CGlobals::tran_surfgreen_iteration_max,
        &raw mut CGlobals::tran_surfgreen_eps,
        &raw mut CGlobals::tran_transmission_on,
        &raw mut CGlobals::tran_transmission_energyrange as *mut ::core::ffi::c_double,
        &raw mut CGlobals::tran_transmission_energydiv,
        &raw mut CGlobals::tran_transmission,
    );
    if CGlobals::SpinP_switch != CGlobals::SpinP_switch2 {
        'port_c_scope_27040: {
            printf(b"SpinP_switch conflicts\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
            printf(
                b"SpinP_switch=%d  SpinP_switch2=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::SpinP_switch,
                CGlobals::SpinP_switch2,
            );
            fflush(CGlobals::stdout);
            exit(0 as ::core::ffi::c_int);
        }
    }
    MTRAN_Allocate_HS(
        CGlobals::NUM_c,
        &raw mut CGlobals::NUM_e as *mut ::core::ffi::c_int,
        CGlobals::SpinP_switch,
    );
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_21813: {
            CGlobals::current = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_TKspace_grid2 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_21815: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_26091: {
                        let fresh0 = &raw mut *CGlobals::current.offset(i2 as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_TKspace_grid3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_26093: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_26097: {
                                    let fresh1 = &raw mut *(*CGlobals::current.offset(i2 as isize))
                                        .offset(i3 as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                i3 += 1;
                            }
                        }
                    }
                    i2 += 1;
                }
            }
            op_flag = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_TKspace_grid2 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_21817: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_26026: {
                        let fresh2 = &raw mut *op_flag.offset(i2 as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_TKspace_grid3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_26028: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_26032: {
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
            'port_c_scope_21818: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_25915: {
                        'port_c_scope_25916: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_25920: {
                                    if *(*op_flag.offset(i2 as isize)).offset(i3 as isize)
                                        < 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_25923: {
                                            if CGlobals::TRAN_TKspace_grid2
                                                - 1 as ::core::ffi::c_int
                                                - i2
                                                == i2
                                                && CGlobals::TRAN_TKspace_grid3
                                                    - 1 as ::core::ffi::c_int
                                                    - i3
                                                    == i3
                                            {
                                                'port_c_scope_25926: {
                                                    *(*op_flag.offset(i2 as isize))
                                                        .offset(i3 as isize) =
                                                        1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_25927: {
                                                    *(*op_flag.offset(i2 as isize))
                                                        .offset(i3 as isize) =
                                                        2 as ::core::ffi::c_int;
                                                    *(*op_flag.offset(
                                                        (CGlobals::TRAN_TKspace_grid2
                                                            - 1 as ::core::ffi::c_int
                                                            - i2)
                                                            as isize,
                                                    ))
                                                    .offset(
                                                        (CGlobals::TRAN_TKspace_grid3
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
            'port_c_scope_21820: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_25871: {
                        'port_c_scope_25872: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_25876: {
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
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            T_KGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            T_IGrids2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            T_IGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            T_op_flag = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            T_k_ID = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_21828: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_25660: {
                        k2 = -0.5f64
                            + (2.0f64 * i2 as ::core::ffi::c_double + 1.0f64)
                                / (2.0f64 * CGlobals::TRAN_TKspace_grid2 as ::core::ffi::c_double)
                            + Shift_K_Point;
                        'port_c_scope_25662: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_25666: {
                                    k3 = -0.5f64
                                        + (2.0f64 * i3 as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64
                                                * CGlobals::TRAN_TKspace_grid3
                                                    as ::core::ffi::c_double)
                                        - Shift_K_Point;
                                    if (0 as ::core::ffi::c_int)
                                        < *(*op_flag.offset(i2 as isize)).offset(i3 as isize)
                                    {
                                        'port_c_scope_25670: {
                                            *T_KGrids2.offset(T_knum as isize) = k2;
                                            *T_KGrids3.offset(T_knum as isize) = k3;
                                            *T_IGrids2.offset(T_knum as isize) = i2;
                                            *T_IGrids3.offset(T_knum as isize) = i3;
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
                'port_c_scope_25313: {
                    parallel_mode = 0 as ::core::ffi::c_int;
                    'port_c_scope_25468: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs0 {
                            'port_c_scope_25550: {
                                tmp = T_knum as ::core::ffi::c_double
                                    / numprocs0 as ::core::ffi::c_double;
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
                                'port_c_scope_25556: {
                                    k = S_knum;
                                    while k <= E_knum {
                                        'port_c_scope_25560: {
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
                    S_knum =
                        (myid0 as ::core::ffi::c_double * (tmp + 1.0e-12f64)) as ::core::ffi::c_int;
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
                'port_c_scope_25314: {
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
                    'port_c_scope_25327: {
                        k = 0 as ::core::ffi::c_int;
                        while k < T_knum {
                            'port_c_scope_25331: {
                                *T_k_ID.offset(k as isize) =
                                    *Comm_World_StartID1.offset(k as isize);
                            }
                            k += 1;
                        }
                    }
                }
            }
            if fabs(
                CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize],
            ) < 0.000001f64
            {
                CGlobals::TRAN_CurrentDensity = 0 as ::core::ffi::c_int;
            }
            CGlobals::JLocSym = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            CGlobals::Jmat = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            CGlobals::JLocASym = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            CGlobals::RhoNL = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_21835: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_24863: {
                        let fresh3 = &raw mut *CGlobals::JLocSym.offset(k as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_24865: {
                            iside = 0 as ::core::ffi::c_int;
                            while iside < 3 as ::core::ffi::c_int {
                                'port_c_scope_25115: {
                                    let fresh4 = &raw mut *(*CGlobals::JLocSym.offset(k as isize))
                                        .offset(iside as isize);
                                    *fresh4 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::NUM_c as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_25117: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::NUM_c {
                                            'port_c_scope_25121: {
                                                let fresh5 = &raw mut *(*(*CGlobals::JLocSym
                                                    .offset(k as isize))
                                                .offset(iside as isize))
                                                .offset(i as isize);
                                                *fresh5 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(CGlobals::NUM_c as size_t),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_25123: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::NUM_c {
                                                        *(*(*(*CGlobals::JLocSym
                                                            .offset(k as isize))
                                                        .offset(iside as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                iside += 1;
                            }
                        }
                        let fresh6 = &raw mut *CGlobals::Jmat.offset(k as isize);
                        *fresh6 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_24867: {
                            iside = 0 as ::core::ffi::c_int;
                            while iside < 2 as ::core::ffi::c_int {
                                'port_c_scope_25001: {
                                    let fresh7 = &raw mut *(*CGlobals::Jmat.offset(k as isize))
                                        .offset(iside as isize);
                                    *fresh7 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::NUM_c as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_25003: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::NUM_c {
                                            'port_c_scope_25007: {
                                                let fresh8 = &raw mut *(*(*CGlobals::Jmat
                                                    .offset(k as isize))
                                                .offset(iside as isize))
                                                .offset(i as isize);
                                                *fresh8 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(CGlobals::NUM_c as size_t),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_25009: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::NUM_c {
                                                        *(*(*(*CGlobals::Jmat
                                                            .offset(k as isize))
                                                        .offset(iside as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                iside += 1;
                            }
                        }
                        let fresh9 = &raw mut *CGlobals::JLocASym.offset(k as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::NUM_c as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        let fresh10 = &raw mut *CGlobals::RhoNL.offset(k as isize);
                        *fresh10 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::NUM_c as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_24870: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::NUM_c {
                                'port_c_scope_24874: {
                                    let fresh11 = &raw mut *(*CGlobals::JLocASym
                                        .offset(k as isize))
                                    .offset(i as isize);
                                    *fresh11 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(CGlobals::NUM_c as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    let fresh12 = &raw mut *(*CGlobals::RhoNL.offset(k as isize))
                                        .offset(i as isize);
                                    *fresh12 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(CGlobals::NUM_c as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_24877: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::NUM_c {
                                            'port_c_scope_24881: {
                                                *(*(*CGlobals::JLocASym.offset(k as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                                *(*(*CGlobals::RhoNL.offset(k as isize))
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
                    }
                    k += 1;
                }
            }
            if myid0 == Host_ID {
                printf(b"\n  calculating...\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fflush(CGlobals::stdout);
            MPI_Barrier(comm1);
            'port_c_scope_21839: {
                kloop0 = 0 as ::core::ffi::c_int;
                while kloop0 < num_kloop0 {
                    'port_c_scope_21843: {
                        kloop = S_knum + kloop0;
                        k2 = *T_KGrids2.offset(kloop as isize);
                        k3 = *T_KGrids3.offset(kloop as isize);
                        i2 = *T_IGrids2.offset(kloop as isize);
                        i3 = *T_IGrids3.offset(kloop as isize);
                        k_op = *T_op_flag.offset(kloop as isize);
                        printf(
                            b"  myid0=%5d num_kloop0=%2d kloop0=%2d i2=%2d i3=%2d  k2=%8.4f k3=%8.4f\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            num_kloop0,
                            kloop0,
                            myid0,
                            i2,
                            i3,
                            k2,
                            k3,
                        );
                        fflush(CGlobals::stdout);
                        if parallel_mode != 0 {
                            'port_c_scope_24722: {
                                comm_tmp = *MPI_CommWD1.offset(myworld1 as isize);
                                numprocs_tmp = numprocs1;
                                myid_tmp = myid1;
                            }
                        } else {
                            'port_c_scope_24723: {
                                comm_tmp = comm1;
                                numprocs_tmp = 1 as ::core::ffi::c_int;
                                myid_tmp = 0 as ::core::ffi::c_int;
                            }
                        }
                        MTRAN_Set_SurfOverlap(
                            b"left\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            k2,
                            k3,
                            CGlobals::SpinP_switch,
                            &raw mut CGlobals::atomnum_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::OLP_e
                                as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            &raw mut CGlobals::H_e
                                as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            &raw mut CGlobals::SpeciesNum_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::WhatSpecies_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::Spe_Total_CNO_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::FNAN_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::natn_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::ncn_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::atv_ijk_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::S01_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H00_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut *mut dcomplex,
                            CGlobals::tran_bias_apply,
                            &raw mut CGlobals::tran_biasvoltage_e as *mut ::core::ffi::c_double,
                        );
                        MTRAN_Set_SurfOverlap(
                            b"right\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            k2,
                            k3,
                            CGlobals::SpinP_switch,
                            &raw mut CGlobals::atomnum_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::OLP_e
                                as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            &raw mut CGlobals::H_e
                                as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            &raw mut CGlobals::SpeciesNum_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::WhatSpecies_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::Spe_Total_CNO_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::FNAN_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::natn_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::ncn_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::atv_ijk_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::S01_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H00_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut *mut dcomplex,
                            CGlobals::tran_bias_apply,
                            &raw mut CGlobals::tran_biasvoltage_e as *mut ::core::ffi::c_double,
                        );
                        MTRAN_Set_CentOverlap(
                            3 as ::core::ffi::c_int,
                            CGlobals::SpinP_switch,
                            k2,
                            k3,
                            CGlobals::NUM_c,
                            &raw mut CGlobals::NUM_e as *mut ::core::ffi::c_int,
                            CGlobals::H,
                            CGlobals::OLP,
                            CGlobals::atomnum,
                            &raw mut CGlobals::atomnum_e as *mut ::core::ffi::c_int,
                            CGlobals::WhatSpecies,
                            &raw mut CGlobals::WhatSpecies_e as *mut *mut ::core::ffi::c_int,
                            CGlobals::Spe_Total_CNO,
                            &raw mut CGlobals::Spe_Total_CNO_e as *mut *mut ::core::ffi::c_int,
                            CGlobals::FNAN,
                            CGlobals::natn,
                            CGlobals::ncn,
                            CGlobals::atv_ijk,
                            CGlobals::TRAN_region,
                            CGlobals::TRAN_Original_Id,
                        );
                        MTRAN_Transmission(
                            comm_tmp,
                            numprocs_tmp,
                            myid_tmp,
                            CGlobals::SpinP_switch,
                            &raw mut CGlobals::ChemP_e as *mut ::core::ffi::c_double,
                            CGlobals::NUM_c,
                            &raw mut CGlobals::NUM_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::H00_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::S01_e as *mut *mut dcomplex,
                            CGlobals::HCC,
                            CGlobals::HCL,
                            CGlobals::HCR,
                            CGlobals::SCC,
                            CGlobals::SCL,
                            CGlobals::SCR,
                            CGlobals::tran_surfgreen_iteration_max as ::core::ffi::c_double,
                            CGlobals::tran_surfgreen_eps,
                            &raw mut CGlobals::tran_transmission_energyrange
                                as *mut ::core::ffi::c_double,
                            CGlobals::tran_transmission_energydiv,
                            *(*CGlobals::tran_transmission.offset(i2 as isize)).offset(i3 as isize),
                        );
                        MTRAN_Current(
                            comm_tmp,
                            numprocs_tmp,
                            myid_tmp,
                            CGlobals::SpinP_switch,
                            &raw mut CGlobals::ChemP_e as *mut ::core::ffi::c_double,
                            CGlobals::E_Temp,
                            CGlobals::NUM_c,
                            &raw mut CGlobals::NUM_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::H00_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::S01_e as *mut *mut dcomplex,
                            CGlobals::HCC,
                            CGlobals::HCL,
                            CGlobals::HCR,
                            CGlobals::SCC,
                            CGlobals::SCL,
                            CGlobals::SCR,
                            CGlobals::tran_surfgreen_iteration_max as ::core::ffi::c_double,
                            CGlobals::tran_surfgreen_eps,
                            *(*CGlobals::current.offset(i2 as isize)).offset(i3 as isize),
                            k2,
                            k3,
                        );
                        ii2 = CGlobals::TRAN_TKspace_grid2 - 1 as ::core::ffi::c_int - i2;
                        ii3 = CGlobals::TRAN_TKspace_grid3 - 1 as ::core::ffi::c_int - i3;
                        'port_c_scope_21860: {
                            k = 0 as ::core::ffi::c_int;
                            while k <= 1 as ::core::ffi::c_int {
                                'port_c_scope_21918: {
                                    'port_c_scope_21919: {
                                        iw = 0 as ::core::ffi::c_int;
                                        while iw < CGlobals::tran_transmission_energydiv {
                                            'port_c_scope_21923: {
                                                (*(*(*(*CGlobals::tran_transmission
                                                    .offset(ii2 as isize))
                                                .offset(ii3 as isize))
                                                .offset(k as isize))
                                                .offset(iw as isize))
                                                .r = (*(*(*(*CGlobals::tran_transmission
                                                    .offset(i2 as isize))
                                                .offset(i3 as isize))
                                                .offset(k as isize))
                                                .offset(iw as isize))
                                                .r;
                                                (*(*(*(*CGlobals::tran_transmission
                                                    .offset(ii2 as isize))
                                                .offset(ii3 as isize))
                                                .offset(k as isize))
                                                .offset(iw as isize))
                                                .i = (*(*(*(*CGlobals::tran_transmission
                                                    .offset(i2 as isize))
                                                .offset(i3 as isize))
                                                .offset(k as isize))
                                                .offset(iw as isize))
                                                .i;
                                            }
                                            iw += 1;
                                        }
                                    }
                                }
                                k += 1;
                            }
                        }
                        *(*(*CGlobals::current.offset(ii2 as isize)).offset(ii3 as isize))
                            .offset(0 as ::core::ffi::c_int as isize) =
                            *(*(*CGlobals::current.offset(i2 as isize)).offset(i3 as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                        *(*(*CGlobals::current.offset(ii2 as isize)).offset(ii3 as isize))
                            .offset(1 as ::core::ffi::c_int as isize) =
                            *(*(*CGlobals::current.offset(i2 as isize)).offset(i3 as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                    }
                    kloop0 += 1;
                }
            }
        }
    }
    'port_c_scope_9436: {
        k = 0 as ::core::ffi::c_int;
        while k < T_knum {
            'port_c_scope_21669: {
                ID = *T_k_ID.offset(k as isize);
                i2 = *T_IGrids2.offset(k as isize);
                i3 = *T_IGrids3.offset(k as isize);
                ii2 = CGlobals::TRAN_TKspace_grid2 - 1 as ::core::ffi::c_int - i2;
                ii3 = CGlobals::TRAN_TKspace_grid3 - 1 as ::core::ffi::c_int - i3;
                MPI_Bcast(
                    *(*CGlobals::current.offset(i2 as isize)).offset(i3 as isize)
                        as *mut ::core::ffi::c_void,
                    2 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    comm1,
                );
                MPI_Barrier(comm1);
                *(*(*CGlobals::current.offset(ii2 as isize)).offset(ii3 as isize))
                    .offset(0 as ::core::ffi::c_int as isize) =
                    *(*(*CGlobals::current.offset(i2 as isize)).offset(i3 as isize))
                        .offset(0 as ::core::ffi::c_int as isize);
                *(*(*CGlobals::current.offset(ii2 as isize)).offset(ii3 as isize))
                    .offset(1 as ::core::ffi::c_int as isize) =
                    *(*(*CGlobals::current.offset(i2 as isize)).offset(i3 as isize))
                        .offset(1 as ::core::ffi::c_int as isize);
            }
            k += 1;
        }
    }
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_20770: {
            MPI_Barrier(comm1);
            if myid0 == Host_ID {
                printf(b"\nTransmission:  files\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fflush(CGlobals::stdout);
            MPI_Barrier(comm1);
            'port_c_scope_20775: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_20779: {
                        ID = *T_k_ID.offset(k as isize);
                        k2 = *T_KGrids2.offset(k as isize);
                        k3 = *T_KGrids3.offset(k as isize);
                        i2 = *T_IGrids2.offset(k as isize);
                        i3 = *T_IGrids3.offset(k as isize);
                        ii2 = CGlobals::TRAN_TKspace_grid2 - 1 as ::core::ffi::c_int - i2;
                        ii3 = CGlobals::TRAN_TKspace_grid3 - 1 as ::core::ffi::c_int - i3;
                        sprintf(
                            &raw mut fnameout as *mut ::core::ffi::c_char,
                            b"%s%s.tran%i_%i\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            i2,
                            i3,
                        );
                        MTRAN_Output_Transmission(
                            comm1,
                            ID,
                            &raw mut fnameout as *mut ::core::ffi::c_char,
                            k2,
                            k3,
                            CGlobals::SpinP_switch,
                            CGlobals::tran_transmission_energydiv,
                            &raw mut CGlobals::tran_transmission_energyrange
                                as *mut ::core::ffi::c_double,
                            *(*CGlobals::tran_transmission.offset(i2 as isize)).offset(i3 as isize),
                        );
                        if i2 != ii2 || i3 != ii3 {
                            'port_c_scope_20791: {
                                sprintf(
                                    &raw mut fnameout as *mut ::core::ffi::c_char,
                                    b"%s%s.tran%i_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    ii2,
                                    ii3,
                                );
                                MTRAN_Output_Transmission(
                                    comm1,
                                    ID,
                                    &raw mut fnameout as *mut ::core::ffi::c_char,
                                    -k2,
                                    -k3,
                                    CGlobals::SpinP_switch,
                                    CGlobals::tran_transmission_energydiv,
                                    &raw mut CGlobals::tran_transmission_energyrange
                                        as *mut ::core::ffi::c_double,
                                    *(*CGlobals::tran_transmission.offset(ii2 as isize))
                                        .offset(ii3 as isize),
                                );
                            }
                        }
                    }
                    k += 1;
                }
            }
        }
    }
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_19924: {
            MPI_Barrier(comm1);
            if myid0 == Host_ID {
                printf(b"\nCurrent:  file\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fflush(CGlobals::stdout);
            MPI_Barrier(comm1);
            sprintf(
                &raw mut fnameout as *mut ::core::ffi::c_char,
                b"%s%s.current\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            MTRAN_Output_Current(
                comm1,
                &raw mut fnameout as *mut ::core::ffi::c_char,
                CGlobals::TRAN_TKspace_grid2,
                CGlobals::TRAN_TKspace_grid3,
                CGlobals::SpinP_switch,
                CGlobals::current,
            );
            if myid0 == Host_ID {
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fflush(CGlobals::stdout);
        }
    }
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_18585: {
            MPI_Barrier(comm1);
            if myid0 == Host_ID {
                printf(b"\nConductance:  file\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fflush(CGlobals::stdout);
            MPI_Barrier(comm1);
            sprintf(
                &raw mut fnameout as *mut ::core::ffi::c_char,
                b"%s%s.conductance\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            MTRAN_Output_Conductance(
                comm1,
                &raw mut fnameout as *mut ::core::ffi::c_char,
                T_k_ID,
                T_knum,
                CGlobals::TRAN_TKspace_grid2,
                CGlobals::TRAN_TKspace_grid3,
                T_IGrids2,
                T_IGrids3,
                T_KGrids2,
                T_KGrids3,
                CGlobals::SpinP_switch,
                CGlobals::tran_transmission_energydiv,
                &raw mut CGlobals::tran_transmission_energyrange as *mut ::core::ffi::c_double,
                CGlobals::tran_transmission,
            );
            if myid0 == Host_ID {
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fflush(CGlobals::stdout);
        }
    }
    if CGlobals::TRAN_CurrentDensity == 1 as ::core::ffi::c_int {
        'port_c_scope_18054: {
            if myid0 == Host_ID {
                printf(b"\nCurrentdensity:  file\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fflush(CGlobals::stdout);
            MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            MTRAN_Set_MP(
                1 as ::core::ffi::c_int,
                CGlobals::atomnum,
                CGlobals::WhatSpecies,
                CGlobals::Spe_Total_CNO,
                &raw mut i,
                MP,
            );
            'port_c_scope_18059: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_18103: {
                        'port_c_scope_18104: {
                            iside = 0 as ::core::ffi::c_int;
                            while iside < 3 as ::core::ffi::c_int {
                                'port_c_scope_18406: {
                                    'port_c_scope_18407: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::NUM_c {
                                            'port_c_scope_18411: {
                                                'port_c_scope_18412: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::NUM_c {
                                                        'port_c_scope_18457: {
                                                            *(*(*(*CGlobals::JLocSym.offset(k as isize))
                                                                .offset(iside as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*CGlobals::JLocSym
                                                                .offset(k as isize))
                                                            .offset(iside as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                / (CGlobals::TRAN_TKspace_grid2
                                                                    * CGlobals::TRAN_TKspace_grid3)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                MPI_Allreduce(
                                                    MPI_IN_PLACE,
                                                    *(*(*CGlobals::JLocSym.offset(k as isize))
                                                        .offset(iside as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                    CGlobals::NUM_c,
                                                    &raw mut CGlobals::ompi_mpi_dblprec
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    &raw mut CGlobals::ompi_mpi_op_sum
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Op,
                                                    comm1,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                iside += 1;
                            }
                        }
                        'port_c_scope_18105: {
                            iside = 0 as ::core::ffi::c_int;
                            while iside < 2 as ::core::ffi::c_int {
                                'port_c_scope_18283: {
                                    'port_c_scope_18284: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::NUM_c {
                                            'port_c_scope_18288: {
                                                'port_c_scope_18289: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::NUM_c {
                                                        'port_c_scope_18334: {
                                                            *(*(*(*CGlobals::Jmat.offset(k as isize))
                                                                .offset(iside as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*CGlobals::Jmat
                                                                .offset(k as isize))
                                                            .offset(iside as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                / (CGlobals::TRAN_TKspace_grid2
                                                                    * CGlobals::TRAN_TKspace_grid3)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                MPI_Allreduce(
                                                    MPI_IN_PLACE,
                                                    *(*(*CGlobals::Jmat.offset(k as isize))
                                                        .offset(iside as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                    CGlobals::NUM_c,
                                                    &raw mut CGlobals::ompi_mpi_dblprec
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    &raw mut CGlobals::ompi_mpi_op_sum
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Op,
                                                    comm1,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                iside += 1;
                            }
                        }
                        'port_c_scope_18106: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::NUM_c {
                                'port_c_scope_18110: {
                                    'port_c_scope_18111: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::NUM_c {
                                            'port_c_scope_18189: {
                                                *(*(*CGlobals::JLocASym.offset(k as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize) = *(*(*CGlobals::JLocASym
                                                    .offset(k as isize))
                                                .offset(i as isize))
                                                .offset(j as isize)
                                                    / (CGlobals::TRAN_TKspace_grid2
                                                        * CGlobals::TRAN_TKspace_grid3)
                                                        as ::core::ffi::c_double;
                                                *(*(*CGlobals::RhoNL.offset(k as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize) = *(*(*CGlobals::RhoNL
                                                    .offset(k as isize))
                                                .offset(i as isize))
                                                .offset(j as isize)
                                                    / (CGlobals::TRAN_TKspace_grid2
                                                        * CGlobals::TRAN_TKspace_grid3)
                                                        as ::core::ffi::c_double;
                                            }
                                            j += 1;
                                        }
                                    }
                                    MPI_Allreduce(
                                        MPI_IN_PLACE,
                                        *(*CGlobals::JLocASym.offset(k as isize)).offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                        CGlobals::NUM_c,
                                        &raw mut CGlobals::ompi_mpi_dblprec
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        &raw mut CGlobals::ompi_mpi_op_sum
                                            as *mut ::core::ffi::c_void
                                            as MPI_Op,
                                        comm1,
                                    );
                                    MPI_Allreduce(
                                        MPI_IN_PLACE,
                                        *(*CGlobals::RhoNL.offset(k as isize)).offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                        CGlobals::NUM_c,
                                        &raw mut CGlobals::ompi_mpi_dblprec
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        &raw mut CGlobals::ompi_mpi_op_sum
                                            as *mut ::core::ffi::c_void
                                            as MPI_Op,
                                        comm1,
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            TRAN_CDen_Main(
                CGlobals::NUM_c,
                MP,
                CGlobals::JLocSym,
                CGlobals::JLocASym,
                CGlobals::RhoNL,
                CGlobals::Jmat,
                CGlobals::SCC,
                CGlobals::TRAN_OffDiagonalCurrent,
            );
            free(MP as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_9441: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_17836: {
                'port_c_scope_17837: {
                    iside = 0 as ::core::ffi::c_int;
                    while iside < 3 as ::core::ffi::c_int {
                        'port_c_scope_17988: {
                            'port_c_scope_17989: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::NUM_c {
                                    'port_c_scope_18008: {
                                        free(
                                            *(*(*CGlobals::JLocSym.offset(k as isize))
                                                .offset(iside as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::JLocSym.offset(k as isize)).offset(iside as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        iside += 1;
                    }
                }
                free(*CGlobals::JLocSym.offset(k as isize) as *mut ::core::ffi::c_void);
                'port_c_scope_17839: {
                    iside = 0 as ::core::ffi::c_int;
                    while iside < 2 as ::core::ffi::c_int {
                        'port_c_scope_17919: {
                            'port_c_scope_17920: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::NUM_c {
                                    'port_c_scope_17940: {
                                        free(
                                            *(*(*CGlobals::Jmat.offset(k as isize))
                                                .offset(iside as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(*(*CGlobals::Jmat.offset(k as isize)).offset(iside as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        iside += 1;
                    }
                }
                free(*CGlobals::Jmat.offset(k as isize) as *mut ::core::ffi::c_void);
                'port_c_scope_17841: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::NUM_c {
                        'port_c_scope_17867: {
                            free(*(*CGlobals::JLocASym.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*CGlobals::RhoNL.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*CGlobals::JLocASym.offset(k as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::RhoNL.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::JLocSym as *mut ::core::ffi::c_void);
    free(CGlobals::Jmat as *mut ::core::ffi::c_void);
    free(CGlobals::JLocASym as *mut ::core::ffi::c_void);
    free(CGlobals::RhoNL as *mut ::core::ffi::c_void);
    if CGlobals::TRAN_Channel_Nenergy * CGlobals::TRAN_Channel_Nkpoint <= 0 as ::core::ffi::c_int {
        CGlobals::TRAN_Channel = 0 as ::core::ffi::c_int;
    }
    if CGlobals::TRAN_Channel == 1 as ::core::ffi::c_int {
        'port_c_scope_11063: {
            if myid0 == Host_ID {
                'port_c_scope_17756: {
                    printf(
                        b"\n**************************************************\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b" Calculation of transmission eigenchannels starts\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"**************************************************\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"  File index : %s.traneval#k_#E_#spin %s.tranevec#k_#E_#spin \n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                }
            }
            fflush(CGlobals::stdout);
            MPI_Barrier(comm1);
            eigentrans = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nkpoint as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            eigentrans_sum = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nkpoint as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            EChannel = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nkpoint as size_t),
            ) as *mut *mut *mut *mut *mut dcomplex;
            'port_c_scope_11070: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_17360: {
                        let fresh13 = &raw mut *eigentrans.offset(kloop as isize);
                        *fresh13 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_Channel_Nenergy as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        let fresh14 = &raw mut *eigentrans_sum.offset(kloop as isize);
                        *fresh14 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_Channel_Nenergy as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        let fresh15 = &raw mut *EChannel.offset(kloop as isize);
                        *fresh15 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_Channel_Nenergy as size_t),
                        ) as *mut *mut *mut *mut dcomplex;
                        'port_c_scope_17364: {
                            iw = 0 as ::core::ffi::c_int;
                            while iw < CGlobals::TRAN_Channel_Nenergy {
                                'port_c_scope_17368: {
                                    let fresh16 = &raw mut *(*eigentrans.offset(kloop as isize))
                                        .offset(iw as isize);
                                    *fresh16 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    let fresh17 = &raw mut *(*eigentrans_sum
                                        .offset(kloop as isize))
                                    .offset(iw as isize);
                                    *fresh17 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    let fresh18 = &raw mut *(*EChannel.offset(kloop as isize))
                                        .offset(iw as isize);
                                    *fresh18 = malloc(
                                        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut dcomplex;
                                    'port_c_scope_17372: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                            'port_c_scope_17376: {
                                                let fresh19 = &raw mut *(*(*eigentrans
                                                    .offset(kloop as isize))
                                                .offset(iw as isize))
                                                .offset(k as isize);
                                                *fresh19 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            (CGlobals::TRAN_Channel_Num + 1 as ::core::ffi::c_int) as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                *(*(*eigentrans_sum.offset(kloop as isize))
                                                    .offset(iw as isize))
                                                .offset(k as isize) = 0.0f64;
                                                let fresh20 = &raw mut *(*(*EChannel
                                                    .offset(kloop as isize))
                                                .offset(iw as isize))
                                                .offset(k as isize);
                                                *fresh20 = malloc(
                                                    (::core::mem::size_of::<*mut dcomplex>()
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (CGlobals::TRAN_Channel_Num
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut dcomplex;
                                                'port_c_scope_17380: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::TRAN_Channel_Num
                                                        + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_17384: {
                                                            *(*(*(*eigentrans
                                                                .offset(kloop as isize))
                                                            .offset(iw as isize))
                                                            .offset(k as isize))
                                                            .offset(i as isize) = 0.0f64;
                                                            let fresh21 =
                                                                &raw mut *(*(*(*EChannel
                                                                    .offset(kloop as isize))
                                                                .offset(iw as isize))
                                                                .offset(k as isize))
                                                                .offset(i as isize);
                                                            *fresh21 = malloc(
                                                                (::core::mem::size_of::<dcomplex>()
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        CGlobals::NUM_c as size_t,
                                                                    ),
                                                            )
                                                                as *mut dcomplex;
                                                            'port_c_scope_17387: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < CGlobals::NUM_c {
                                                                    'port_c_scope_17391: {
                                                                        (*(*(*(*(*EChannel
                                                                            .offset(
                                                                                kloop as isize,
                                                                            ))
                                                                        .offset(iw as isize))
                                                                        .offset(k as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .r = 0.0f64;
                                                                        (*(*(*(*(*EChannel
                                                                            .offset(
                                                                                kloop as isize,
                                                                            ))
                                                                        .offset(iw as isize))
                                                                        .offset(k as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .i = 0.0f64;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                iw += 1;
                            }
                        }
                    }
                    kloop += 1;
                }
            }
            free(T_k_ID as *mut ::core::ffi::c_void);
            T_k_ID = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nkpoint as size_t),
            ) as *mut ::core::ffi::c_int;
            if numprocs0 < CGlobals::TRAN_Channel_Nkpoint {
                'port_c_scope_16977: {
                    parallel_mode = 0 as ::core::ffi::c_int;
                    'port_c_scope_17148: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs0 {
                            'port_c_scope_17232: {
                                tmp = CGlobals::TRAN_Channel_Nkpoint as ::core::ffi::c_double
                                    / numprocs0 as ::core::ffi::c_double;
                                S_knum = (ID as ::core::ffi::c_double * (tmp + 1.0e-12f64))
                                    as ::core::ffi::c_int;
                                E_knum = ((ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    * (tmp + 1.0e-12f64))
                                    as ::core::ffi::c_int
                                    - 1 as ::core::ffi::c_int;
                                if ID == numprocs0 - 1 as ::core::ffi::c_int {
                                    E_knum =
                                        CGlobals::TRAN_Channel_Nkpoint - 1 as ::core::ffi::c_int;
                                }
                                if E_knum < 0 as ::core::ffi::c_int {
                                    E_knum = 0 as ::core::ffi::c_int;
                                }
                                'port_c_scope_17238: {
                                    k = S_knum;
                                    while k <= E_knum {
                                        'port_c_scope_17242: {
                                            *T_k_ID.offset(k as isize) = ID;
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            ID += 1;
                        }
                    }
                    tmp = CGlobals::TRAN_Channel_Nkpoint as ::core::ffi::c_double
                        / numprocs0 as ::core::ffi::c_double;
                    S_knum =
                        (myid0 as ::core::ffi::c_double * (tmp + 1.0e-12f64)) as ::core::ffi::c_int;
                    E_knum = ((myid0 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                        * (tmp + 1.0e-12f64)) as ::core::ffi::c_int
                        - 1 as ::core::ffi::c_int;
                    if myid0 == numprocs0 - 1 as ::core::ffi::c_int {
                        E_knum = CGlobals::TRAN_Channel_Nkpoint - 1 as ::core::ffi::c_int;
                    }
                    if E_knum < 0 as ::core::ffi::c_int {
                        E_knum = 0 as ::core::ffi::c_int;
                    }
                    num_kloop0 = E_knum - S_knum + 1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_16978: {
                    parallel_mode = 1 as ::core::ffi::c_int;
                    num_kloop0 = 1 as ::core::ffi::c_int;
                    Num_Comm_World2 = CGlobals::TRAN_Channel_Nkpoint;
                    NPROCS_ID2 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs0 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    Comm_World2 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs0 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    NPROCS_WD2 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(Num_Comm_World2 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    Comm_World_StartID2 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(Num_Comm_World2 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    MPI_CommWD2 = malloc(
                        (::core::mem::size_of::<MPI_Comm>() as size_t)
                            .wrapping_mul(Num_Comm_World2 as size_t),
                    ) as *mut MPI_Comm;
                    Make_Comm_Worlds(
                        comm1,
                        myid0,
                        numprocs0,
                        Num_Comm_World2,
                        &raw mut myworld2,
                        MPI_CommWD2,
                        NPROCS_ID2,
                        Comm_World2,
                        NPROCS_WD2,
                        Comm_World_StartID2,
                    );
                    MPI_Comm_size(*MPI_CommWD2.offset(myworld2 as isize), &raw mut numprocs2);
                    MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
                    S_knum = myworld2;
                    'port_c_scope_16991: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::TRAN_Channel_Nkpoint {
                            'port_c_scope_16995: {
                                *T_k_ID.offset(k as isize) =
                                    *Comm_World_StartID2.offset(k as isize);
                            }
                            k += 1;
                        }
                    }
                }
            }
            'port_c_scope_11074: {
                kloop0 = 0 as ::core::ffi::c_int;
                while kloop0 < num_kloop0 {
                    'port_c_scope_11869: {
                        kloop = kloop0 + S_knum;
                        k2 = *(*CGlobals::TRAN_Channel_kpoint.offset(kloop as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        k3 = *(*CGlobals::TRAN_Channel_kpoint.offset(kloop as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        if parallel_mode != 0 {
                            'port_c_scope_16897: {
                                comm_tmp = *MPI_CommWD2.offset(myworld2 as isize);
                                numprocs_tmp = numprocs2;
                                myid_tmp = myid2;
                            }
                        } else {
                            'port_c_scope_16898: {
                                comm_tmp = comm1;
                                numprocs_tmp = 1 as ::core::ffi::c_int;
                                myid_tmp = 0 as ::core::ffi::c_int;
                            }
                        }
                        MTRAN_Set_SurfOverlap(
                            b"left\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            k2,
                            k3,
                            CGlobals::SpinP_switch,
                            &raw mut CGlobals::atomnum_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::OLP_e
                                as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            &raw mut CGlobals::H_e
                                as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            &raw mut CGlobals::SpeciesNum_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::WhatSpecies_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::Spe_Total_CNO_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::FNAN_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::natn_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::ncn_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::atv_ijk_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::S01_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H00_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut *mut dcomplex,
                            CGlobals::tran_bias_apply,
                            &raw mut CGlobals::tran_biasvoltage_e as *mut ::core::ffi::c_double,
                        );
                        MTRAN_Set_SurfOverlap(
                            b"right\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            k2,
                            k3,
                            CGlobals::SpinP_switch,
                            &raw mut CGlobals::atomnum_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::OLP_e
                                as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            &raw mut CGlobals::H_e
                                as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            &raw mut CGlobals::SpeciesNum_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::WhatSpecies_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::Spe_Total_CNO_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::FNAN_e as *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::natn_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::ncn_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::atv_ijk_e as *mut *mut *mut ::core::ffi::c_int,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::S01_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H00_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut *mut dcomplex,
                            CGlobals::tran_bias_apply,
                            &raw mut CGlobals::tran_biasvoltage_e as *mut ::core::ffi::c_double,
                        );
                        MTRAN_Set_CentOverlap(
                            3 as ::core::ffi::c_int,
                            CGlobals::SpinP_switch,
                            k2,
                            k3,
                            CGlobals::NUM_c,
                            &raw mut CGlobals::NUM_e as *mut ::core::ffi::c_int,
                            CGlobals::H,
                            CGlobals::OLP,
                            CGlobals::atomnum,
                            &raw mut CGlobals::atomnum_e as *mut ::core::ffi::c_int,
                            CGlobals::WhatSpecies,
                            &raw mut CGlobals::WhatSpecies_e as *mut *mut ::core::ffi::c_int,
                            CGlobals::Spe_Total_CNO,
                            &raw mut CGlobals::Spe_Total_CNO_e as *mut *mut ::core::ffi::c_int,
                            CGlobals::FNAN,
                            CGlobals::natn,
                            CGlobals::ncn,
                            CGlobals::atv_ijk,
                            CGlobals::TRAN_region,
                            CGlobals::TRAN_Original_Id,
                        );
                        MTRAN_EigenChannel(
                            comm_tmp,
                            numprocs_tmp,
                            myid_tmp,
                            myid0,
                            CGlobals::SpinP_switch,
                            &raw mut CGlobals::ChemP_e as *mut ::core::ffi::c_double,
                            CGlobals::NUM_c,
                            &raw mut CGlobals::NUM_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::H00_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut *mut dcomplex,
                            &raw mut CGlobals::S01_e as *mut *mut dcomplex,
                            CGlobals::HCC,
                            CGlobals::HCL,
                            CGlobals::HCR,
                            CGlobals::SCC,
                            CGlobals::SCL,
                            CGlobals::SCR,
                            CGlobals::tran_surfgreen_iteration_max as ::core::ffi::c_double,
                            CGlobals::tran_surfgreen_eps,
                            &raw mut CGlobals::tran_transmission_energyrange
                                as *mut ::core::ffi::c_double,
                            CGlobals::TRAN_Channel_Nenergy,
                            CGlobals::TRAN_Channel_energy,
                            CGlobals::TRAN_Channel_Num,
                            kloop,
                            *CGlobals::TRAN_Channel_kpoint.offset(kloop as isize),
                            *EChannel.offset(kloop as isize),
                            *eigentrans.offset(kloop as isize),
                            *eigentrans_sum.offset(kloop as isize),
                        );
                    }
                    kloop0 += 1;
                }
            }
            fflush(CGlobals::stdout);
            MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            MTRAN_Set_MP(
                1 as ::core::ffi::c_int,
                CGlobals::atomnum,
                CGlobals::WhatSpecies,
                CGlobals::Spe_Total_CNO,
                &raw mut i,
                MP,
            );
            'port_c_scope_11078: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_11574: {
                        'port_c_scope_11575: {
                            iw = 0 as ::core::ffi::c_int;
                            while iw < CGlobals::TRAN_Channel_Nenergy {
                                'port_c_scope_11579: {
                                    MPI_Allreduce(
                                        MPI_IN_PLACE,
                                        *(*eigentrans_sum.offset(kloop as isize))
                                            .offset(iw as isize)
                                            as *mut ::core::ffi::c_void,
                                        CGlobals::SpinP_switch + 1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_dblprec
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        &raw mut CGlobals::ompi_mpi_op_sum
                                            as *mut ::core::ffi::c_void
                                            as MPI_Op,
                                        comm1,
                                    );
                                    'port_c_scope_11581: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                            'port_c_scope_11585: {
                                                MPI_Allreduce(
                                                    MPI_IN_PLACE,
                                                    *(*(*eigentrans.offset(kloop as isize))
                                                        .offset(iw as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                    CGlobals::TRAN_Channel_Num,
                                                    &raw mut CGlobals::ompi_mpi_dblprec
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    &raw mut CGlobals::ompi_mpi_op_sum
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Op,
                                                    comm1,
                                                );
                                                'port_c_scope_11587: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::TRAN_Channel_Num {
                                                        'port_c_scope_11591: {
                                                            MPI_Allreduce(
                                                                MPI_IN_PLACE,
                                                                *(*(*(*EChannel
                                                                    .offset(kloop as isize))
                                                                .offset(iw as isize))
                                                                .offset(k as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                CGlobals::NUM_c,
                                                                &raw mut CGlobals::ompi_mpi_dblcplex
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Datatype,
                                                                &raw mut CGlobals::ompi_mpi_op_sum
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Op,
                                                                comm1,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                iw += 1;
                            }
                        }
                    }
                    kloop += 1;
                }
            }
            TRAN_Output_eigentrans_sum(
                CGlobals::TRAN_Channel_Nkpoint,
                CGlobals::TRAN_Channel_Nenergy,
                eigentrans_sum,
            );
            if myid0 == Host_ID {
                'port_c_scope_11488: {
                    printf(
                        b"\n  Eigenchannel calculation finished \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"  They are written in plottable files. \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"  File index : %s.tranec#k_#E_#spin_#branch_r.cube(.bin)  \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"               %s.tranec#k_#E_#spin_#branch_i.cube(.bin)  \n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            'port_c_scope_11081: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_11358: {
                        'port_c_scope_11359: {
                            iw = 0 as ::core::ffi::c_int;
                            while iw < CGlobals::TRAN_Channel_Nenergy {
                                'port_c_scope_11363: {
                                    'port_c_scope_11364: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                            'port_c_scope_11368: {
                                                'port_c_scope_11369: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::TRAN_Channel_Num {
                                                        'port_c_scope_11373: {
                                                            TRAN_Output_ChannelCube(
                                                                kloop,
                                                                iw,
                                                                k,
                                                                i,
                                                                CGlobals::NUM_c,
                                                                *CGlobals::TRAN_Channel_kpoint
                                                                    .offset(kloop as isize),
                                                                *(*(*(*EChannel
                                                                    .offset(kloop as isize))
                                                                .offset(iw as isize))
                                                                .offset(k as isize))
                                                                .offset(i as isize),
                                                                MP,
                                                                *(*(*(*eigentrans
                                                                    .offset(kloop as isize))
                                                                .offset(iw as isize))
                                                                .offset(k as isize))
                                                                .offset(i as isize),
                                                                *CGlobals::TRAN_Channel_energy
                                                                    .offset(iw as isize),
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                iw += 1;
                            }
                        }
                    }
                    kloop += 1;
                }
            }
            free(MP as *mut ::core::ffi::c_void);
            'port_c_scope_11083: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_11152: {
                        'port_c_scope_11153: {
                            iw = 0 as ::core::ffi::c_int;
                            while iw < CGlobals::TRAN_Channel_Nenergy {
                                'port_c_scope_11191: {
                                    'port_c_scope_11192: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                            'port_c_scope_11242: {
                                                'port_c_scope_11243: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::TRAN_Channel_Num
                                                        + 1 as ::core::ffi::c_int
                                                    {
                                                        free(
                                                            *(*(*(*EChannel
                                                                .offset(kloop as isize))
                                                            .offset(iw as isize))
                                                            .offset(k as isize))
                                                            .offset(i as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*eigentrans.offset(kloop as isize))
                                                        .offset(iw as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                                free(
                                                    *(*(*EChannel.offset(kloop as isize))
                                                        .offset(iw as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    free(*(*eigentrans.offset(kloop as isize)).offset(iw as isize)
                                        as *mut ::core::ffi::c_void);
                                    free(
                                        *(*eigentrans_sum.offset(kloop as isize))
                                            .offset(iw as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                    free(*(*EChannel.offset(kloop as isize)).offset(iw as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                iw += 1;
                            }
                        }
                        free(*eigentrans.offset(kloop as isize) as *mut ::core::ffi::c_void);
                        free(*eigentrans_sum.offset(kloop as isize) as *mut ::core::ffi::c_void);
                        free(*EChannel.offset(kloop as isize) as *mut ::core::ffi::c_void);
                    }
                    kloop += 1;
                }
            }
            free(eigentrans as *mut ::core::ffi::c_void);
            free(eigentrans_sum as *mut ::core::ffi::c_void);
            free(EChannel as *mut ::core::ffi::c_void);
            free(NPROCS_ID2 as *mut ::core::ffi::c_void);
            free(Comm_World2 as *mut ::core::ffi::c_void);
            free(NPROCS_WD2 as *mut ::core::ffi::c_void);
            free(Comm_World_StartID2 as *mut ::core::ffi::c_void);
            free(MPI_CommWD2 as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_10849: {
            'port_c_scope_10850: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_11012: {
                        'port_c_scope_11013: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_11028: {
                                    free(
                                        *(*CGlobals::current.offset(i2 as isize))
                                            .offset(i3 as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i3 += 1;
                            }
                        }
                        free(*CGlobals::current.offset(i2 as isize) as *mut ::core::ffi::c_void);
                    }
                    i2 += 1;
                }
            }
            free(CGlobals::current as *mut ::core::ffi::c_void);
            'port_c_scope_10852: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_10981: {
                        free(*op_flag.offset(i2 as isize) as *mut ::core::ffi::c_void);
                    }
                    i2 += 1;
                }
            }
            free(op_flag as *mut ::core::ffi::c_void);
            free(T_KGrids2 as *mut ::core::ffi::c_void);
            free(T_KGrids3 as *mut ::core::ffi::c_void);
            free(T_IGrids2 as *mut ::core::ffi::c_void);
            free(T_IGrids3 as *mut ::core::ffi::c_void);
            free(T_op_flag as *mut ::core::ffi::c_void);
            free(T_k_ID as *mut ::core::ffi::c_void);
            if T_knum <= numprocs0 {
                'port_c_scope_10862: {
                    if Num_Comm_World1 <= numprocs0 {
                        'port_c_scope_10905: {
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
        }
    }
    MTRAN_Free_All();
}
unsafe extern "C" fn MTRAN_Read_Tran_HS(
    mut comm1: MPI_Comm,
    mut filepath: *mut ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
    mut ext: *mut ::core::ffi::c_char,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut iv: [::core::ffi::c_int; 20] = [0; 20];
    let mut v: [::core::ffi::c_double; 20] = [0.; 20];
    let mut vtmp: [::core::ffi::c_double; 50] = [0.; 50];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut ia_vec: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut fname: [::core::ffi::c_char; 300] = [0; 300];
    let mut inconsistency: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    MPI_Comm_size(comm1, &raw mut numprocs0);
    MPI_Comm_rank(comm1, &raw mut myid0);
    if CGlobals::tran_interpolate == 0 as ::core::ffi::c_int {
        'port_c_scope_34574: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
                ext,
            );
        }
    } else if CGlobals::tran_interpolate == 1 as ::core::ffi::c_int {
        'port_c_scope_34577: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                &raw mut CGlobals::interpolate_filename1 as *mut ::core::ffi::c_char,
            );
        }
    }
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_34538: {
            printf(
                b"cannot open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname as *mut ::core::ffi::c_char,
            );
            printf(b"in MTRAN_Read_Tran_HS\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(0 as ::core::ffi::c_int);
        }
    }
    i = 0 as ::core::ffi::c_int;
    fread(
        &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        4 as size_t,
        fp,
    );
    let fresh39 = i;
    i = i + 1;
    CGlobals::SpinP_switch = iv[fresh39 as usize];
    let fresh40 = i;
    i = i + 1;
    CGlobals::NUM_c = iv[fresh40 as usize];
    let fresh41 = i;
    i = i + 1;
    CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] = iv[fresh41 as usize];
    let fresh42 = i;
    i = i + 1;
    CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] = iv[fresh42 as usize];
    i = 0 as ::core::ffi::c_int;
    fread(
        &raw mut v as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    let fresh43 = i;
    i = i + 1;
    CGlobals::ChemP = v[fresh43 as usize];
    let fresh44 = i;
    i = i + 1;
    CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] = v[fresh44 as usize];
    let fresh45 = i;
    i = i + 1;
    CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] = v[fresh45 as usize];
    if myid0 == 0 as ::core::ffi::c_int && CGlobals::tran_interpolate == 0 as ::core::ffi::c_int {
        'port_c_scope_34347: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
            printf(
                b"Chemical potentials used in the SCF calculation\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"  Left lead:  %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] * eV2Hartree,
            );
            fflush(CGlobals::stdout);
            printf(
                b"  Right lead: %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] * eV2Hartree,
            );
            fflush(CGlobals::stdout);
        }
    }
    fread(
        &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    CGlobals::SCF_tran_bias_apply = iv[0 as ::core::ffi::c_int as usize];
    i = 0 as ::core::ffi::c_int;
    fread(
        &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        3 as size_t,
        fp,
    );
    let fresh46 = i;
    i = i + 1;
    CGlobals::atomnum = iv[fresh46 as usize];
    let fresh47 = i;
    i = i + 1;
    CGlobals::atomnum_e[0 as ::core::ffi::c_int as usize] = iv[fresh47 as usize];
    let fresh48 = i;
    i = i + 1;
    CGlobals::atomnum_e[1 as ::core::ffi::c_int as usize] = iv[fresh48 as usize];
    i = 0 as ::core::ffi::c_int;
    fread(
        &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        3 as size_t,
        fp,
    );
    let fresh49 = i;
    i = i + 1;
    CGlobals::SpeciesNum = iv[fresh49 as usize];
    let fresh50 = i;
    i = i + 1;
    CGlobals::SpeciesNum_e[0 as ::core::ffi::c_int as usize] = iv[fresh50 as usize];
    let fresh51 = i;
    i = i + 1;
    CGlobals::SpeciesNum_e[1 as ::core::ffi::c_int as usize] = iv[fresh51 as usize];
    i = 0 as ::core::ffi::c_int;
    fread(
        &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        3 as size_t,
        fp,
    );
    let fresh52 = i;
    i = i + 1;
    CGlobals::TCpyCell = iv[fresh52 as usize];
    let fresh53 = i;
    i = i + 1;
    CGlobals::TCpyCell_e[0 as ::core::ffi::c_int as usize] = iv[fresh53 as usize];
    let fresh54 = i;
    i = i + 1;
    CGlobals::TCpyCell_e[1 as ::core::ffi::c_int as usize] = iv[fresh54 as usize];
    CGlobals::TRAN_region = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::TRAN_region as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
        fp,
    );
    if *CGlobals::TRAN_region.offset(1 as ::core::ffi::c_int as isize) == 6 as ::core::ffi::c_int {
        CGlobals::periodic_flag = 1 as ::core::ffi::c_int;
    } else {
        CGlobals::periodic_flag = 0 as ::core::ffi::c_int;
    }
    CGlobals::TRAN_Original_Id = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::TRAN_Original_Id as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
        fp,
    );
    CGlobals::WhatSpecies = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::WhatSpecies as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
        fp,
    );
    CGlobals::Spe_Total_CNO = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::Spe_Total_CNO as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        CGlobals::SpeciesNum as size_t,
        fp,
    );
    CGlobals::FNAN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::FNAN as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
        fp,
    );
    fread(
        &raw mut CGlobals::Max_FSNAN as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fread(
        &raw mut CGlobals::ScaleSize as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        1 as size_t,
        fp,
    );
    size1 = (CGlobals::Max_FSNAN as ::core::ffi::c_double * CGlobals::ScaleSize)
        as ::core::ffi::c_int
        + 1 as ::core::ffi::c_int;
    CGlobals::natn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_28923: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_33840: {
                let fresh55 = &raw mut *CGlobals::natn.offset(i as isize);
                *fresh55 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(size1 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_28924: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_33810: {
                fread(
                    *CGlobals::natn.offset(i as isize) as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    size1 as size_t,
                    fp,
                );
            }
            i += 1;
        }
    }
    CGlobals::ncn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_28927: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_33718: {
                let fresh56 = &raw mut *CGlobals::ncn.offset(i as isize);
                *fresh56 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(size1 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_28928: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_33688: {
                fread(
                    *CGlobals::ncn.offset(i as isize) as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    size1 as size_t,
                    fp,
                );
            }
            i += 1;
        }
    }
    size1 = (CGlobals::TCpyCell + 1 as ::core::ffi::c_int) * 4 as ::core::ffi::c_int;
    ia_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(size1 as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        ia_vec as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        size1 as size_t,
        fp,
    );
    CGlobals::atv_ijk = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_28934: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
            'port_c_scope_33563: {
                let fresh57 = &raw mut *CGlobals::atv_ijk.offset(i as isize);
                *fresh57 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    id = 0 as ::core::ffi::c_int;
    'port_c_scope_28936: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
            'port_c_scope_33478: {
                'port_c_scope_33479: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_33521: {
                            let fresh58 = id;
                            id = id + 1;
                            *(*CGlobals::atv_ijk.offset(i as isize)).offset(j as isize) =
                                *ia_vec.offset(fresh58 as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(ia_vec as *mut ::core::ffi::c_void);
    CGlobals::OLP = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_28939: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_33196: {
                let fresh59 = &raw mut *CGlobals::OLP.offset(k as isize);
                *fresh59 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_33199: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_33203: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_33392: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_33393: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh60 = &raw mut *(*CGlobals::OLP.offset(k as isize))
                                .offset(Gc_AN as isize);
                            *fresh60 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_33206: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_33210: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_33313: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_33314: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh61 = &raw mut *(*(*CGlobals::OLP
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh61 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_33213: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_33217: {
                                                    let fresh62 = &raw mut *(*(*(*CGlobals::OLP
                                                        .offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh62 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    if Gc_AN != 0 as ::core::ffi::c_int {
                                                        'port_c_scope_33221: {
                                                            fread(
                                                                *(*(*(*CGlobals::OLP
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                tno1 as size_t,
                                                                fp,
                                                            );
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    CGlobals::H = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_28941: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_32913: {
                let fresh63 = &raw mut *CGlobals::H.offset(k as isize);
                *fresh63 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_32916: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_32920: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_33109: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_33110: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh64 =
                                &raw mut *(*CGlobals::H.offset(k as isize)).offset(Gc_AN as isize);
                            *fresh64 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_32923: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_32927: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_33030: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_33031: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh65 = &raw mut *(*(*CGlobals::H
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh65 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_32930: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_32934: {
                                                    let fresh66 = &raw mut *(*(*(*CGlobals::H
                                                        .offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh66 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    if Gc_AN != 0 as ::core::ffi::c_int {
                                                        'port_c_scope_32938: {
                                                            fread(
                                                                *(*(*(*CGlobals::H
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                tno1 as size_t,
                                                                fp,
                                                            );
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    CGlobals::H0 = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_28943: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_32637: {
                let fresh67 = &raw mut *CGlobals::H0.offset(k as isize);
                *fresh67 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_32640: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_32644: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_32833: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_32834: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh68 =
                                &raw mut *(*CGlobals::H0.offset(k as isize)).offset(Gc_AN as isize);
                            *fresh68 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_32647: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_32651: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_32754: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_32755: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh69 = &raw mut *(*(*CGlobals::H0
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh69 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_32654: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_32658: {
                                                    let fresh70 = &raw mut *(*(*(*CGlobals::H0
                                                        .offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh70 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    if Gc_AN != 0 as ::core::ffi::c_int {
                                                        'port_c_scope_32662: {
                                                            fread(
                                                                *(*(*(*CGlobals::H0
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                tno1 as size_t,
                                                                fp,
                                                            );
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_28944: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_31336: {
                CGlobals::WhatSpecies_e[iside as usize] = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int) as size_t,
                    ),
                )
                    as *mut ::core::ffi::c_int;
                fread(
                    CGlobals::WhatSpecies_e[iside as usize] as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int) as size_t,
                    fp,
                );
                CGlobals::Spe_Total_CNO_e[iside as usize] = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::SpeciesNum_e[iside as usize] as size_t),
                )
                    as *mut ::core::ffi::c_int;
                fread(
                    CGlobals::Spe_Total_CNO_e[iside as usize] as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    CGlobals::SpeciesNum_e[iside as usize] as size_t,
                    fp,
                );
                CGlobals::FNAN_e[iside as usize] = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
                fread(
                    CGlobals::FNAN_e[iside as usize] as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int) as size_t,
                    fp,
                );
                fread(
                    (&raw mut CGlobals::Max_FSNAN_e as *mut ::core::ffi::c_int)
                        .offset(iside as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                );
                fread(
                    (&raw mut CGlobals::ScaleSize_e as *mut ::core::ffi::c_double)
                        .offset(iside as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                    1 as size_t,
                    fp,
                );
                size1 = (CGlobals::Max_FSNAN_e[iside as usize] as ::core::ffi::c_double
                    * CGlobals::ScaleSize_e[iside as usize])
                    as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int;
                CGlobals::natn_e[iside as usize] = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int) as size_t,
                    ),
                )
                    as *mut *mut ::core::ffi::c_int;
                'port_c_scope_31348: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_32356: {
                            let fresh71 =
                                &raw mut *CGlobals::natn_e[iside as usize].offset(i as isize);
                            *fresh71 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(size1 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_31349: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_32319: {
                            fread(
                                *CGlobals::natn_e[iside as usize].offset(i as isize)
                                    as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                size1 as size_t,
                                fp,
                            );
                        }
                        i += 1;
                    }
                }
                CGlobals::ncn_e[iside as usize] = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_31351: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_32261: {
                            let fresh72 =
                                &raw mut *CGlobals::ncn_e[iside as usize].offset(i as isize);
                            *fresh72 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(size1 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_31352: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_32224: {
                            fread(
                                *CGlobals::ncn_e[iside as usize].offset(i as isize)
                                    as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                size1 as size_t,
                                fp,
                            );
                        }
                        i += 1;
                    }
                }
                size1 = (CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int)
                    * 4 as ::core::ffi::c_int;
                ia_vec = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(size1 as size_t),
                ) as *mut ::core::ffi::c_int;
                fread(
                    ia_vec as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    size1 as size_t,
                    fp,
                );
                CGlobals::atv_ijk_e[iside as usize] = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        (CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int) as size_t,
                    ),
                )
                    as *mut *mut ::core::ffi::c_int;
                'port_c_scope_31357: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int {
                        'port_c_scope_32128: {
                            let fresh73 =
                                &raw mut *CGlobals::atv_ijk_e[iside as usize].offset(i as isize);
                            *fresh73 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(4 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        i += 1;
                    }
                }
                id = 0 as ::core::ffi::c_int;
                'port_c_scope_31359: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int {
                        'port_c_scope_32073: {
                            'port_c_scope_32074: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_32078: {
                                        let fresh74 = id;
                                        id = id + 1;
                                        *(*CGlobals::atv_ijk_e[iside as usize]
                                            .offset(i as isize))
                                        .offset(j as isize) = *ia_vec.offset(fresh74 as isize);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                free(ia_vec as *mut ::core::ffi::c_void);
                CGlobals::OLP_e[iside as usize] = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                )
                    as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_31362: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 4 as ::core::ffi::c_int {
                        'port_c_scope_31715: {
                            let fresh75 =
                                &raw mut *CGlobals::OLP_e[iside as usize].offset(k as isize);
                            *fresh75 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum_e[iside as usize]
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            *CGlobals::FNAN_e[iside as usize]
                                .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                            'port_c_scope_31718: {
                                Gc_AN = 0 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                    'port_c_scope_31722: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_31947: {
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_31948: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                            }
                                        }
                                        let fresh76 = &raw mut *(*CGlobals::OLP_e[iside as usize]
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize);
                                        *fresh76 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (*CGlobals::FNAN_e[iside as usize]
                                                            .offset(Gc_AN as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_31725: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN
                                                <= *CGlobals::FNAN_e[iside as usize]
                                                    .offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_31729: {
                                                    if Gc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_31844: {
                                                            tno1 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_31845: {
                                                            Gh_AN = *(*CGlobals::natn_e
                                                                [iside as usize]
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies_e
                                                                [iside as usize]
                                                                .offset(Gh_AN as isize);
                                                            tno1 = *CGlobals::Spe_Total_CNO_e
                                                                [iside as usize]
                                                                .offset(Hwan as isize);
                                                        }
                                                    }
                                                    let fresh77 = &raw mut *(*(*CGlobals::OLP_e
                                                        [iside as usize]
                                                        .offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    *fresh77 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(tno0 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_31732: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_31736: {
                                                                let fresh78 =
                                                                    &raw mut *(*(*(*CGlobals::OLP_e[iside as usize]
                                                                        .offset(k as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize);
                                                                *fresh78 = malloc(
                                                                    (::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(
                                                                            tno1 as size_t,
                                                                        ),
                                                                )
                                                                    as *mut ::core::ffi::c_double;
                                                                if Gc_AN != 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_31740: {
                                                                        fread(
                                                                            *(*(*(*CGlobals::OLP_e[iside as usize].offset(k as isize))
                                                                                .offset(Gc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            tno1 as size_t,
                                                                            fp,
                                                                        );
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
                                    Gc_AN += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
                CGlobals::H_e[iside as usize] = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                )
                    as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_31364: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                        'port_c_scope_31368: {
                            let fresh79 =
                                &raw mut *CGlobals::H_e[iside as usize].offset(k as isize);
                            *fresh79 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum_e[iside as usize]
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            *CGlobals::FNAN_e[iside as usize]
                                .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                            'port_c_scope_31371: {
                                Gc_AN = 0 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                    'port_c_scope_31375: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_31600: {
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_31601: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                            }
                                        }
                                        let fresh80 = &raw mut *(*CGlobals::H_e[iside as usize]
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize);
                                        *fresh80 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (*CGlobals::FNAN_e[iside as usize]
                                                            .offset(Gc_AN as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_31378: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN
                                                <= *CGlobals::FNAN_e[iside as usize]
                                                    .offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_31382: {
                                                    if Gc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_31497: {
                                                            tno1 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_31498: {
                                                            Gh_AN = *(*CGlobals::natn_e
                                                                [iside as usize]
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies_e
                                                                [iside as usize]
                                                                .offset(Gh_AN as isize);
                                                            tno1 = *CGlobals::Spe_Total_CNO_e
                                                                [iside as usize]
                                                                .offset(Hwan as isize);
                                                        }
                                                    }
                                                    let fresh81 = &raw mut *(*(*CGlobals::H_e
                                                        [iside as usize]
                                                        .offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    *fresh81 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(tno0 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_31385: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_31389: {
                                                                let fresh82 = &raw mut *(*(*(*CGlobals::H_e
                                                                    [iside as usize]
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize);
                                                                *fresh82 = malloc(
                                                                    (::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(
                                                                            tno1 as size_t,
                                                                        ),
                                                                )
                                                                    as *mut ::core::ffi::c_double;
                                                                if Gc_AN != 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_31393: {
                                                                        fread(
                                                                            *(*(*(*CGlobals::H_e[iside as usize].offset(k as isize))
                                                                                .offset(Gc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            tno1 as size_t,
                                                                            fp,
                                                                        );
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
                                    Gc_AN += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
            }
            iside += 1;
        }
    }
    fclose(fp);
    if CGlobals::tran_interpolate == 1 as ::core::ffi::c_int {
        'port_c_scope_28948: {
            inconsistency = 0 as ::core::ffi::c_int;
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                &raw mut CGlobals::interpolate_filename2 as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp.is_null() {
                'port_c_scope_31273: {
                    printf(
                        b"cannot open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fname as *mut ::core::ffi::c_char,
                    );
                    printf(b"in MTRAN_Read_Tran_HS\n\0" as *const u8 as *const ::core::ffi::c_char);
                    exit(0 as ::core::ffi::c_int);
                }
            }
            i = 0 as ::core::ffi::c_int;
            fread(
                &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                4 as size_t,
                fp,
            );
            let fresh83 = i;
            i = i + 1;
            if iv[fresh83 as usize] != CGlobals::SpinP_switch {
                inconsistency += 1;
            }
            let fresh84 = i;
            i = i + 1;
            if iv[fresh84 as usize] != CGlobals::NUM_c {
                inconsistency += 1;
            }
            let fresh85 = i;
            i = i + 1;
            if iv[fresh85 as usize] != CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] {
                inconsistency += 1;
            }
            let fresh86 = i;
            i = i + 1;
            if iv[fresh86 as usize] != CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] {
                inconsistency += 1;
            }
            i = 0 as ::core::ffi::c_int;
            fread(
                &raw mut v as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                3 as size_t,
                fp,
            );
            if myid0 == 0 as ::core::ffi::c_int {
                'port_c_scope_31058: {
                    printf(
                        b"The interpolation method is used to take account of the bias voltage.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"  Coefficients for the interpolation %10.6f %10.6f\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::interpolate_c1,
                        CGlobals::interpolate_c2,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"               First SCF calc.   Second SCF calc.  Interporated\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"  Left lead:  %15.12f   %15.12f   %15.12f (eV)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] * eV2Hartree,
                        v[1 as ::core::ffi::c_int as usize] * eV2Hartree,
                        (CGlobals::interpolate_c1
                            * CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                            + CGlobals::interpolate_c2 * v[1 as ::core::ffi::c_int as usize])
                            * eV2Hartree,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"  Right lead: %15.12f   %15.12f   %15.12f (eV)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] * eV2Hartree,
                        v[2 as ::core::ffi::c_int as usize] * eV2Hartree,
                        (CGlobals::interpolate_c1
                            * CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize]
                            + CGlobals::interpolate_c2 * v[2 as ::core::ffi::c_int as usize])
                            * eV2Hartree,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            let fresh87 = i;
            i = i + 1;
            CGlobals::ChemP = CGlobals::interpolate_c1 * CGlobals::ChemP
                + CGlobals::interpolate_c2 * v[fresh87 as usize];
            let fresh88 = i;
            i = i + 1;
            CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] = CGlobals::interpolate_c1
                * CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                + CGlobals::interpolate_c2 * v[fresh88 as usize];
            let fresh89 = i;
            i = i + 1;
            CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] = CGlobals::interpolate_c1
                * CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize]
                + CGlobals::interpolate_c2 * v[fresh89 as usize];
            fread(
                &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            CGlobals::SCF_tran_bias_apply = iv[0 as ::core::ffi::c_int as usize];
            i = 0 as ::core::ffi::c_int;
            fread(
                &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                3 as size_t,
                fp,
            );
            let fresh90 = i;
            i = i + 1;
            if iv[fresh90 as usize] != CGlobals::atomnum {
                inconsistency += 1;
            }
            let fresh91 = i;
            i = i + 1;
            if iv[fresh91 as usize] != CGlobals::atomnum_e[0 as ::core::ffi::c_int as usize] {
                inconsistency += 1;
            }
            let fresh92 = i;
            i = i + 1;
            if iv[fresh92 as usize] != CGlobals::atomnum_e[1 as ::core::ffi::c_int as usize] {
                inconsistency += 1;
            }
            i = 0 as ::core::ffi::c_int;
            fread(
                &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                3 as size_t,
                fp,
            );
            let fresh93 = i;
            i = i + 1;
            if iv[fresh93 as usize] != CGlobals::SpeciesNum {
                inconsistency += 1;
            }
            let fresh94 = i;
            i = i + 1;
            if iv[fresh94 as usize] != CGlobals::SpeciesNum_e[0 as ::core::ffi::c_int as usize] {
                inconsistency += 1;
            }
            let fresh95 = i;
            i = i + 1;
            if iv[fresh95 as usize] != CGlobals::SpeciesNum_e[1 as ::core::ffi::c_int as usize] {
                inconsistency += 1;
            }
            i = 0 as ::core::ffi::c_int;
            fread(
                &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                3 as size_t,
                fp,
            );
            let fresh96 = i;
            i = i + 1;
            if iv[fresh96 as usize] != CGlobals::TCpyCell {
                inconsistency += 1;
            }
            let fresh97 = i;
            i = i + 1;
            if iv[fresh97 as usize] != CGlobals::TCpyCell_e[0 as ::core::ffi::c_int as usize] {
                inconsistency += 1;
            }
            let fresh98 = i;
            i = i + 1;
            if iv[fresh98 as usize] != CGlobals::TCpyCell_e[1 as ::core::ffi::c_int as usize] {
                inconsistency += 1;
            }
            CGlobals::TRAN_region = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            fread(
                CGlobals::TRAN_region as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            CGlobals::TRAN_Original_Id = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            fread(
                CGlobals::TRAN_Original_Id as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            CGlobals::WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            fread(
                CGlobals::WhatSpecies as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            CGlobals::Spe_Total_CNO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            fread(
                CGlobals::Spe_Total_CNO as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                CGlobals::SpeciesNum as size_t,
                fp,
            );
            CGlobals::FNAN = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            fread(
                CGlobals::FNAN as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            fread(
                &raw mut CGlobals::Max_FSNAN as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            fread(
                &raw mut CGlobals::ScaleSize as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp,
            );
            size1 = (CGlobals::Max_FSNAN as ::core::ffi::c_double * CGlobals::ScaleSize)
                as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            CGlobals::natn = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_28995: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_30591: {
                        let fresh99 = &raw mut *CGlobals::natn.offset(i as isize);
                        *fresh99 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(size1 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_28996: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_30561: {
                        fread(
                            *CGlobals::natn.offset(i as isize) as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                    }
                    i += 1;
                }
            }
            CGlobals::ncn = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_28998: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_30518: {
                        let fresh100 = &raw mut *CGlobals::ncn.offset(i as isize);
                        *fresh100 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(size1 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_28999: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_30488: {
                        fread(
                            *CGlobals::ncn.offset(i as isize) as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                    }
                    i += 1;
                }
            }
            size1 = (CGlobals::TCpyCell + 1 as ::core::ffi::c_int) * 4 as ::core::ffi::c_int;
            ia_vec = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(size1 as size_t),
            ) as *mut ::core::ffi::c_int;
            fread(
                ia_vec as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                size1 as size_t,
                fp,
            );
            CGlobals::atv_ijk = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_29004: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                    'port_c_scope_30412: {
                        let fresh101 = &raw mut *CGlobals::atv_ijk.offset(i as isize);
                        *fresh101 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            id = 0 as ::core::ffi::c_int;
            'port_c_scope_29006: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                    'port_c_scope_30365: {
                        'port_c_scope_30366: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_30370: {
                                    let fresh102 = id;
                                    id = id + 1;
                                    *(*CGlobals::atv_ijk.offset(i as isize)).offset(j as isize) =
                                        *ia_vec.offset(fresh102 as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            free(ia_vec as *mut ::core::ffi::c_void);
            'port_c_scope_29008: {
                k = 0 as ::core::ffi::c_int;
                while k < 4 as ::core::ffi::c_int {
                    'port_c_scope_30226: {
                        'port_c_scope_30227: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_30231: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                    'port_c_scope_30234: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_30238: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                                'port_c_scope_30242: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_30246: {
                                                            fread(
                                                                *(*(*(*CGlobals::OLP
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                tno1 as size_t,
                                                                fp,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                }
                                Gc_AN += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_29009: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_30032: {
                        'port_c_scope_30033: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_30037: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                    'port_c_scope_30040: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_30044: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                                'port_c_scope_30048: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_30052: {
                                                            fread(
                                                                (&raw mut vtmp
                                                                    as *mut ::core::ffi::c_double)
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                tno1 as size_t,
                                                                fp,
                                                            );
                                                            'port_c_scope_30054: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_30058: {
                                                                        *(*(*(*(*CGlobals::H.offset(k as isize)).offset(Gc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = CGlobals::interpolate_c1
                                                                            * *(*(*(*(*CGlobals::H.offset(k as isize)).offset(Gc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) + CGlobals::interpolate_c2 * vtmp[j as usize];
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
                                Gc_AN += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_29010: {
                iside = 0 as ::core::ffi::c_int;
                while iside <= 1 as ::core::ffi::c_int {
                    'port_c_scope_29043: {
                        CGlobals::WhatSpecies_e[iside as usize] = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                        )
                            as *mut ::core::ffi::c_int;
                        fread(
                            CGlobals::WhatSpecies_e[iside as usize] as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int)
                                as size_t,
                            fp,
                        );
                        CGlobals::Spe_Total_CNO_e[iside as usize] = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::SpeciesNum_e[iside as usize] as size_t),
                        )
                            as *mut ::core::ffi::c_int;
                        fread(
                            CGlobals::Spe_Total_CNO_e[iside as usize] as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            CGlobals::SpeciesNum_e[iside as usize] as size_t,
                            fp,
                        );
                        CGlobals::FNAN_e[iside as usize] = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                        )
                            as *mut ::core::ffi::c_int;
                        fread(
                            CGlobals::FNAN_e[iside as usize] as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int)
                                as size_t,
                            fp,
                        );
                        fread(
                            (&raw mut CGlobals::Max_FSNAN_e as *mut ::core::ffi::c_int)
                                .offset(iside as isize)
                                as *mut ::core::ffi::c_int
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            1 as size_t,
                            fp,
                        );
                        fread(
                            (&raw mut CGlobals::ScaleSize_e as *mut ::core::ffi::c_double)
                                .offset(iside as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            1 as size_t,
                            fp,
                        );
                        size1 = (CGlobals::Max_FSNAN_e[iside as usize] as ::core::ffi::c_double
                            * CGlobals::ScaleSize_e[iside as usize])
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        CGlobals::natn_e[iside as usize] = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_29054: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_29788: {
                                    let fresh103 = &raw mut *CGlobals::natn_e[iside as usize]
                                        .offset(i as isize);
                                    *fresh103 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(size1 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_29055: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_29751: {
                                    fread(
                                        *CGlobals::natn_e[iside as usize].offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        size1 as size_t,
                                        fp,
                                    );
                                }
                                i += 1;
                            }
                        }
                        CGlobals::ncn_e[iside as usize] = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_29057: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_29693: {
                                    let fresh104 = &raw mut *CGlobals::ncn_e[iside as usize]
                                        .offset(i as isize);
                                    *fresh104 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(size1 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_29058: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_29656: {
                                    fread(
                                        *CGlobals::ncn_e[iside as usize].offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        size1 as size_t,
                                        fp,
                                    );
                                }
                                i += 1;
                            }
                        }
                        size1 = (CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int)
                            * 4 as ::core::ffi::c_int;
                        ia_vec = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(size1 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        fread(
                            ia_vec as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                        CGlobals::atv_ijk_e[iside as usize] = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_29063: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_29559: {
                                    let fresh105 = &raw mut *CGlobals::atv_ijk_e[iside as usize]
                                        .offset(i as isize);
                                    *fresh105 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                i += 1;
                            }
                        }
                        id = 0 as ::core::ffi::c_int;
                        'port_c_scope_29065: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_29503: {
                                    'port_c_scope_29504: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_29508: {
                                                let fresh106 = id;
                                                id = id + 1;
                                                *(*CGlobals::atv_ijk_e[iside as usize]
                                                    .offset(i as isize))
                                                .offset(j as isize) =
                                                    *ia_vec.offset(fresh106 as isize);
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        free(ia_vec as *mut ::core::ffi::c_void);
                        'port_c_scope_29067: {
                            k = 0 as ::core::ffi::c_int;
                            while k < 4 as ::core::ffi::c_int {
                                'port_c_scope_29319: {
                                    'port_c_scope_29320: {
                                        Gc_AN = 1 as ::core::ffi::c_int;
                                        while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                            'port_c_scope_29324: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                                'port_c_scope_29328: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN_e[iside as usize]
                                                            .offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_29332: {
                                                            Gh_AN = *(*CGlobals::natn_e
                                                                [iside as usize]
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies_e
                                                                [iside as usize]
                                                                .offset(Gh_AN as isize);
                                                            tno1 = *CGlobals::Spe_Total_CNO_e
                                                                [iside as usize]
                                                                .offset(Hwan as isize);
                                                            'port_c_scope_29336: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_29340: {
                                                                        fread(
                                                                            *(*(*(*CGlobals::OLP_e[iside as usize].offset(k as isize))
                                                                                .offset(Gc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            tno1 as size_t,
                                                                            fp,
                                                                        );
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                            }
                                            Gc_AN += 1;
                                        }
                                    }
                                }
                                k += 1;
                            }
                        }
                        'port_c_scope_29068: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                'port_c_scope_29072: {
                                    'port_c_scope_29073: {
                                        Gc_AN = 1 as ::core::ffi::c_int;
                                        while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                            'port_c_scope_29077: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                                'port_c_scope_29080: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN_e[iside as usize]
                                                            .offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_29084: {
                                                            Gh_AN = *(*CGlobals::natn_e
                                                                [iside as usize]
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies_e
                                                                [iside as usize]
                                                                .offset(Gh_AN as isize);
                                                            tno1 = *CGlobals::Spe_Total_CNO_e
                                                                [iside as usize]
                                                                .offset(Hwan as isize);
                                                            'port_c_scope_29088: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_29092: {
                                                                        fread(
                                                                            (&raw mut vtmp as *mut ::core::ffi::c_double)
                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            tno1 as size_t,
                                                                            fp,
                                                                        );
                                                                        'port_c_scope_29094: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno1 {
                                                                                'port_c_scope_29098: {
                                                                                    *(*(*(*(*CGlobals::H_e[iside as usize].offset(k as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize) = CGlobals::interpolate_c1
                                                                                        * *(*(*(*(*CGlobals::H_e[iside as usize].offset(k as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize) + CGlobals::interpolate_c2 * vtmp[j as usize];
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
                                            Gc_AN += 1;
                                        }
                                    }
                                }
                                k += 1;
                            }
                        }
                    }
                    iside += 1;
                }
            }
            if inconsistency != 0 as ::core::ffi::c_int {
                'port_c_scope_29013: {
                    printf(
                        b"found some inconsistency in two files %s %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut CGlobals::interpolate_filename1 as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::interpolate_filename2 as *mut ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
}
unsafe extern "C" fn MTRAN_Transmission(
    mut comm1: MPI_Comm,
    mut numprocs: ::core::ffi::c_int,
    mut myid: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP_e: *mut ::core::ffi::c_double,
    mut NUM_c: ::core::ffi::c_int,
    mut NUM_e: *mut ::core::ffi::c_int,
    mut H00_e: *mut *mut *mut dcomplex,
    mut S00_e: *mut *mut dcomplex,
    mut H01_e: *mut *mut *mut dcomplex,
    mut S01_e: *mut *mut dcomplex,
    mut HCC: *mut *mut dcomplex,
    mut HCL: *mut *mut dcomplex,
    mut HCR: *mut *mut dcomplex,
    mut SCC: *mut dcomplex,
    mut SCL: *mut dcomplex,
    mut SCR: *mut dcomplex,
    mut tran_surfgreen_iteration_max: ::core::ffi::c_double,
    mut tran_surfgreen_eps: ::core::ffi::c_double,
    mut tran_transmission_energyrange: *mut ::core::ffi::c_double,
    mut tran_transmission_energydiv: ::core::ffi::c_int,
    mut tran_transmission: *mut *mut dcomplex,
) {
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut GRL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GRR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GC_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GC_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaL_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaL_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaR_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaR_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut v1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut v2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut value: dcomplex = dcomplex { r: 0., i: 0. };
    let mut iw: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 99 as ::core::ffi::c_int;
    let mut iwIdx: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Miw: ::core::ffi::c_int = 0;
    let mut Miwmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut status: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    v1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    v2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    GRL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    GRR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    GC_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    GC_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaL_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaL_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaR_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaR_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    'port_c_scope_23435: {
        k = 0 as ::core::ffi::c_int;
        while k <= 1 as ::core::ffi::c_int {
            'port_c_scope_24378: {
                'port_c_scope_24379: {
                    iw = 0 as ::core::ffi::c_int;
                    while iw < tran_transmission_energydiv {
                        'port_c_scope_24383: {
                            (*(*tran_transmission.offset(k as isize)).offset(iw as isize)).r =
                                0.0f64;
                            (*(*tran_transmission.offset(k as isize)).offset(iw as isize)).i =
                                0.0f64;
                        }
                        iw += 1;
                    }
                }
            }
            k += 1;
        }
    }
    iwIdx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    Miwmax = tran_transmission_energydiv / numprocs + 1 as ::core::ffi::c_int;
    'port_c_scope_23438: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_24329: {
                let fresh25 = &raw mut *iwIdx.offset(i as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(Miwmax as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    TRAN_Distribute_Node_Idx(
        0 as ::core::ffi::c_int,
        tran_transmission_energydiv - 1 as ::core::ffi::c_int,
        numprocs,
        Miwmax,
        iwIdx,
    );
    'port_c_scope_23440: {
        Miw = 0 as ::core::ffi::c_int;
        while Miw < Miwmax {
            'port_c_scope_23724: {
                iw = *(*iwIdx.offset(myid as isize)).offset(Miw as isize);
                if iw >= 0 as ::core::ffi::c_int {
                    'port_c_scope_23728: {
                        w.r = *tran_transmission_energyrange
                            .offset(0 as ::core::ffi::c_int as isize)
                            + *ChemP_e.offset(0 as ::core::ffi::c_int as isize)
                            + (*tran_transmission_energyrange
                                .offset(1 as ::core::ffi::c_int as isize)
                                - *tran_transmission_energyrange
                                    .offset(0 as ::core::ffi::c_int as isize))
                                * iw as ::core::ffi::c_double
                                / (tran_transmission_energydiv - 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double;
                        w.i =
                            *tran_transmission_energyrange.offset(2 as ::core::ffi::c_int as isize);
                        'port_c_scope_23731: {
                            k = 0 as ::core::ffi::c_int;
                            while k <= SpinP_switch {
                                'port_c_scope_23735: {
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(k as isize),
                                        *(*H01_e.offset(iside as isize)).offset(k as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRL,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRL,
                                        NUM_c,
                                        *HCL.offset(k as isize),
                                        SCL,
                                        SigmaL_R,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(k as isize),
                                        *(*H01_e.offset(iside as isize)).offset(k as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRR,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRR,
                                        NUM_c,
                                        *HCR.offset(k as isize),
                                        SCR,
                                        SigmaR_R,
                                    );
                                    TRAN_Calc_CentGreen(
                                        w,
                                        NUM_c,
                                        SigmaL_R,
                                        SigmaR_R,
                                        *HCC.offset(k as isize),
                                        SCC,
                                        GC_R,
                                    );
                                    w.i = -w.i;
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(k as isize),
                                        *(*H01_e.offset(iside as isize)).offset(k as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRL,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRL,
                                        NUM_c,
                                        *HCL.offset(k as isize),
                                        SCL,
                                        SigmaL_A,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(k as isize),
                                        *(*H01_e.offset(iside as isize)).offset(k as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRR,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRR,
                                        NUM_c,
                                        *HCR.offset(k as isize),
                                        SCR,
                                        SigmaR_A,
                                    );
                                    TRAN_Calc_CentGreen(
                                        w,
                                        NUM_c,
                                        SigmaL_A,
                                        SigmaR_A,
                                        *HCC.offset(k as isize),
                                        SCC,
                                        GC_A,
                                    );
                                    w.i = -w.i;
                                    TRAN_Calc_OneTransmission(
                                        NUM_c,
                                        SigmaL_R,
                                        SigmaL_A,
                                        SigmaR_R,
                                        SigmaR_A,
                                        GC_R,
                                        GC_A,
                                        v1,
                                        v2,
                                        &raw mut value,
                                    );
                                    (*(*tran_transmission.offset(k as isize))
                                        .offset(iw as isize))
                                    .r = value.r;
                                    (*(*tran_transmission.offset(k as isize))
                                        .offset(iw as isize))
                                    .i = value.i;
                                    if SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_23758: {
                                            (*(*tran_transmission
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(iw as isize))
                                            .r = value.r;
                                            (*(*tran_transmission
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(iw as isize))
                                            .i = value.i;
                                        }
                                    }
                                }
                                k += 1;
                            }
                        }
                    }
                }
            }
            Miw += 1;
        }
    }
    'port_c_scope_23441: {
        k = 0 as ::core::ffi::c_int;
        while k <= 1 as ::core::ffi::c_int {
            'port_c_scope_23558: {
                'port_c_scope_23559: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_23563: {
                            'port_c_scope_23564: {
                                Miw = 0 as ::core::ffi::c_int;
                                while Miw < Miwmax {
                                    'port_c_scope_23568: {
                                        let mut v: [::core::ffi::c_double; 2] = [0.; 2];
                                        iw = *(*iwIdx.offset(ID as isize)).offset(Miw as isize);
                                        if 2 as ::core::ffi::c_int <= numprocs {
                                            MPI_Barrier(comm1);
                                        }
                                        v[0 as ::core::ffi::c_int as usize] =
                                            (*(*tran_transmission.offset(k as isize))
                                                .offset(iw as isize))
                                            .r;
                                        v[1 as ::core::ffi::c_int as usize] =
                                            (*(*tran_transmission.offset(k as isize))
                                                .offset(iw as isize))
                                            .i;
                                        if iw > 0 as ::core::ffi::c_int
                                            && 2 as ::core::ffi::c_int <= numprocs
                                        {
                                            'port_c_scope_23613: {
                                                MPI_Bcast(
                                                    &raw mut v as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    2 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID,
                                                    comm1,
                                                );
                                            }
                                        }
                                        (*(*tran_transmission.offset(k as isize))
                                            .offset(iw as isize))
                                        .r = v[0 as ::core::ffi::c_int as usize];
                                        (*(*tran_transmission.offset(k as isize))
                                            .offset(iw as isize))
                                        .i = v[1 as ::core::ffi::c_int as usize];
                                    }
                                    Miw += 1;
                                }
                            }
                        }
                        ID += 1;
                    }
                }
            }
            k += 1;
        }
    }
    free(GC_R as *mut ::core::ffi::c_void);
    free(GC_A as *mut ::core::ffi::c_void);
    free(SigmaL_R as *mut ::core::ffi::c_void);
    free(SigmaL_A as *mut ::core::ffi::c_void);
    free(SigmaR_R as *mut ::core::ffi::c_void);
    free(SigmaR_A as *mut ::core::ffi::c_void);
    free(GRR as *mut ::core::ffi::c_void);
    free(GRL as *mut ::core::ffi::c_void);
    free(v2 as *mut ::core::ffi::c_void);
    free(v1 as *mut ::core::ffi::c_void);
    'port_c_scope_23452: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_23464: {
                free(*iwIdx.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(iwIdx as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn MTRAN_Current(
    mut comm1: MPI_Comm,
    mut numprocs: ::core::ffi::c_int,
    mut myid: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP_e: *mut ::core::ffi::c_double,
    mut E_Temp: ::core::ffi::c_double,
    mut NUM_c: ::core::ffi::c_int,
    mut NUM_e: *mut ::core::ffi::c_int,
    mut H00_e: *mut *mut *mut dcomplex,
    mut S00_e: *mut *mut dcomplex,
    mut H01_e: *mut *mut *mut dcomplex,
    mut S01_e: *mut *mut dcomplex,
    mut HCC: *mut *mut dcomplex,
    mut HCL: *mut *mut dcomplex,
    mut HCR: *mut *mut dcomplex,
    mut SCC: *mut dcomplex,
    mut SCL: *mut dcomplex,
    mut SCR: *mut dcomplex,
    mut tran_surfgreen_iteration_max: ::core::ffi::c_double,
    mut tran_surfgreen_eps: ::core::ffi::c_double,
    mut current: *mut ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut GRL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GRR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GC_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GC_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaL_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaL_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaR_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaR_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut v1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut v2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sinv: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut kvec: [::core::ffi::c_double; 2] = [0.; 2];
    let mut value: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Beta: ::core::ffi::c_double = 0.;
    let mut xL: ::core::ffi::c_double = 0.;
    let mut xR: ::core::ffi::c_double = 0.;
    let mut fL: ::core::ffi::c_double = 0.;
    let mut fR: ::core::ffi::c_double = 0.;
    let mut my_current: [::core::ffi::c_double; 4] = [0.; 4];
    let mut iw: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 99 as ::core::ffi::c_int;
    let mut iwIdx: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Miw: ::core::ffi::c_int = 0;
    let mut Miwmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut status: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    Beta = 1.0f64 / kB / E_Temp;
    v1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    v2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    GRL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    GRR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    GC_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    GC_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaL_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaL_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaR_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaR_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    Sinv = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    TRAN_Calc_Sinv(NUM_c, SCC, Sinv);
    kvec[0 as ::core::ffi::c_int as usize] = k2;
    kvec[1 as ::core::ffi::c_int as usize] = k3;
    iwIdx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    Miwmax = CGlobals::Tran_current_num_step / numprocs + 1 as ::core::ffi::c_int;
    'port_c_scope_22156: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_23061: {
                let fresh24 = &raw mut *iwIdx.offset(i as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(Miwmax as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    TRAN_Distribute_Node_Idx(
        0 as ::core::ffi::c_int,
        CGlobals::Tran_current_num_step - 1 as ::core::ffi::c_int,
        numprocs,
        Miwmax,
        iwIdx,
    );
    'port_c_scope_22158: {
        k = 0 as ::core::ffi::c_int;
        while k <= SpinP_switch {
            my_current[k as usize] = 0.0f64;
            k += 1;
        }
    }
    'port_c_scope_22159: {
        Miw = 0 as ::core::ffi::c_int;
        while Miw < Miwmax {
            'port_c_scope_22378: {
                iw = *(*iwIdx.offset(myid as isize)).offset(Miw as isize);
                if iw >= 0 as ::core::ffi::c_int {
                    'port_c_scope_22382: {
                        w.r = CGlobals::Tran_current_lower_bound
                            + iw as ::core::ffi::c_double * CGlobals::Tran_current_energy_step;
                        w.i = CGlobals::Tran_current_im_energy;
                        'port_c_scope_22385: {
                            k = 0 as ::core::ffi::c_int;
                            while k <= SpinP_switch {
                                'port_c_scope_22389: {
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(k as isize),
                                        *(*H01_e.offset(iside as isize)).offset(k as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRL,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRL,
                                        NUM_c,
                                        *HCL.offset(k as isize),
                                        SCL,
                                        SigmaL_R,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(k as isize),
                                        *(*H01_e.offset(iside as isize)).offset(k as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRR,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRR,
                                        NUM_c,
                                        *HCR.offset(k as isize),
                                        SCR,
                                        SigmaR_R,
                                    );
                                    TRAN_Calc_CentGreen(
                                        w,
                                        NUM_c,
                                        SigmaL_R,
                                        SigmaR_R,
                                        *HCC.offset(k as isize),
                                        SCC,
                                        GC_R,
                                    );
                                    w.i = -w.i;
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(k as isize),
                                        *(*H01_e.offset(iside as isize)).offset(k as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRL,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRL,
                                        NUM_c,
                                        *HCL.offset(k as isize),
                                        SCL,
                                        SigmaL_A,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(k as isize),
                                        *(*H01_e.offset(iside as isize)).offset(k as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRR,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRR,
                                        NUM_c,
                                        *HCR.offset(k as isize),
                                        SCR,
                                        SigmaR_A,
                                    );
                                    TRAN_Calc_CentGreen(
                                        w,
                                        NUM_c,
                                        SigmaL_A,
                                        SigmaR_A,
                                        *HCC.offset(k as isize),
                                        SCC,
                                        GC_A,
                                    );
                                    w.i = -w.i;
                                    TRAN_Calc_OneTransmission(
                                        NUM_c,
                                        SigmaL_R,
                                        SigmaL_A,
                                        SigmaR_R,
                                        SigmaR_A,
                                        GC_R,
                                        GC_A,
                                        v1,
                                        v2,
                                        &raw mut value,
                                    );
                                    xL = (w.r - *ChemP_e.offset(0 as ::core::ffi::c_int as isize))
                                        * Beta;
                                    fL = 1.0f64 / (1.0f64 + exp(xL));
                                    xR = (w.r - *ChemP_e.offset(1 as ::core::ffi::c_int as isize))
                                        * Beta;
                                    fR = 1.0f64 / (1.0f64 + exp(xR));
                                    my_current[k as usize] -=
                                        (fL - fR) * value.r * CGlobals::Tran_current_energy_step
                                            / (2.0f64 * PI);
                                    if CGlobals::TRAN_CurrentDensity == 1 as ::core::ffi::c_int {
                                        TRAN_Calc_CurrentDensity(
                                            NUM_c,
                                            GC_R,
                                            SigmaL_R,
                                            SigmaR_R,
                                            *CGlobals::VCC.offset(k as isize),
                                            Sinv,
                                            &raw mut kvec as *mut ::core::ffi::c_double,
                                            fL,
                                            fR,
                                            CGlobals::Tran_current_energy_step,
                                            *CGlobals::JLocSym.offset(k as isize),
                                            *CGlobals::JLocASym.offset(k as isize),
                                            *CGlobals::RhoNL.offset(k as isize),
                                            *CGlobals::Jmat.offset(k as isize),
                                        );
                                    }
                                }
                                k += 1;
                            }
                        }
                    }
                }
            }
            Miw += 1;
        }
    }
    'port_c_scope_22160: {
        k = 0 as ::core::ffi::c_int;
        while k <= SpinP_switch {
            'port_c_scope_22301: {
                if 2 as ::core::ffi::c_int <= numprocs {
                    'port_c_scope_22313: {
                        MPI_Allreduce(
                            (&raw mut my_current as *mut ::core::ffi::c_double).offset(k as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            current.offset(k as isize) as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                as MPI_Op,
                            comm1,
                        );
                    }
                } else {
                    'port_c_scope_22314: {
                        *current.offset(k as isize) = my_current[k as usize];
                    }
                }
                *current.offset(k as isize) *= 0.0066236178f64;
            }
            k += 1;
        }
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        *current.offset(1 as ::core::ffi::c_int as isize) =
            *current.offset(0 as ::core::ffi::c_int as isize);
    }
    free(GC_R as *mut ::core::ffi::c_void);
    free(GC_A as *mut ::core::ffi::c_void);
    free(SigmaL_R as *mut ::core::ffi::c_void);
    free(SigmaL_A as *mut ::core::ffi::c_void);
    free(SigmaR_R as *mut ::core::ffi::c_void);
    free(SigmaR_A as *mut ::core::ffi::c_void);
    free(GRR as *mut ::core::ffi::c_void);
    free(GRL as *mut ::core::ffi::c_void);
    free(v2 as *mut ::core::ffi::c_void);
    free(v1 as *mut ::core::ffi::c_void);
    free(Sinv as *mut ::core::ffi::c_void);
    'port_c_scope_22173: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_22185: {
                free(*iwIdx.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(iwIdx as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn MTRAN_Output_Transmission(
    mut comm1: MPI_Comm,
    mut ID: ::core::ffi::c_int,
    mut fname: *mut ::core::ffi::c_char,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut tran_transmission_energydiv: ::core::ffi::c_int,
    mut tran_transmission_energyrange: *mut ::core::ffi::c_double,
    mut tran_transmission: *mut *mut dcomplex,
) {
    let mut iw: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut myid: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_rank(comm1, &raw mut myid);
    if myid != ID {
        'port_c_scope_21489: {
            return;
        }
    }
    printf(
        b"  %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        fname,
    );
    fflush(CGlobals::stdout);
    fp = fopen(fname, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_21443: {
            printf(
                b"\ncannot open file to write transmission\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            exit(0 as ::core::ffi::c_int);
        }
    }
    fprintf(
        fp,
        b"#/************************************************************/\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#  Current:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    convert the unit from a.u to ampere\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    The unit of current is given by eEh/bar{h} in\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    atomic unit, where e is the elementary charge,\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    Eh Hartree, and bar{h} h/{2pi} given by\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    e = 1.60217653 * 10^{-19} C\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    Eh = 4.35974417 * 10^{-18} J\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    bar{h} = 1.05457168 * 10^{-34} J s\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    Therefore,\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    1 a.u.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    = 1.60217653 * 10^{-19} C * 4.35974417 * 10^{-18} J\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    / (1.05457168 * 10^{-34} J s )\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    = 6.6236178 * 10^{-3} [Cs^{-1}=ampere]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#  Electric potential:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    convert the unit from a.u to volt\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    The unit of electric potential is given by Eh/e in\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    atomic unit.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    Therefore,\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    1 a.u.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    = 4.35974417 * 10^{-18} J/ (1.60217653 * 10^{-19} C)\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    = 27.21138 [JC^{-1}=volt]\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    This allows us to consider that the difference of 1 eV in\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    the chemical potential of leads can be regarded as 1 volt.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#***********************************************************/\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"# k2= %8.4f  k3= %8.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
        k2,
        k3,
    );
    fprintf(
        fp,
        b"# SpinP_switch= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        SpinP_switch,
    );
    fprintf(
        fp,
        b"# Chemical potential (eV)      Left, Right Leads=% 9.6e % 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] * eV2Hartree,
        CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] * eV2Hartree,
    );
    fprintf(
        fp,
        b"# Chemical potential (Hartree) Left, Right Leads=% 9.6e % 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize],
        CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize],
    );
    fprintf(
        fp,
        b"# diff Chemical potential (eV)     =% 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
            - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize])
            * eV2Hartree,
    );
    fprintf(
        fp,
        b"# diff Chemical potential (Hartree)=% 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
            - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize],
    );
    fprintf(
        fp,
        b"# tran_transmission_energydiv= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        tran_transmission_energydiv,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"# iw w.real(au) w.imag(au) w.real(eV) w.imag(eV) trans.real(up) trans.imag(up) trans.real(down) trans.imag(down)\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_20899: {
        iw = 0 as ::core::ffi::c_int;
        while iw < tran_transmission_energydiv {
            'port_c_scope_20910: {
                w.r = *tran_transmission_energyrange.offset(0 as ::core::ffi::c_int as isize)
                    + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    - CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    + (*tran_transmission_energyrange.offset(1 as ::core::ffi::c_int as isize)
                        - *tran_transmission_energyrange.offset(0 as ::core::ffi::c_int as isize))
                        * iw as ::core::ffi::c_double
                        / (tran_transmission_energydiv - 1 as ::core::ffi::c_int)
                            as ::core::ffi::c_double;
                w.i = *tran_transmission_energyrange.offset(2 as ::core::ffi::c_int as isize);
                fprintf(
                    fp,
                    b"%3d % 9.6e % 9.6e % 9.6e % 9.6e % 9.6e % 9.6e % 9.6e % 9.6e\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    iw,
                    w.r,
                    w.i,
                    w.r * eV2Hartree,
                    w.i * eV2Hartree,
                    (*(*tran_transmission.offset(0 as ::core::ffi::c_int as isize))
                        .offset(iw as isize))
                    .r,
                    (*(*tran_transmission.offset(0 as ::core::ffi::c_int as isize))
                        .offset(iw as isize))
                    .i,
                    (*(*tran_transmission.offset(1 as ::core::ffi::c_int as isize))
                        .offset(iw as isize))
                    .r,
                    (*(*tran_transmission.offset(1 as ::core::ffi::c_int as isize))
                        .offset(iw as isize))
                    .i,
                );
            }
            iw += 1;
        }
    }
    fclose(fp);
}
unsafe extern "C" fn MTRAN_Output_Current(
    mut comm1: MPI_Comm,
    mut fname: *mut ::core::ffi::c_char,
    mut TRAN_TKspace_grid2: ::core::ffi::c_int,
    mut TRAN_TKspace_grid3: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut current: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut iw: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut crt0: ::core::ffi::c_double = 0.;
    let mut crt1: ::core::ffi::c_double = 0.;
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut myid: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_rank(comm1, &raw mut myid);
    if myid != Host_ID {
        'port_c_scope_20716: {
            return;
        }
    }
    printf(
        b"  %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        fname,
    );
    fp = fopen(fname, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_20674: {
            printf(
                b"\ncannot open file to write current\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b"write current to stdout\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(0 as ::core::ffi::c_int);
        }
    }
    crt0 = 0.0f64;
    crt1 = 0.0f64;
    'port_c_scope_19986: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < TRAN_TKspace_grid2 {
            'port_c_scope_20613: {
                'port_c_scope_20614: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < TRAN_TKspace_grid3 {
                        'port_c_scope_20618: {
                            crt0 += *(*(*current.offset(i2 as isize)).offset(i3 as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                            crt1 += *(*(*current.offset(i2 as isize)).offset(i3 as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    crt0 /= (TRAN_TKspace_grid2 * TRAN_TKspace_grid3) as ::core::ffi::c_double;
    crt1 /= (TRAN_TKspace_grid2 * TRAN_TKspace_grid3) as ::core::ffi::c_double;
    fprintf(
        fp,
        b"#/************************************************************/\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#  Current:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    convert the unit from a.u to ampere\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    The unit of current is given by eEh/bar{h} in\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    atomic unit, where e is the elementary charge,\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    Eh Hartree, and bar{h} h/{2pi} given by\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    e = 1.60217653 * 10^{-19} C\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    Eh = 4.35974417 * 10^{-18} J\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    bar{h} = 1.05457168 * 10^{-34} J s\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    Therefore,\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    1 a.u.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    = 1.60217653 * 10^{-19} C * 4.35974417 * 10^{-18} J\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    / (1.05457168 * 10^{-34} J s )\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    = 6.6236178 * 10^{-3} [Cs^{-1}=ampere]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#  Electric potential:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    convert the unit from a.u to volt\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    The unit of electric potential is given by Eh/e in\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    atomic unit.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    Therefore,\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    1 a.u.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    = 4.35974417 * 10^{-18} J/ (1.60217653 * 10^{-19} C)\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    = 27.21138 [JC^{-1}=volt]\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#    This allows us to consider that the difference of 1 eV in\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"#    the chemical potential of leads can be regarded as 1 volt.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"#***********************************************************/\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"# SpinP_switch= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        SpinP_switch,
    );
    fprintf(
        fp,
        b"# Chemical potential (eV)      Left, Right Leads=% 9.6e % 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] * eV2Hartree,
        CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] * eV2Hartree,
    );
    fprintf(
        fp,
        b"# Chemical potential (Hartree) Left, Right Leads=% 9.6e % 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize],
        CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize],
    );
    fprintf(
        fp,
        b"# diff Chemical potential (eV)     =% 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
            - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize])
            * eV2Hartree,
    );
    fprintf(
        fp,
        b"# diff Chemical potential (Hartree)=% 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
            - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize],
    );
    fprintf(
        fp,
        b"# Corresponding bias voltage (Volt)=% 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
            - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize])
            * 27.21138f64,
    );
    fprintf(
        fp,
        b"# average current for up and down spins (ampere)=% 9.6e % 9.6e\n\0" as *const u8
            as *const ::core::ffi::c_char,
        crt0,
        crt1,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"# i2 i3 k2 k3  current (ampere, up spin)  current (ampere, down spin)\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_20038: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < TRAN_TKspace_grid2 {
            'port_c_scope_20057: {
                k2 = -0.5f64
                    + (2.0f64 * i2 as ::core::ffi::c_double + 1.0f64)
                        / (2.0f64 * TRAN_TKspace_grid2 as ::core::ffi::c_double);
                'port_c_scope_20059: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < TRAN_TKspace_grid3 {
                        'port_c_scope_20063: {
                            k3 = -0.5f64
                                + (2.0f64 * i3 as ::core::ffi::c_double + 1.0f64)
                                    / (2.0f64 * TRAN_TKspace_grid3 as ::core::ffi::c_double);
                            fprintf(
                                fp,
                                b"%3d %3d %8.4f %8.4f % 9.6e % 9.6e\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i2,
                                i3,
                                k2,
                                k3,
                                *(*(*current.offset(i2 as isize)).offset(i3 as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*(*current.offset(i2 as isize)).offset(i3 as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                            );
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    fprintf(fp, b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    fclose(fp);
}
unsafe extern "C" fn MTRAN_Output_Conductance(
    mut comm1: MPI_Comm,
    mut fname: *mut ::core::ffi::c_char,
    mut T_k_ID: *mut ::core::ffi::c_int,
    mut T_knum: ::core::ffi::c_int,
    mut TRAN_TKspace_grid2: ::core::ffi::c_int,
    mut TRAN_TKspace_grid3: ::core::ffi::c_int,
    mut T_IGrids2: *mut ::core::ffi::c_int,
    mut T_IGrids3: *mut ::core::ffi::c_int,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut tran_transmission_energydiv: ::core::ffi::c_int,
    mut tran_transmission_energyrange: *mut ::core::ffi::c_double,
    mut tran_transmission: *mut *mut *mut *mut dcomplex,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut iw: ::core::ffi::c_int = 0;
    let mut iw0: ::core::ffi::c_int = 0;
    let mut iw1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut ii2: ::core::ffi::c_int = 0;
    let mut ii3: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut Av_ChemP: ::core::ffi::c_double = 0.;
    let mut conductance: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut w0: ::core::ffi::c_double = 0.;
    let mut w1: ::core::ffi::c_double = 0.0f64;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut wm: ::core::ffi::c_double = 0.;
    let mut wn: ::core::ffi::c_double = 0.;
    let mut cond: [::core::ffi::c_double; 2] = [0.; 2];
    let mut myid: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_rank(comm1, &raw mut myid);
    if myid == Host_ID {
        printf(
            b"  %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
        );
    }
    conductance = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(TRAN_TKspace_grid2 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_18673: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < TRAN_TKspace_grid2 {
            'port_c_scope_19768: {
                let fresh22 = &raw mut *conductance.offset(i2 as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(TRAN_TKspace_grid3 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_19770: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < TRAN_TKspace_grid3 {
                        'port_c_scope_19774: {
                            let fresh23 =
                                &raw mut *(*conductance.offset(i2 as isize)).offset(i3 as isize);
                            *fresh23 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_19776: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < 2 as ::core::ffi::c_int {
                                    'port_c_scope_19780: {
                                        *(*(*conductance.offset(i2 as isize))
                                            .offset(i3 as isize))
                                        .offset(spin as isize) = 0.0f64;
                                    }
                                    spin += 1;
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
    Av_ChemP = 0.50f64
        * (CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
            + CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize]);
    po = 0 as ::core::ffi::c_int;
    'port_c_scope_18676: {
        iw = 0 as ::core::ffi::c_int;
        while iw < tran_transmission_energydiv {
            'port_c_scope_19626: {
                w0 = w1;
                w1 = *tran_transmission_energyrange.offset(0 as ::core::ffi::c_int as isize)
                    + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    - CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    + (*tran_transmission_energyrange.offset(1 as ::core::ffi::c_int as isize)
                        - *tran_transmission_energyrange.offset(0 as ::core::ffi::c_int as isize))
                        * iw as ::core::ffi::c_double
                        / (tran_transmission_energydiv - 1 as ::core::ffi::c_int)
                            as ::core::ffi::c_double;
                if Av_ChemP < w1 + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    && po == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_19631: {
                        po = 1 as ::core::ffi::c_int;
                        iw0 = iw - 1 as ::core::ffi::c_int;
                        iw1 = iw;
                        e0 = w0 + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize];
                        e1 = w1 + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize];
                    }
                }
            }
            iw += 1;
        }
    }
    wm = (Av_ChemP - e0) / (e1 - e0);
    wn = (e1 - Av_ChemP) / (e1 - e0);
    'port_c_scope_18679: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_19283: {
                'port_c_scope_19284: {
                    k = 0 as ::core::ffi::c_int;
                    while k < T_knum {
                        'port_c_scope_19288: {
                            ID = *T_k_ID.offset(k as isize);
                            k2 = *T_KGrids2.offset(k as isize);
                            k3 = *T_KGrids3.offset(k as isize);
                            i2 = *T_IGrids2.offset(k as isize);
                            i3 = *T_IGrids3.offset(k as isize);
                            ii2 = TRAN_TKspace_grid2 - 1 as ::core::ffi::c_int - i2;
                            ii3 = TRAN_TKspace_grid3 - 1 as ::core::ffi::c_int - i3;
                            if myid == ID {
                                'port_c_scope_19357: {
                                    *(*(*conductance.offset(i2 as isize)).offset(i3 as isize))
                                        .offset(spin as isize) = (*(*(*(*tran_transmission
                                        .offset(i2 as isize))
                                    .offset(i3 as isize))
                                    .offset(spin as isize))
                                    .offset(iw0 as isize))
                                    .r * wn
                                        + (*(*(*(*tran_transmission.offset(i2 as isize))
                                            .offset(i3 as isize))
                                        .offset(spin as isize))
                                        .offset(iw1 as isize))
                                        .r * wm;
                                    *(*(*conductance.offset(ii2 as isize)).offset(ii3 as isize))
                                        .offset(spin as isize) =
                                        *(*(*conductance.offset(i2 as isize)).offset(i3 as isize))
                                            .offset(spin as isize);
                                    if SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_19362: {
                                            *(*(*conductance.offset(i2 as isize))
                                                .offset(i3 as isize))
                                            .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*(*conductance.offset(i2 as isize))
                                                    .offset(i3 as isize))
                                                .offset(0 as ::core::ffi::c_int as isize);
                                            *(*(*conductance.offset(ii2 as isize))
                                                .offset(ii3 as isize))
                                            .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*(*conductance.offset(ii2 as isize))
                                                    .offset(ii3 as isize))
                                                .offset(0 as ::core::ffi::c_int as isize);
                                        }
                                    }
                                }
                            }
                            MPI_Bcast(
                                *(*conductance.offset(i2 as isize)).offset(i3 as isize)
                                    as *mut ::core::ffi::c_void,
                                2 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                ID,
                                comm1,
                            );
                            MPI_Bcast(
                                *(*conductance.offset(ii2 as isize)).offset(ii3 as isize)
                                    as *mut ::core::ffi::c_void,
                                2 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                ID,
                                comm1,
                            );
                        }
                        k += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_18680: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_19194: {
                cond[spin as usize] = 0.0f64;
                'port_c_scope_19196: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < TRAN_TKspace_grid2 {
                        'port_c_scope_19222: {
                            'port_c_scope_19223: {
                                i3 = 0 as ::core::ffi::c_int;
                                while i3 < TRAN_TKspace_grid3 {
                                    'port_c_scope_19227: {
                                        cond[spin as usize] += *(*(*conductance
                                            .offset(i2 as isize))
                                        .offset(i3 as isize))
                                        .offset(spin as isize);
                                    }
                                    i3 += 1;
                                }
                            }
                        }
                        i2 += 1;
                    }
                }
                cond[spin as usize] = cond[spin as usize]
                    / (TRAN_TKspace_grid2 * TRAN_TKspace_grid3) as ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_19176: {
            cond[1 as ::core::ffi::c_int as usize] = cond[0 as ::core::ffi::c_int as usize];
        }
    }
    if myid == Host_ID {
        'port_c_scope_18746: {
            fp = fopen(fname, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if fp.is_null() {
                'port_c_scope_19134: {
                    printf(
                        b"\ncannot open file to write conductance\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    exit(0 as ::core::ffi::c_int);
                }
            }
            fprintf(
                fp,
                b"#/************************************************************/\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp,
                b"#  Conductance:\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp,
                b"#    G0 = e^2/h\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#       = (1.60217653 * 10^{-19})^2/(6.626076 * 10^{-34})\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#       = 3.87404194169 * 10^{-5} [C^2 J^{-1} s^{-1}]\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#    note that\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#    e = 1.60217653 * 10^{-19} C\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#    h = 6.626076 * 10^{-34} J s\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#***********************************************************/\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp,
                b"# SpinP_switch= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                SpinP_switch,
            );
            fprintf(
                fp,
                b"# Chemical potential (eV)      Left, Right Leads=% 9.6e % 9.6e\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] * eV2Hartree,
                CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] * eV2Hartree,
            );
            fprintf(
                fp,
                b"# Chemical potential (Hartree) Left, Right Leads=% 9.6e % 9.6e\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize],
                CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp,
                b"# diff Chemical potential (eV)     =% 9.6e\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize])
                    * eV2Hartree,
            );
            fprintf(
                fp,
                b"# diff Chemical potential (Hartree)=% 9.6e\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp,
                b"# Corresponding bias voltage (Volt)=% 9.6e\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                    - CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize])
                    * 27.21138f64,
            );
            fprintf(
                fp,
                b"# average conductance for up and down spins (G0)=% 9.6e % 9.6e\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                cond[0 as ::core::ffi::c_int as usize],
                cond[1 as ::core::ffi::c_int as usize],
            );
            fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp,
                b"# i2 i3 k2 k3  conductance (G0, up spin)  conductance (G0, down spin)\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_18770: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < TRAN_TKspace_grid2 {
                    'port_c_scope_18781: {
                        k2 = -0.5f64
                            + (2.0f64 * i2 as ::core::ffi::c_double + 1.0f64)
                                / (2.0f64 * TRAN_TKspace_grid2 as ::core::ffi::c_double);
                        'port_c_scope_18783: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < TRAN_TKspace_grid3 {
                                'port_c_scope_18787: {
                                    k3 = -0.5f64
                                        + (2.0f64 * i3 as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64
                                                * TRAN_TKspace_grid3 as ::core::ffi::c_double);
                                    fprintf(
                                        fp,
                                        b"%3d %3d %8.4f %8.4f % 9.6e % 9.6e\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i2,
                                        i3,
                                        k2,
                                        k3,
                                        *(*(*conductance.offset(i2 as isize)).offset(i3 as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                        *(*(*conductance.offset(i2 as isize)).offset(i3 as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                    );
                                }
                                i3 += 1;
                            }
                        }
                    }
                    i2 += 1;
                }
            }
            fclose(fp);
        }
    }
    'port_c_scope_18683: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < TRAN_TKspace_grid2 {
            'port_c_scope_18695: {
                'port_c_scope_18696: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < TRAN_TKspace_grid3 {
                        'port_c_scope_18712: {
                            free(*(*conductance.offset(i2 as isize)).offset(i3 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i3 += 1;
                    }
                }
                free(*conductance.offset(i2 as isize) as *mut ::core::ffi::c_void);
            }
            i2 += 1;
        }
    }
    free(conductance as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn MTRAN_Input(
    mut comm1: MPI_Comm,
    mut argc: ::core::ffi::c_int,
    mut fname: *mut ::core::ffi::c_char,
    mut ChemP_e: *mut ::core::ffi::c_double,
    mut TRAN_TKspace_grid2: *mut ::core::ffi::c_int,
    mut TRAN_TKspace_grid3: *mut ::core::ffi::c_int,
    mut SpinP_switch: *mut ::core::ffi::c_int,
    mut E_Temp: *mut ::core::ffi::c_double,
    mut tran_surfgreen_iteration_max: *mut ::core::ffi::c_int,
    mut tran_surfgreen_eps: *mut ::core::ffi::c_double,
    mut tran_transmission_on: *mut ::core::ffi::c_int,
    mut tran_transmission_energyrange: *mut ::core::ffi::c_double,
    mut tran_transmission_energydiv: *mut ::core::ffi::c_int,
    mut tran_transmission: *mut *mut *mut *mut *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut side0: ::core::ffi::c_int = 0;
    let mut side1: ::core::ffi::c_int = 0;
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut Beta: ::core::ffi::c_double = 0.;
    let mut f0: ::core::ffi::c_double = 0.;
    let mut f1: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut tmpx0: ::core::ffi::c_double = 0.;
    let mut tmpx1: ::core::ffi::c_double = 0.;
    let mut Av_ChemP: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; 200] = ::core::mem::transmute::<
        [u8; 200],
        [::core::ffi::c_char; 200],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_rank(comm1, &raw mut myid);
    if input_open(fname) == 0 as ::core::ffi::c_int {
        'port_c_scope_28806: {
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"On\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"NC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    input_string2int(
        b"scf.SpinPolarization\0" as *const u8 as *const ::core::ffi::c_char,
        SpinP_switch,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_double(
        b"scf.ElectronicTemperature\0" as *const u8 as *const ::core::ffi::c_char,
        E_Temp,
        300 as ::core::ffi::c_int as ::core::ffi::c_double,
    );
    *E_Temp = *E_Temp / eV2Hartree;
    Beta = 1.0f64 / kB / *E_Temp;
    input_int(
        b"NEGF.Surfgreen.iterationmax\0" as *const u8 as *const ::core::ffi::c_char,
        tran_surfgreen_iteration_max,
        600 as ::core::ffi::c_int,
    );
    input_double(
        b"NEGF.Surfgreen.convergeeps\0" as *const u8 as *const ::core::ffi::c_char,
        tran_surfgreen_eps,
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
    i_vec2[0 as ::core::ffi::c_int as usize] = i_vec[0 as ::core::ffi::c_int as usize];
    i_vec2[1 as ::core::ffi::c_int as usize] = i_vec[1 as ::core::ffi::c_int as usize];
    input_intv(
        b"NEGF.tran.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    *TRAN_TKspace_grid2 = i_vec[0 as ::core::ffi::c_int as usize];
    *TRAN_TKspace_grid3 = i_vec[1 as ::core::ffi::c_int as usize];
    if *TRAN_TKspace_grid2 <= 0 as ::core::ffi::c_int {
        'port_c_scope_28605: {
            printf(
                b"NEGF.tran.Kgrid should be over 1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    }
    if *TRAN_TKspace_grid3 <= 0 as ::core::ffi::c_int {
        'port_c_scope_28583: {
            printf(
                b"NEGF.tran.Kgrid should be over 1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    }
    input_logical(
        b"NEGF.tran.on\0" as *const u8 as *const ::core::ffi::c_char,
        tran_transmission_on,
        1 as ::core::ffi::c_int,
    );
    if !tran_transmission_on.is_null() {
        'port_c_scope_28346: {
            i = 0 as ::core::ffi::c_int;
            let fresh32 = i;
            i = i + 1;
            r_vec[fresh32 as usize] = -10.0f64;
            let fresh33 = i;
            i = i + 1;
            r_vec[fresh33 as usize] = 10.0f64;
            let fresh34 = i;
            i = i + 1;
            r_vec[fresh34 as usize] = 1.0e-3f64;
            input_doublev(
                b"NEGF.tran.energyrange\0" as *const u8 as *const ::core::ffi::c_char,
                i,
                tran_transmission_energyrange as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            *tran_transmission_energyrange.offset(0 as ::core::ffi::c_int as isize) /= eV2Hartree;
            *tran_transmission_energyrange.offset(1 as ::core::ffi::c_int as isize) /= eV2Hartree;
            *tran_transmission_energyrange.offset(2 as ::core::ffi::c_int as isize) /= eV2Hartree;
            input_int(
                b"NEGF.tran.energydiv\0" as *const u8 as *const ::core::ffi::c_char,
                tran_transmission_energydiv,
                200 as ::core::ffi::c_int,
            );
            *tran_transmission = malloc(
                (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                    .wrapping_mul(*TRAN_TKspace_grid2 as size_t),
            ) as *mut *mut *mut *mut dcomplex
                as *mut *mut *mut *mut dcomplex;
            'port_c_scope_28372: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < *TRAN_TKspace_grid2 {
                    'port_c_scope_28376: {
                        let fresh35 = &raw mut *(*tran_transmission).offset(i2 as isize);
                        *fresh35 = malloc(
                            (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                .wrapping_mul(*TRAN_TKspace_grid3 as size_t),
                        ) as *mut *mut *mut dcomplex;
                        'port_c_scope_28378: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < *TRAN_TKspace_grid3 {
                                'port_c_scope_28382: {
                                    let fresh36 = &raw mut *(*(*tran_transmission)
                                        .offset(i2 as isize))
                                    .offset(i3 as isize);
                                    *fresh36 = malloc(
                                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                            .wrapping_mul(3 as size_t),
                                    )
                                        as *mut *mut dcomplex;
                                    'port_c_scope_28384: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 3 as ::core::ffi::c_int {
                                            'port_c_scope_28388: {
                                                let fresh37 = &raw mut *(*(*(*tran_transmission)
                                                    .offset(i2 as isize))
                                                .offset(i3 as isize))
                                                .offset(i as isize);
                                                *fresh37 = malloc(
                                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                                        .wrapping_mul(
                                                            *tran_transmission_energydiv as size_t,
                                                        ),
                                                )
                                                    as *mut dcomplex;
                                            }
                                            i += 1;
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
        }
    } else {
        'port_c_scope_28347: {
            tran_transmission_energydiv = ::core::ptr::null_mut::<::core::ffi::c_int>();
            *tran_transmission = ::core::ptr::null_mut::<*mut *mut *mut dcomplex>();
        }
    }
    input_logical(
        b"NEGF.bias.apply\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::tran_bias_apply,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::tran_bias_apply == 1 as ::core::ffi::c_int
        && CGlobals::periodic_flag == 1 as ::core::ffi::c_int
    {
        'port_c_scope_28185: {
            let mut tmp: ::core::ffi::c_double = 0.;
            input_double(
                b"NEGF.bias.voltage\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut tmp,
                0.0f64,
            );
            CGlobals::tran_biasvoltage_e[0 as ::core::ffi::c_int as usize] =
                -0.5f64 * tmp / eV2Hartree;
            CGlobals::tran_biasvoltage_e[1 as ::core::ffi::c_int as usize] =
                0.5f64 * tmp / eV2Hartree;
            *ChemP_e.offset(0 as ::core::ffi::c_int as isize) = *ChemP_e
                .offset(0 as ::core::ffi::c_int as isize)
                + CGlobals::tran_biasvoltage_e[0 as ::core::ffi::c_int as usize];
            *ChemP_e.offset(1 as ::core::ffi::c_int as isize) = *ChemP_e
                .offset(1 as ::core::ffi::c_int as isize)
                + CGlobals::tran_biasvoltage_e[1 as ::core::ffi::c_int as usize];
            if myid == 0 as ::core::ffi::c_int {
                'port_c_scope_28194: {
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    printf(
                        b"Chemical potentials were corrected by applying the bias voltage of %6.3f (eV)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        tmp,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"  Left lead:  %15.12f (eV)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *ChemP_e.offset(0 as ::core::ffi::c_int as isize) * eV2Hartree,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"  Right lead: %15.12f (eV)\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *ChemP_e.offset(1 as ::core::ffi::c_int as isize) * eV2Hartree,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    if *ChemP_e.offset(0 as ::core::ffi::c_int as isize)
        < *ChemP_e.offset(1 as ::core::ffi::c_int as isize)
    {
        'port_c_scope_28144: {
            CGlobals::Order_Lead_Side[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Order_Lead_Side[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_28145: {
            CGlobals::Order_Lead_Side[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Order_Lead_Side[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
    }
    input_double(
        b"NEGF.current.energy.step\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Tran_current_energy_step,
        0.01f64,
    );
    if CGlobals::Tran_current_energy_step < 0.0f64 {
        'port_c_scope_28116: {
            printf(
                b"NEGF.bias.neq.energy.step should be positive.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    }
    CGlobals::Tran_current_energy_step /= eV2Hartree;
    input_double(
        b"NEGF.current.im.energy\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Tran_current_im_energy,
        *tran_transmission_energyrange.offset(2 as ::core::ffi::c_int as isize) * eV2Hartree,
    );
    CGlobals::Tran_current_im_energy /= eV2Hartree;
    input_double(
        b"NEGF.current.cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Tran_current_cutoff,
        1.0e-8f64,
    );
    side0 = CGlobals::Order_Lead_Side[0 as ::core::ffi::c_int as usize];
    side1 = CGlobals::Order_Lead_Side[1 as ::core::ffi::c_int as usize];
    Av_ChemP = 0.5f64 * (*ChemP_e.offset(side0 as isize) + *ChemP_e.offset(side1 as isize));
    x = Av_ChemP;
    po = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_27956: {
            f0 = 1.0f64 / (1.0f64 + exp((x - *ChemP_e.offset(side0 as isize)) * Beta));
            f1 = 1.0f64 / (1.0f64 + exp((x - *ChemP_e.offset(side1 as isize)) * Beta));
            if fabs(f1 - f0) < CGlobals::Tran_current_cutoff {
                'port_c_scope_27975: {
                    po = 1 as ::core::ffi::c_int;
                    x1 = x;
                }
            }
            x += CGlobals::Tran_current_energy_step * 0.1f64;
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    x0 = Av_ChemP - (x1 - Av_ChemP);
    CGlobals::Tran_current_lower_bound = x0;
    CGlobals::Tran_current_num_step =
        ((x1 - x0) / CGlobals::Tran_current_energy_step) as ::core::ffi::c_int;
    if CGlobals::Tran_current_num_step < 10 as ::core::ffi::c_int && myid == 0 as ::core::ffi::c_int
    {
        'port_c_scope_27872: {
            printf(
                b"NEGF.current.energy.step %8.4e seems to be large for the calculation of current in the bias voltage %8.4e\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Tran_current_energy_step * eV2Hartree,
                (*ChemP_e.offset(side1 as isize) - *ChemP_e.offset(side0 as isize))
                    * eV2Hartree,
            );
            printf(
                b"The recommended Tran.current.energy.step is %8.4e (eV).\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (x1 - x0) / 50.0f64 * eV2Hartree,
            );
        }
    }
    input_logical(
        b"NEGF.tran.channel\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_Channel,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::TRAN_Channel == 1 as ::core::ffi::c_int {
        'port_c_scope_27316: {
            input_int(
                b"NEGF.Channel.Nkpoint\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::TRAN_Channel_Nkpoint,
                1 as ::core::ffi::c_int,
            );
            if CGlobals::TRAN_Channel_Nkpoint < 1 as ::core::ffi::c_int {
                'port_c_scope_27833: {
                    printf(
                        b"NEGF.Channel.Nkpoint must be >= 1 \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(1 as ::core::ffi::c_int);
                }
            }
            CGlobals::TRAN_Channel_kpoint = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nkpoint as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_27320: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_27797: {
                        let fresh38 = &raw mut *CGlobals::TRAN_Channel_kpoint.offset(i as isize);
                        *fresh38 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            fp = input_find(b"<NEGF.Channel.kpoint\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_27633: {
                    'port_c_scope_27681: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::TRAN_Channel_Nkpoint - 1 as ::core::ffi::c_int {
                            'port_c_scope_27735: {
                                fgets(&raw mut buf as *mut ::core::ffi::c_char, BUFSIZE, fp);
                                sscanf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*CGlobals::TRAN_Channel_kpoint.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::TRAN_Channel_kpoint.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    fscanf(
                        fp,
                        b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                        (*CGlobals::TRAN_Channel_kpoint.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (*CGlobals::TRAN_Channel_kpoint.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                    );
                    if input_last(
                        b"NEGF.Channel.kpoint>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_27685: {
                            printf(
                                b"Format error for NEGF.Channel.kpoint\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            MPI_Finalize();
                            exit(1 as ::core::ffi::c_int);
                        }
                    }
                }
            } else if CGlobals::TRAN_Channel_Nkpoint == 1 as ::core::ffi::c_int {
                'port_c_scope_27636: {
                    *(*CGlobals::TRAN_Channel_kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                    *(*CGlobals::TRAN_Channel_kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
                }
            } else if CGlobals::TRAN_Channel_Nkpoint > 1 as ::core::ffi::c_int {
                'port_c_scope_27639: {
                    printf(
                        b"NEGF.Channel.Nkpoint > 1 and NEGF.Channel.kpoint is NOT found \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(1 as ::core::ffi::c_int);
                }
            }
            if myid == Host_ID {
                'port_c_scope_27590: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TRAN_Channel_Nkpoint {
                        printf(
                            b"  TRAN_Channel_kpoint %2d  %10.6f  %10.6f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *(*CGlobals::TRAN_Channel_kpoint.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*CGlobals::TRAN_Channel_kpoint.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                        );
                        i += 1;
                    }
                }
            }
            input_int(
                b"NEGF.Channel.Nenergy\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::TRAN_Channel_Nenergy,
                1 as ::core::ffi::c_int,
            );
            if CGlobals::TRAN_Channel_Nenergy < 1 as ::core::ffi::c_int {
                'port_c_scope_27562: {
                    printf(
                        b"NEGF.Channel.Nenergy must be >= 1 \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(1 as ::core::ffi::c_int);
                }
            }
            CGlobals::TRAN_Channel_energy = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nenergy as size_t),
            ) as *mut ::core::ffi::c_double;
            fp = input_find(b"<NEGF.Channel.Energy\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_27414: {
                    'port_c_scope_27449: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::TRAN_Channel_Nenergy - 1 as ::core::ffi::c_int {
                            'port_c_scope_27495: {
                                fgets(&raw mut buf as *mut ::core::ffi::c_char, BUFSIZE, fp);
                                sscanf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::TRAN_Channel_energy.offset(i as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    fscanf(
                        fp,
                        b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::TRAN_Channel_energy.offset(i as isize)
                            as *mut ::core::ffi::c_double,
                    );
                    if input_last(
                        b"NEGF.Channel.Energy>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_27453: {
                            printf(
                                b"Format error for NEGF.Channel.energy\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            MPI_Finalize();
                            exit(1 as ::core::ffi::c_int);
                        }
                    }
                }
            } else if CGlobals::TRAN_Channel_Nenergy == 1 as ::core::ffi::c_int {
                'port_c_scope_27417: {
                    *CGlobals::TRAN_Channel_energy.offset(0 as ::core::ffi::c_int as isize) =
                        0.0f64;
                }
            } else if CGlobals::TRAN_Channel_Nenergy > 1 as ::core::ffi::c_int {
                'port_c_scope_27420: {
                    printf(
                        b"NEGF.Channel.Nenergy > 1 and NEGF.Channel.energy is NOT found \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(1 as ::core::ffi::c_int);
                }
            }
            'port_c_scope_27327: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TRAN_Channel_Nenergy {
                    'port_c_scope_27375: {
                        if myid == Host_ID {
                            printf(
                                b"  TRAN_Channel_energy %2d  %10.6f eV\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i,
                                *CGlobals::TRAN_Channel_energy.offset(i as isize),
                            );
                        }
                        *CGlobals::TRAN_Channel_energy.offset(i as isize) /= eV2Hartree;
                    }
                    i += 1;
                }
            }
            input_int(
                b"NEGF.Channel.Num\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::TRAN_Channel_Num,
                5 as ::core::ffi::c_int,
            );
            if myid == Host_ID {
                printf(
                    b"  TRAN_Channel_Num %d \n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::TRAN_Channel_Num,
                );
            }
            if CGlobals::TRAN_Channel_Num < 0 as ::core::ffi::c_int {
                'port_c_scope_27332: {
                    printf(
                        b"NEGF.Channel.Num must be >= 0 \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    input_logical(
        b"NEGF.tran.CurrentDensity\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_CurrentDensity,
        1 as ::core::ffi::c_int,
    );
    input_logical(
        b"NEGF.OffDiagonalCurrent\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_OffDiagonalCurrent,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
        && CGlobals::TRAN_CurrentDensity != 1 as ::core::ffi::c_int
    {
        'port_c_scope_27273: {
            CGlobals::TRAN_CurrentDensity = 1 as ::core::ffi::c_int;
            if myid == Host_ID {
                printf(
                    b"Since NEGF.OffDiagonalCurrent is on, NEGF.tran.CurrentDensity is automatically set to on.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_27203: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"Parameters for the calculation of the current\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  lower bound:     %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                x0 * eV2Hartree,
            );
            printf(
                b"  upper bound:     %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                x1 * eV2Hartree,
            );
            printf(
                b"  energy step:     %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Tran_current_energy_step * eV2Hartree,
            );
            printf(
                b"  imaginary energy %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Tran_current_im_energy * eV2Hartree,
            );
            printf(
                b"  number of steps: %3d         \n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Tran_current_num_step,
            );
        }
    }
    input_close();
}
unsafe extern "C" fn MTRAN_Input_Sys(
    mut argc: ::core::ffi::c_int,
    mut file: *mut ::core::ffi::c_char,
    mut filepath: *mut ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
    mut tran_interpolate: *mut ::core::ffi::c_int,
    mut interpolate_filename1: *mut ::core::ffi::c_char,
    mut interpolate_filename2: *mut ::core::ffi::c_char,
    mut tranbfilename: *mut ::core::ffi::c_char,
) {
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut r_vec1: [::core::ffi::c_double; 20] = [0.; 20];
    if input_open(file) == 0 as ::core::ffi::c_int {
        'port_c_scope_34809: {
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_string(
        b"System.CurrrentDirectory\0" as *const u8 as *const ::core::ffi::c_char,
        filepath,
        b"./\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_string(
        b"System.Name\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_logical(
        b"NEGF.tran.interpolate\0" as *const u8 as *const ::core::ffi::c_char,
        tran_interpolate,
        0 as ::core::ffi::c_int,
    );
    input_string(
        b"NEGF.tran.interpolate.file1\0" as *const u8 as *const ::core::ffi::c_char,
        interpolate_filename1,
        b"file1.tranb1\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_string(
        b"NEGF.tran.interpolate.file2\0" as *const u8 as *const ::core::ffi::c_char,
        interpolate_filename2,
        b"file2.tranb2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    r_vec[0 as ::core::ffi::c_int as usize] = 1.0f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 0.0f64;
    input_doublev(
        b"NEGF.tran.interpolate.coes\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut r_vec1 as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    CGlobals::interpolate_c1 = r_vec1[0 as ::core::ffi::c_int as usize];
    CGlobals::interpolate_c2 = r_vec1[1 as ::core::ffi::c_int as usize];
    if 1.0e-9f64
        < fabs(
            r_vec1[0 as ::core::ffi::c_int as usize] + r_vec1[1 as ::core::ffi::c_int as usize]
                - 1.0f64,
        )
    {
        'port_c_scope_34692: {
            printf(
                b"The sum of coefficients for the interpolation should be unity.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_string(
        b"NEGF.tranb.file\0" as *const u8 as *const ::core::ffi::c_char,
        tranbfilename,
        filename,
    );
    input_close();
}
unsafe extern "C" fn MTRAN_Set_MP(
    mut job: ::core::ffi::c_int,
    mut anum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut NUM: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
) {
    let mut Anum: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_11782: {
        i = 1 as ::core::ffi::c_int;
        while i <= anum {
            'port_c_scope_11796: {
                if job != 0 {
                    *MP.offset(i as isize) = Anum;
                }
                wanA = *WhatSpecies.offset(i as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                Anum += tnoA;
            }
            i += 1;
        }
    }
    *NUM = Anum - 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn MTRAN_Set_SurfOverlap(
    mut position: *mut ::core::ffi::c_char,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut atomnum_e: *mut ::core::ffi::c_int,
    mut OLP_e: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut H_e: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut SpeciesNum_e: *mut ::core::ffi::c_int,
    mut WhatSpecies_e: *mut *mut ::core::ffi::c_int,
    mut Spe_Total_CNO_e: *mut *mut ::core::ffi::c_int,
    mut FNAN_e: *mut *mut ::core::ffi::c_int,
    mut natn_e: *mut *mut *mut ::core::ffi::c_int,
    mut ncn_e: *mut *mut *mut ::core::ffi::c_int,
    mut atv_ijk_e: *mut *mut *mut ::core::ffi::c_int,
    mut S00_e: *mut *mut dcomplex,
    mut S01_e: *mut *mut dcomplex,
    mut H00_e: *mut *mut *mut dcomplex,
    mut H01_e: *mut *mut *mut dcomplex,
    mut tran_bias_apply: ::core::ffi::c_int,
    mut tran_biasvoltage_e: *mut ::core::ffi::c_double,
) {
    let mut NUM: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut SpinP_switch_e: [::core::ffi::c_int; 2] = [0; 2];
    let mut direction: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut h: [::core::ffi::c_double; 10] = [0.; 10];
    static mut epscutoff: ::core::ffi::c_double = 1.0e-12f64;
    let mut epscutoff2: ::core::ffi::c_double = 0.;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut msg: [::core::ffi::c_char; 100] = [0; 100];
    SpinP_switch_e[0 as ::core::ffi::c_int as usize] = SpinP_switch;
    SpinP_switch_e[1 as ::core::ffi::c_int as usize] = SpinP_switch;
    if strcasecmp(
        position,
        b"left\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_16792: {
            direction = -(1 as ::core::ffi::c_int);
            iside = 0 as ::core::ffi::c_int;
        }
    } else if strcasecmp(
        position,
        b"right\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_16795: {
            direction = 1 as ::core::ffi::c_int;
            iside = 1 as ::core::ffi::c_int;
        }
    }
    MTRAN_Set_MP(
        0 as ::core::ffi::c_int,
        *atomnum_e.offset(iside as isize),
        *WhatSpecies_e.offset(iside as isize),
        *Spe_Total_CNO_e.offset(iside as isize),
        &raw mut NUM,
        &raw mut i,
    );
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((NUM + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    MTRAN_Set_MP(
        1 as ::core::ffi::c_int,
        *atomnum_e.offset(iside as isize),
        *WhatSpecies_e.offset(iside as isize),
        *Spe_Total_CNO_e.offset(iside as isize),
        &raw mut NUM,
        MP,
    );
    n2 = NUM;
    'port_c_scope_14952: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 * n2 {
            'port_c_scope_16657: {
                (*(*S00_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*S00_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
                (*(*S01_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*S01_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_14953: {
        k = 0 as ::core::ffi::c_int;
        while k <= SpinP_switch_e[iside as usize] {
            'port_c_scope_16556: {
                'port_c_scope_16557: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 * n2 {
                        'port_c_scope_16561: {
                            (*(*(*H00_e.offset(iside as isize)).offset(k as isize))
                                .offset(i as isize))
                            .r = 0.0f64;
                            (*(*(*H00_e.offset(iside as isize)).offset(k as isize))
                                .offset(i as isize))
                            .i = 0.0f64;
                            (*(*(*H01_e.offset(iside as isize)).offset(k as isize))
                                .offset(i as isize))
                            .r = 0.0f64;
                            (*(*(*H01_e.offset(iside as isize)).offset(k as isize))
                                .offset(i as isize))
                            .i = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_14954: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= *atomnum_e.offset(iside as isize) {
            'port_c_scope_15373: {
                wanA = *(*WhatSpecies_e.offset(iside as isize)).offset(GA_AN as isize);
                tnoA = *(*Spe_Total_CNO_e.offset(iside as isize)).offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_15377: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *(*FNAN_e.offset(iside as isize)).offset(GA_AN as isize) {
                        'port_c_scope_15381: {
                            GB_AN = *(*(*natn_e.offset(iside as isize)).offset(GA_AN as isize))
                                .offset(LB_AN as isize);
                            Rn = *(*(*ncn_e.offset(iside as isize)).offset(GA_AN as isize))
                                .offset(LB_AN as isize);
                            wanB = *(*WhatSpecies_e.offset(iside as isize)).offset(GB_AN as isize);
                            tnoB = *(*Spe_Total_CNO_e.offset(iside as isize)).offset(wanB as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            l1 = *(*(*atv_ijk_e.offset(iside as isize)).offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*(*atv_ijk_e.offset(iside as isize)).offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*(*atv_ijk_e.offset(iside as isize)).offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn =
                                k2 * l2 as ::core::ffi::c_double + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            if l1 == 0 as ::core::ffi::c_int {
                                'port_c_scope_15874: {
                                    'port_c_scope_15875: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_15879: {
                                                'port_c_scope_15880: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_15884: {
                                                            (*(*S00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .r += co
                                                                * *(*(*(*(*(*OLP_e
                                                                    .offset(iside as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*(*S00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .i += si
                                                                * *(*(*(*(*(*OLP_e
                                                                    .offset(iside as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            'port_c_scope_15887: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k
                                                                    <= SpinP_switch_e
                                                                        [iside as usize]
                                                                {
                                                                    'port_c_scope_16061: {
                                                                        (*(*(*H00_e.offset(iside as isize)).offset(k as isize))
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            += co
                                                                                * *(*(*(*(*(*H_e.offset(iside as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(GA_AN as isize))
                                                                                    .offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                        (*(*(*H00_e.offset(iside as isize)).offset(k as isize))
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            += si
                                                                                * *(*(*(*(*(*H_e.offset(iside as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(GA_AN as isize))
                                                                                    .offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            if tran_bias_apply
                                                                == 1 as ::core::ffi::c_int
                                                                && CGlobals::periodic_flag
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_15890: {
                                                                    'port_c_scope_15891: {
                                                                        k = 0 as ::core::ffi::c_int;
                                                                        while k
                                                                            <= SpinP_switch_e
                                                                                [iside as usize]
                                                                        {
                                                                            'port_c_scope_15895: {
                                                                                (*(*(*H00_e.offset(iside as isize)).offset(k as isize))
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .r
                                                                                    += co
                                                                                        * *(*(*(*(*(*OLP_e.offset(iside as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(GA_AN as isize))
                                                                                            .offset(LB_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize)
                                                                                        * *tran_biasvoltage_e.offset(iside as isize);
                                                                                (*(*(*H00_e.offset(iside as isize)).offset(k as isize))
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .i
                                                                                    += si
                                                                                        * *(*(*(*(*(*OLP_e.offset(iside as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(GA_AN as isize))
                                                                                            .offset(LB_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize)
                                                                                        * *tran_biasvoltage_e.offset(iside as isize);
                                                                            }
                                                                            k += 1;
                                                                        }
                                                                    }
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
                            }
                            if l1 == direction {
                                'port_c_scope_15396: {
                                    'port_c_scope_15397: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_15401: {
                                                'port_c_scope_15402: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_15406: {
                                                            (*(*S01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .r += co
                                                                * *(*(*(*(*(*OLP_e
                                                                    .offset(iside as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*(*S01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .i += si
                                                                * *(*(*(*(*(*OLP_e
                                                                    .offset(iside as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            'port_c_scope_15409: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k
                                                                    <= SpinP_switch_e
                                                                        [iside as usize]
                                                                {
                                                                    'port_c_scope_15589: {
                                                                        (*(*(*H01_e.offset(iside as isize)).offset(k as isize))
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            += co
                                                                                * *(*(*(*(*(*H_e.offset(iside as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(GA_AN as isize))
                                                                                    .offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                        (*(*(*H01_e.offset(iside as isize)).offset(k as isize))
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            += si
                                                                                * *(*(*(*(*(*H_e.offset(iside as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(GA_AN as isize))
                                                                                    .offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            if tran_bias_apply
                                                                == 1 as ::core::ffi::c_int
                                                                && CGlobals::periodic_flag
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_15412: {
                                                                    'port_c_scope_15413: {
                                                                        k = 0 as ::core::ffi::c_int;
                                                                        while k
                                                                            <= SpinP_switch_e
                                                                                [iside as usize]
                                                                        {
                                                                            'port_c_scope_15417: {
                                                                                (*(*(*H01_e.offset(iside as isize)).offset(k as isize))
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .r
                                                                                    += co
                                                                                        * *(*(*(*(*(*OLP_e.offset(iside as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(GA_AN as isize))
                                                                                            .offset(LB_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize)
                                                                                        * *tran_biasvoltage_e.offset(iside as isize);
                                                                                (*(*(*H01_e.offset(iside as isize)).offset(k as isize))
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .i
                                                                                    += si
                                                                                        * *(*(*(*(*(*OLP_e.offset(iside as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(GA_AN as isize))
                                                                                            .offset(LB_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize)
                                                                                        * *tran_biasvoltage_e.offset(iside as isize);
                                                                            }
                                                                            k += 1;
                                                                        }
                                                                    }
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
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    'port_c_scope_14955: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= *atomnum_e.offset(iside as isize) {
            'port_c_scope_14967: {
                wanA = *(*WhatSpecies_e.offset(iside as isize)).offset(GA_AN as isize);
                tnoA = *(*Spe_Total_CNO_e.offset(iside as isize)).offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_14971: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_14975: {
                            'port_c_scope_14976: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= NUM {
                                    'port_c_scope_14980: {
                                        MN = (j - 1 as ::core::ffi::c_int) * NUM + (Anum + i)
                                            - 1 as ::core::ffi::c_int;
                                        if fabs(
                                            (*(*S00_e.offset(iside as isize)).offset(MN as isize))
                                                .r,
                                        ) + fabs(
                                            (*(*S00_e.offset(iside as isize)).offset(MN as isize))
                                                .i,
                                        ) < epscutoff
                                        {
                                            'port_c_scope_15222: {
                                                (*(*S00_e.offset(iside as isize))
                                                    .offset(MN as isize))
                                                .r = 0.0f64;
                                                (*(*S00_e.offset(iside as isize))
                                                    .offset(MN as isize))
                                                .i = 0.0f64;
                                            }
                                        }
                                        if fabs(
                                            (*(*S01_e.offset(iside as isize)).offset(MN as isize))
                                                .r,
                                        ) + fabs(
                                            (*(*S01_e.offset(iside as isize)).offset(MN as isize))
                                                .i,
                                        ) < epscutoff
                                        {
                                            'port_c_scope_15162: {
                                                (*(*S01_e.offset(iside as isize))
                                                    .offset(MN as isize))
                                                .r = 0.0f64;
                                                (*(*S01_e.offset(iside as isize))
                                                    .offset(MN as isize))
                                                .i = 0.0f64;
                                            }
                                        }
                                        'port_c_scope_14984: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= SpinP_switch_e[iside as usize] {
                                                'port_c_scope_14988: {
                                                    if fabs(
                                                        (*(*(*H00_e.offset(iside as isize))
                                                            .offset(spin as isize))
                                                        .offset(MN as isize))
                                                        .r,
                                                    ) + fabs(
                                                        (*(*(*H00_e.offset(iside as isize))
                                                            .offset(spin as isize))
                                                        .offset(MN as isize))
                                                        .i,
                                                    ) < epscutoff
                                                    {
                                                        'port_c_scope_15073: {
                                                            (*(*(*H00_e.offset(iside as isize))
                                                                .offset(spin as isize))
                                                            .offset(MN as isize))
                                                            .r = 0.0f64;
                                                            (*(*(*H00_e.offset(iside as isize))
                                                                .offset(spin as isize))
                                                            .offset(MN as isize))
                                                            .i = 0.0f64;
                                                        }
                                                    }
                                                    if fabs(
                                                        (*(*(*H01_e.offset(iside as isize))
                                                            .offset(spin as isize))
                                                        .offset(MN as isize))
                                                        .r,
                                                    ) + fabs(
                                                        (*(*(*H01_e.offset(iside as isize))
                                                            .offset(spin as isize))
                                                        .offset(MN as isize))
                                                        .i,
                                                    ) < epscutoff
                                                    {
                                                        'port_c_scope_14992: {
                                                            (*(*(*H01_e.offset(iside as isize))
                                                                .offset(spin as isize))
                                                            .offset(MN as isize))
                                                            .r = 0.0f64;
                                                            (*(*(*H01_e.offset(iside as isize))
                                                                .offset(spin as isize))
                                                            .offset(MN as isize))
                                                            .i = 0.0f64;
                                                        }
                                                    }
                                                }
                                                spin += 1;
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
            GA_AN += 1;
        }
    }
    free(MP as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn MTRAN_Set_CentOverlap(
    mut job: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut NUM_c: ::core::ffi::c_int,
    mut NUM_e: *mut ::core::ffi::c_int,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut atomnum_e: *mut ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut WhatSpecies_e: *mut *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO_e: *mut *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut TRAN_region: *mut ::core::ffi::c_int,
    mut TRAN_Original_Id: *mut ::core::ffi::c_int,
) {
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP_e: [*mut ::core::ffi::c_int; 2] = [::core::ptr::null_mut::<::core::ffi::c_int>(); 2];
    let mut i: ::core::ffi::c_int = 0;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    MTRAN_Set_MP(
        1 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut NUM_c,
        MP,
    );
    MP_e[0 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (*atomnum_e.offset(0 as ::core::ffi::c_int as isize) + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    MTRAN_Set_MP(
        1 as ::core::ffi::c_int,
        *atomnum_e.offset(0 as ::core::ffi::c_int as isize),
        *WhatSpecies_e.offset(0 as ::core::ffi::c_int as isize),
        *Spe_Total_CNO_e.offset(0 as ::core::ffi::c_int as isize),
        &raw mut i,
        MP_e[0 as ::core::ffi::c_int as usize],
    );
    MP_e[1 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (*atomnum_e.offset(1 as ::core::ffi::c_int as isize) + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    MTRAN_Set_MP(
        1 as ::core::ffi::c_int,
        *atomnum_e.offset(1 as ::core::ffi::c_int as isize),
        *WhatSpecies_e.offset(1 as ::core::ffi::c_int as isize),
        *Spe_Total_CNO_e.offset(1 as ::core::ffi::c_int as isize),
        &raw mut i,
        MP_e[1 as ::core::ffi::c_int as usize],
    );
    if job & 1 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        'port_c_scope_13993: {
            let mut GA_AN: ::core::ffi::c_int = 0;
            let mut wanA: ::core::ffi::c_int = 0;
            let mut tnoA: ::core::ffi::c_int = 0;
            let mut Anum: ::core::ffi::c_int = 0;
            let mut LB_AN: ::core::ffi::c_int = 0;
            let mut GB_AN: ::core::ffi::c_int = 0;
            let mut wanB: ::core::ffi::c_int = 0;
            let mut tnoB: ::core::ffi::c_int = 0;
            let mut l1: ::core::ffi::c_int = 0;
            let mut l2: ::core::ffi::c_int = 0;
            let mut l3: ::core::ffi::c_int = 0;
            let mut Bnum: ::core::ffi::c_int = 0;
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut k: ::core::ffi::c_int = 0;
            let mut Rn: ::core::ffi::c_int = 0;
            let mut kRn: ::core::ffi::c_double = 0.;
            let mut si: ::core::ffi::c_double = 0.;
            let mut co: ::core::ffi::c_double = 0.;
            'port_c_scope_13999: {
                i = 0 as ::core::ffi::c_int;
                while i < NUM_c * NUM_c {
                    'port_c_scope_14633: {
                        (*CGlobals::SCC.offset(i as isize)).r = 0.0f64;
                        (*CGlobals::SCC.offset(i as isize)).i = 0.0f64;
                        'port_c_scope_14636: {
                            k = 0 as ::core::ffi::c_int;
                            while k <= SpinP_switch {
                                'port_c_scope_14640: {
                                    (*(*CGlobals::HCC.offset(k as isize)).offset(i as isize)).r =
                                        0.0f64;
                                    (*(*CGlobals::HCC.offset(k as isize)).offset(i as isize)).i =
                                        0.0f64;
                                    (*(*CGlobals::VCC.offset(k as isize)).offset(i as isize)).r =
                                        0.0f64;
                                    (*(*CGlobals::VCC.offset(k as isize)).offset(i as isize)).i =
                                        0.0f64;
                                }
                                k += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_14000: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= atomnum {
                    'port_c_scope_14004: {
                        wanA = *WhatSpecies.offset(GA_AN as isize);
                        tnoA = *Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_14008: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *FNAN.offset(GA_AN as isize) {
                                GB_AN = *(*natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                                Rn = *(*ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                                wanB = *WhatSpecies.offset(GB_AN as isize);
                                tnoB = *Spe_Total_CNO.offset(wanB as isize);
                                Bnum = *MP.offset(GB_AN as isize);
                                l1 = *(*atv_ijk.offset(Rn as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                l2 = *(*atv_ijk.offset(Rn as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                                l3 = *(*atv_ijk.offset(Rn as isize))
                                    .offset(3 as ::core::ffi::c_int as isize);
                                if !(l1 != 0 as ::core::ffi::c_int) {
                                    kRn = k2 * l2 as ::core::ffi::c_double
                                        + k3 * l3 as ::core::ffi::c_double;
                                    si = sin(2.0f64 * PI * kRn);
                                    co = cos(2.0f64 * PI * kRn);
                                    'port_c_scope_14025: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_14029: {
                                                'port_c_scope_14030: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_14034: {
                                                            (*CGlobals::SCC.offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM_c
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co
                                                                * *(*(*(*(*OLP.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*CGlobals::SCC.offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM_c
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += si
                                                                * *(*(*(*(*OLP.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            'port_c_scope_14037: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k <= SpinP_switch {
                                                                    'port_c_scope_14041: {
                                                                        (*(*CGlobals::HCC.offset(k as isize))
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            += co
                                                                                * *(*(*(*(*H.offset(k as isize)).offset(GA_AN as isize))
                                                                                    .offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                        (*(*CGlobals::HCC.offset(k as isize))
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            += si
                                                                                * *(*(*(*(*H.offset(k as isize)).offset(GA_AN as isize))
                                                                                    .offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                        (*(*CGlobals::VCC.offset(k as isize))
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            += co
                                                                                * (*(*(*(*(*H.offset(k as isize)).offset(GA_AN as isize))
                                                                                    .offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    - *(*(*(*(*CGlobals::H0.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(GA_AN as isize))
                                                                                        .offset(LB_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize));
                                                                        (*(*CGlobals::VCC.offset(k as isize))
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            += si
                                                                                * (*(*(*(*(*H.offset(k as isize)).offset(GA_AN as isize))
                                                                                    .offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    - *(*(*(*(*CGlobals::H0.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(GA_AN as isize))
                                                                                        .offset(LB_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize));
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
                                }
                                LB_AN += 1;
                            }
                        }
                    }
                    GA_AN += 1;
                }
            }
        }
    }
    if job & 2 as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
        'port_c_scope_12112: {
            'port_c_scope_12113: {
                let mut GA_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tnoA: ::core::ffi::c_int = 0;
                let mut Anum: ::core::ffi::c_int = 0;
                let mut GA_AN_e: ::core::ffi::c_int = 0;
                let mut Anum_e: ::core::ffi::c_int = 0;
                let mut GB_AN: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tnoB: ::core::ffi::c_int = 0;
                let mut Bnum: ::core::ffi::c_int = 0;
                let mut GB_AN_e: ::core::ffi::c_int = 0;
                let mut Bnum_e: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut k: ::core::ffi::c_int = 0;
                let mut iside: ::core::ffi::c_int = 0;
                iside = 0 as ::core::ffi::c_int;
                'port_c_scope_13389: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= atomnum {
                        'port_c_scope_13393: {
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_13397: {
                                GB_AN = 1 as ::core::ffi::c_int;
                                while GB_AN <= atomnum {
                                    'port_c_scope_13401: {
                                        if *TRAN_region.offset(GA_AN as isize)
                                            == 12 as ::core::ffi::c_int
                                            && *TRAN_region.offset(GB_AN as isize)
                                                == 12 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_13404: {
                                                GA_AN_e = *TRAN_Original_Id.offset(GA_AN as isize);
                                                Anum_e =
                                                    *MP_e[iside as usize].offset(GA_AN_e as isize);
                                                wanB = *WhatSpecies.offset(GB_AN as isize);
                                                tnoB = *Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                GB_AN_e = *TRAN_Original_Id.offset(GB_AN as isize);
                                                Bnum_e =
                                                    *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                'port_c_scope_13412: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_13416: {
                                                            'port_c_scope_13417: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_13421: {
                                                                        *CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ) = *CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                    * *NUM_e.offset(0 as ::core::ffi::c_int as isize)
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            );
                                                                        'port_c_scope_13423: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k <= SpinP_switch
                                                                            {
                                                                                'port_c_scope_13427: {
                                                                                    (*(*CGlobals::VCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ))
                                                                                        .r = (*(*CGlobals::VCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ))
                                                                                        .r
                                                                                        + (*(*CGlobals::H00_e[iside as usize].offset(k as isize))
                                                                                            .offset(
                                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                                    * *NUM_e.offset(0 as ::core::ffi::c_int as isize)
                                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .r
                                                                                        - (*(*CGlobals::HCC.offset(k as isize))
                                                                                            .offset(
                                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .r;
                                                                                    (*(*CGlobals::VCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ))
                                                                                        .i = (*(*CGlobals::VCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ))
                                                                                        .i
                                                                                        + (*(*CGlobals::H00_e[iside as usize].offset(k as isize))
                                                                                            .offset(
                                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                                    * *NUM_e.offset(0 as ::core::ffi::c_int as isize)
                                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .i
                                                                                        - (*(*CGlobals::HCC.offset(k as isize))
                                                                                            .offset(
                                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .i;
                                                                                    *(*CGlobals::HCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ) = *(*CGlobals::H00_e[iside as usize].offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                                * *NUM_e.offset(0 as ::core::ffi::c_int as isize)
                                                                                                + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        );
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
                                            }
                                        }
                                    }
                                    GB_AN += 1;
                                }
                            }
                        }
                        GA_AN += 1;
                    }
                }
            }
            'port_c_scope_12114: {
                let mut GA_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tnoA: ::core::ffi::c_int = 0;
                let mut Anum: ::core::ffi::c_int = 0;
                let mut GA_AN_e: ::core::ffi::c_int = 0;
                let mut Anum_e: ::core::ffi::c_int = 0;
                let mut GB_AN: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tnoB: ::core::ffi::c_int = 0;
                let mut Bnum: ::core::ffi::c_int = 0;
                let mut GB_AN_e: ::core::ffi::c_int = 0;
                let mut Bnum_e: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut k: ::core::ffi::c_int = 0;
                let mut iside: ::core::ffi::c_int = 0;
                iside = 1 as ::core::ffi::c_int;
                'port_c_scope_12784: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= atomnum {
                        'port_c_scope_12788: {
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_12792: {
                                GB_AN = 1 as ::core::ffi::c_int;
                                while GB_AN <= atomnum {
                                    'port_c_scope_12796: {
                                        if *TRAN_region.offset(GA_AN as isize)
                                            == 13 as ::core::ffi::c_int
                                            && *TRAN_region.offset(GB_AN as isize)
                                                == 13 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12799: {
                                                GA_AN_e = *TRAN_Original_Id.offset(GA_AN as isize);
                                                Anum_e =
                                                    *MP_e[iside as usize].offset(GA_AN_e as isize);
                                                wanB = *WhatSpecies.offset(GB_AN as isize);
                                                tnoB = *Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                GB_AN_e = *TRAN_Original_Id.offset(GB_AN as isize);
                                                Bnum_e =
                                                    *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                'port_c_scope_12807: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_12811: {
                                                            'port_c_scope_12812: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_12816: {
                                                                        *CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ) = *CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                    * *NUM_e.offset(1 as ::core::ffi::c_int as isize)
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            );
                                                                        'port_c_scope_12818: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k <= SpinP_switch
                                                                            {
                                                                                'port_c_scope_12822: {
                                                                                    (*(*CGlobals::VCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ))
                                                                                        .r = (*(*CGlobals::VCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ))
                                                                                        .r
                                                                                        + (*(*CGlobals::H00_e[iside as usize].offset(k as isize))
                                                                                            .offset(
                                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                                    * *NUM_e.offset(1 as ::core::ffi::c_int as isize)
                                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .r
                                                                                        - (*(*CGlobals::HCC.offset(k as isize))
                                                                                            .offset(
                                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .r;
                                                                                    (*(*CGlobals::VCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ))
                                                                                        .i = (*(*CGlobals::VCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ))
                                                                                        .i
                                                                                        + (*(*CGlobals::H00_e[iside as usize].offset(k as isize))
                                                                                            .offset(
                                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                                    * *NUM_e.offset(1 as ::core::ffi::c_int as isize)
                                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .i
                                                                                        - (*(*CGlobals::HCC.offset(k as isize))
                                                                                            .offset(
                                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .i;
                                                                                    *(*CGlobals::HCC.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ) = *(*CGlobals::H00_e[iside as usize].offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                                * *NUM_e.offset(1 as ::core::ffi::c_int as isize)
                                                                                                + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        );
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
                                            }
                                        }
                                    }
                                    GB_AN += 1;
                                }
                            }
                        }
                        GA_AN += 1;
                    }
                }
            }
            'port_c_scope_12115: {
                let mut iside: ::core::ffi::c_int = 0;
                let mut GA_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tnoA: ::core::ffi::c_int = 0;
                let mut Anum: ::core::ffi::c_int = 0;
                let mut GA_AN_e: ::core::ffi::c_int = 0;
                let mut Anum_e: ::core::ffi::c_int = 0;
                let mut GB_AN_e: ::core::ffi::c_int = 0;
                let mut wanB_e: ::core::ffi::c_int = 0;
                let mut tnoB_e: ::core::ffi::c_int = 0;
                let mut Bnum_e: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut k: ::core::ffi::c_int = 0;
                iside = 0 as ::core::ffi::c_int;
                'port_c_scope_12452: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= atomnum {
                        'port_c_scope_12456: {
                            if *TRAN_region.offset(GA_AN as isize) % 10 as ::core::ffi::c_int
                                == 2 as ::core::ffi::c_int
                                || *TRAN_region.offset(GA_AN as isize) == 6 as ::core::ffi::c_int
                            {
                                'port_c_scope_12459: {
                                    wanA = *WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    GA_AN_e = *TRAN_Original_Id.offset(GA_AN as isize);
                                    Anum_e = *MP_e[iside as usize].offset(GA_AN_e as isize);
                                    'port_c_scope_12465: {
                                        GB_AN_e = 1 as ::core::ffi::c_int;
                                        while GB_AN_e <= *atomnum_e.offset(iside as isize) {
                                            'port_c_scope_12469: {
                                                wanB_e = *(*WhatSpecies_e.offset(iside as isize))
                                                    .offset(GB_AN_e as isize);
                                                tnoB_e = *(*Spe_Total_CNO_e.offset(iside as isize))
                                                    .offset(wanB_e as isize);
                                                Bnum_e =
                                                    *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                'port_c_scope_12473: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_12477: {
                                                            'port_c_scope_12478: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB_e {
                                                                    'port_c_scope_12482: {
                                                                        *CGlobals::SCL
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ) = *CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                    * *NUM_e.offset(0 as ::core::ffi::c_int as isize)
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            );
                                                                        'port_c_scope_12484: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k <= SpinP_switch
                                                                            {
                                                                                'port_c_scope_12488: {
                                                                                    *(*CGlobals::HCL.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum_e + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ) = *(*CGlobals::H01_e[iside as usize].offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                                * *NUM_e.offset(0 as ::core::ffi::c_int as isize)
                                                                                                + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        );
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
                                            }
                                            GB_AN_e += 1;
                                        }
                                    }
                                }
                            }
                        }
                        GA_AN += 1;
                    }
                }
            }
            'port_c_scope_12116: {
                let mut iside: ::core::ffi::c_int = 0;
                let mut GA_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tnoA: ::core::ffi::c_int = 0;
                let mut Anum: ::core::ffi::c_int = 0;
                let mut GA_AN_e: ::core::ffi::c_int = 0;
                let mut Anum_e: ::core::ffi::c_int = 0;
                let mut GB_AN_e: ::core::ffi::c_int = 0;
                let mut wanB_e: ::core::ffi::c_int = 0;
                let mut tnoB_e: ::core::ffi::c_int = 0;
                let mut Bnum_e: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut k: ::core::ffi::c_int = 0;
                iside = 1 as ::core::ffi::c_int;
                'port_c_scope_12122: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= atomnum {
                        'port_c_scope_12126: {
                            if *TRAN_region.offset(GA_AN as isize) % 10 as ::core::ffi::c_int
                                == 3 as ::core::ffi::c_int
                                || *TRAN_region.offset(GA_AN as isize) == 6 as ::core::ffi::c_int
                            {
                                'port_c_scope_12129: {
                                    wanA = *WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    GA_AN_e = *TRAN_Original_Id.offset(GA_AN as isize);
                                    Anum_e = *MP_e[iside as usize].offset(GA_AN_e as isize);
                                    'port_c_scope_12135: {
                                        GB_AN_e = 1 as ::core::ffi::c_int;
                                        while GB_AN_e <= *atomnum_e.offset(iside as isize) {
                                            'port_c_scope_12139: {
                                                wanB_e = *(*WhatSpecies_e.offset(iside as isize))
                                                    .offset(GB_AN_e as isize);
                                                tnoB_e = *(*Spe_Total_CNO_e.offset(iside as isize))
                                                    .offset(wanB_e as isize);
                                                Bnum_e =
                                                    *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                'port_c_scope_12143: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_12147: {
                                                            'port_c_scope_12148: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB_e {
                                                                    'port_c_scope_12152: {
                                                                        *CGlobals::SCR
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ) = *CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                    * *NUM_e.offset(1 as ::core::ffi::c_int as isize)
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            );
                                                                        'port_c_scope_12154: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k <= SpinP_switch
                                                                            {
                                                                                'port_c_scope_12158: {
                                                                                    *(*CGlobals::HCR.offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum_e + j - 1 as ::core::ffi::c_int) * NUM_c
                                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        ) = *(*CGlobals::H01_e[iside as usize].offset(k as isize))
                                                                                        .offset(
                                                                                            ((Bnum_e + j - 1 as ::core::ffi::c_int)
                                                                                                * *NUM_e.offset(1 as ::core::ffi::c_int as isize)
                                                                                                + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                        );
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
                                            }
                                            GB_AN_e += 1;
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
    free(MP as *mut ::core::ffi::c_void);
    free(MP_e[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(MP_e[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn MTRAN_Allocate_HS(
    mut NUM_c: ::core::ffi::c_int,
    mut NUM_e: *mut ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    'port_c_scope_26178: {
        side = 0 as ::core::ffi::c_int;
        while side <= 1 as ::core::ffi::c_int {
            'port_c_scope_26689: {
                CGlobals::S00_e[side as usize] = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(*NUM_e.offset(side as isize) as size_t)
                        .wrapping_mul(*NUM_e.offset(side as isize) as size_t),
                ) as *mut dcomplex;
                CGlobals::S01_e[side as usize] = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(*NUM_e.offset(side as isize) as size_t)
                        .wrapping_mul(*NUM_e.offset(side as isize) as size_t),
                ) as *mut dcomplex;
                'port_c_scope_26692: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *NUM_e.offset(side as isize) * *NUM_e.offset(side as isize) {
                        'port_c_scope_26905: {
                            (*CGlobals::S00_e[side as usize].offset(i as isize)).r = 0.0f64;
                            (*CGlobals::S00_e[side as usize].offset(i as isize)).i = 0.0f64;
                            (*CGlobals::S01_e[side as usize].offset(i as isize)).r = 0.0f64;
                            (*CGlobals::S01_e[side as usize].offset(i as isize)).i = 0.0f64;
                        }
                        i += 1;
                    }
                }
                CGlobals::H00_e[side as usize] = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                CGlobals::H01_e[side as usize] = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_26695: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_26699: {
                            let fresh26 =
                                &raw mut *CGlobals::H00_e[side as usize].offset(spin as isize);
                            *fresh26 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(*NUM_e.offset(side as isize) as size_t)
                                    .wrapping_mul(*NUM_e.offset(side as isize) as size_t),
                            ) as *mut dcomplex;
                            let fresh27 =
                                &raw mut *CGlobals::H01_e[side as usize].offset(spin as isize);
                            *fresh27 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(*NUM_e.offset(side as isize) as size_t)
                                    .wrapping_mul(*NUM_e.offset(side as isize) as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_26702: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *NUM_e.offset(side as isize)
                                    * *NUM_e.offset(side as isize)
                                {
                                    'port_c_scope_26706: {
                                        (*(*CGlobals::H00_e[side as usize]
                                            .offset(spin as isize))
                                        .offset(i as isize))
                                        .r = 0.0f64;
                                        (*(*CGlobals::H00_e[side as usize]
                                            .offset(spin as isize))
                                        .offset(i as isize))
                                        .i = 0.0f64;
                                        (*(*CGlobals::H01_e[side as usize]
                                            .offset(spin as isize))
                                        .offset(i as isize))
                                        .r = 0.0f64;
                                        (*(*CGlobals::H01_e[side as usize]
                                            .offset(spin as isize))
                                        .offset(i as isize))
                                        .i = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            side += 1;
        }
    }
    CGlobals::SCC = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    CGlobals::SCL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    CGlobals::SCR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    'port_c_scope_26182: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_26605: {
                (*CGlobals::SCC.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCC.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_26183: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(0 as ::core::ffi::c_int as isize) {
            'port_c_scope_26569: {
                (*CGlobals::SCL.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCL.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_26184: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(1 as ::core::ffi::c_int as isize) {
            'port_c_scope_26533: {
                (*CGlobals::SCR.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCR.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    CGlobals::HCC = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    CGlobals::VCC = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_26187: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_26385: {
                let fresh28 = &raw mut *CGlobals::HCC.offset(spin as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(NUM_c as size_t)
                        .wrapping_mul(NUM_c as size_t),
                ) as *mut dcomplex;
                let fresh29 = &raw mut *CGlobals::VCC.offset(spin as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(NUM_c as size_t)
                        .wrapping_mul(NUM_c as size_t),
                ) as *mut dcomplex;
                'port_c_scope_26388: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c * NUM_c {
                        'port_c_scope_26392: {
                            (*(*CGlobals::HCC.offset(spin as isize)).offset(i as isize)).r = 0.0f64;
                            (*(*CGlobals::HCC.offset(spin as isize)).offset(i as isize)).i = 0.0f64;
                            (*(*CGlobals::VCC.offset(spin as isize)).offset(i as isize)).r = 0.0f64;
                            (*(*CGlobals::VCC.offset(spin as isize)).offset(i as isize)).i = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    CGlobals::HCL = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_26189: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_26291: {
                let fresh30 = &raw mut *CGlobals::HCL.offset(spin as isize);
                *fresh30 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(NUM_c as size_t)
                        .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t),
                ) as *mut dcomplex;
                'port_c_scope_26293: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c * *NUM_e.offset(0 as ::core::ffi::c_int as isize) {
                        'port_c_scope_26297: {
                            (*(*CGlobals::HCL.offset(spin as isize)).offset(i as isize)).r = 0.0f64;
                            (*(*CGlobals::HCL.offset(spin as isize)).offset(i as isize)).i = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    CGlobals::HCR = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_26191: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_26195: {
                let fresh31 = &raw mut *CGlobals::HCR.offset(spin as isize);
                *fresh31 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(NUM_c as size_t)
                        .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t),
                ) as *mut dcomplex;
                'port_c_scope_26197: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c * *NUM_e.offset(1 as ::core::ffi::c_int as isize) {
                        'port_c_scope_26201: {
                            (*(*CGlobals::HCR.offset(spin as isize)).offset(i as isize)).r = 0.0f64;
                            (*(*CGlobals::HCR.offset(spin as isize)).offset(i as isize)).i = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    };
}
unsafe extern "C" fn MTRAN_Free_All() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    'port_c_scope_9460: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_10746: {
                'port_c_scope_10747: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_10801: {
                            free(*CGlobals::H00_e[iside as usize].offset(spin as isize)
                                as *mut ::core::ffi::c_void);
                            free(*CGlobals::H01_e[iside as usize].offset(spin as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(CGlobals::S00_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::S01_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::H00_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::H01_e[iside as usize] as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    'port_c_scope_9461: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10689: {
                free(*CGlobals::HCC.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::VCC.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::HCL.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::HCR.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CGlobals::SCC as *mut ::core::ffi::c_void);
    free(CGlobals::SCL as *mut ::core::ffi::c_void);
    free(CGlobals::SCR as *mut ::core::ffi::c_void);
    free(CGlobals::HCC as *mut ::core::ffi::c_void);
    free(CGlobals::VCC as *mut ::core::ffi::c_void);
    free(CGlobals::HCL as *mut ::core::ffi::c_void);
    free(CGlobals::HCR as *mut ::core::ffi::c_void);
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_10538: {
            'port_c_scope_10539: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_10552: {
                        'port_c_scope_10553: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_10569: {
                                    'port_c_scope_10570: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 3 as ::core::ffi::c_int {
                                            'port_c_scope_10590: {
                                                free(
                                                    *(*(*CGlobals::tran_transmission
                                                        .offset(i2 as isize))
                                                    .offset(i3 as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::tran_transmission.offset(i2 as isize))
                                            .offset(i3 as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i3 += 1;
                            }
                        }
                        free(*CGlobals::tran_transmission.offset(i2 as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i2 += 1;
                }
            }
            free(CGlobals::tran_transmission as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::TRAN_Channel == 1 as ::core::ffi::c_int {
        'port_c_scope_10491: {
            'port_c_scope_10492: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_10512: {
                        free(*CGlobals::TRAN_Channel_kpoint.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::TRAN_Channel_kpoint as *mut ::core::ffi::c_void);
            free(CGlobals::TRAN_Channel_energy as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_9471: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_10174: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_10176: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_10219: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_10441: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_10442: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_10221: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_10276: {
                                        'port_c_scope_10277: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_10344: {
                                                    free(
                                                        *(*(*(*CGlobals::OLP.offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    if k <= CGlobals::SpinP_switch {
                                                        free(
                                                            *(*(*(*CGlobals::H.offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    free(
                                                        *(*(*(*CGlobals::H0.offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::OLP.offset(k as isize))
                                                .offset(Gc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        if k <= CGlobals::SpinP_switch {
                                            free(
                                                *(*(*CGlobals::H.offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                .offset(h_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        free(
                                            *(*(*CGlobals::H0.offset(k as isize))
                                                .offset(Gc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*CGlobals::OLP.offset(k as isize)).offset(Gc_AN as isize)
                                as *mut ::core::ffi::c_void);
                            if k <= CGlobals::SpinP_switch {
                                free(*(*CGlobals::H.offset(k as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            free(*(*CGlobals::H0.offset(k as isize)).offset(Gc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::OLP.offset(k as isize) as *mut ::core::ffi::c_void);
                if k <= CGlobals::SpinP_switch {
                    free(*CGlobals::H.offset(k as isize) as *mut ::core::ffi::c_void);
                }
                free(*CGlobals::H0.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::OLP as *mut ::core::ffi::c_void);
    free(CGlobals::H as *mut ::core::ffi::c_void);
    free(CGlobals::H0 as *mut ::core::ffi::c_void);
    'port_c_scope_9475: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_10117: {
                free(*CGlobals::natn.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::ncn.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::natn as *mut ::core::ffi::c_void);
    free(CGlobals::ncn as *mut ::core::ffi::c_void);
    'port_c_scope_9478: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
            'port_c_scope_10076: {
                free(*CGlobals::atv_ijk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::atv_ijk as *mut ::core::ffi::c_void);
    free(CGlobals::TRAN_region as *mut ::core::ffi::c_void);
    free(CGlobals::TRAN_Original_Id as *mut ::core::ffi::c_void);
    free(CGlobals::WhatSpecies as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Total_CNO as *mut ::core::ffi::c_void);
    free(CGlobals::FNAN as *mut ::core::ffi::c_void);
    'port_c_scope_9485: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_9675: {
                'port_c_scope_9676: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 4 as ::core::ffi::c_int {
                        'port_c_scope_9706: {
                            *CGlobals::FNAN_e[iside as usize]
                                .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                            'port_c_scope_9708: {
                                Gc_AN = 0 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                    'port_c_scope_9750: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_9946: {
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_9947: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                            }
                                        }
                                        'port_c_scope_9752: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN
                                                <= *CGlobals::FNAN_e[iside as usize]
                                                    .offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_9801: {
                                                    'port_c_scope_9802: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_9859: {
                                                                free(
                                                                    *(*(*(*CGlobals::OLP_e
                                                                        [iside as usize]
                                                                        .offset(k as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                                if k <= CGlobals::SpinP_switch {
                                                                    free(
                                                                        *(*(*(*CGlobals::H_e[iside as usize].offset(k as isize))
                                                                            .offset(Gc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*CGlobals::OLP_e[iside as usize]
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    if k <= CGlobals::SpinP_switch {
                                                        free(
                                                            *(*(*CGlobals::H_e[iside as usize]
                                                                .offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        free(
                                            *(*CGlobals::OLP_e[iside as usize].offset(k as isize))
                                                .offset(Gc_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        if k <= CGlobals::SpinP_switch {
                                            free(
                                                *(*CGlobals::H_e[iside as usize].offset(k as isize))
                                                    .offset(Gc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            free(*CGlobals::OLP_e[iside as usize].offset(k as isize)
                                as *mut ::core::ffi::c_void);
                            if k <= CGlobals::SpinP_switch {
                                free(*CGlobals::H_e[iside as usize].offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                        }
                        k += 1;
                    }
                }
                free(CGlobals::OLP_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::H_e[iside as usize] as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    'port_c_scope_9486: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_9555: {
                'port_c_scope_9556: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_9621: {
                            free(*CGlobals::natn_e[iside as usize].offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*CGlobals::ncn_e[iside as usize].offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(CGlobals::natn_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::ncn_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::WhatSpecies_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::Spe_Total_CNO_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::FNAN_e[iside as usize] as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    'port_c_scope_9487: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_9491: {
                'port_c_scope_9492: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int {
                        'port_c_scope_9512: {
                            free(*CGlobals::atv_ijk_e[iside as usize].offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(CGlobals::atv_ijk_e[iside as usize] as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    };
}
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
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_dblprec: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_dblcplex: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_skip: ::core::ffi::c_int;
    }
    pub(super) static mut SpinP_switch2: ::core::ffi::c_int = 0;
    pub(super) static mut SpinP_switch: ::core::ffi::c_int = 0;
    pub(super) static mut NUM_e: [::core::ffi::c_int; 2] = [0; 2];
    pub(super) static mut NUM_c: ::core::ffi::c_int = 0;
    pub(super) static mut E_Temp: ::core::ffi::c_double = 0.;
    pub(super) static mut periodic_flag: ::core::ffi::c_int = 0;
    pub(super) static mut ChemP: ::core::ffi::c_double = 0.;
    pub(super) static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut atomnum: ::core::ffi::c_int = 0;
    pub(super) static mut SpeciesNum: ::core::ffi::c_int = 0;
    pub(super) static mut WhatSpecies: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut Spe_Total_CNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut FNAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut natn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut ncn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut Max_FSNAN: ::core::ffi::c_int = 0;
    pub(super) static mut ScaleSize: ::core::ffi::c_double = 0.;
    pub(super) static mut TCpyCell: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_region: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut TRAN_Original_Id: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut ChemP_e: [::core::ffi::c_double; 2] = [0.; 2];
    pub(super) static mut OLP_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2] =
        [::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    pub(super) static mut H_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2] =
        [::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    pub(super) static mut atomnum_e: [::core::ffi::c_int; 2] = [0; 2];
    pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2] = [0; 2];
    pub(super) static mut WhatSpecies_e: [*mut ::core::ffi::c_int; 2] =
        [::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int; 2];
    pub(super) static mut Spe_Total_CNO_e: [*mut ::core::ffi::c_int; 2] =
        [::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int; 2];
    pub(super) static mut FNAN_e: [*mut ::core::ffi::c_int; 2] =
        [::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int; 2];
    pub(super) static mut natn_e: [*mut *mut ::core::ffi::c_int; 2] =
        [::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int; 2];
    pub(super) static mut ncn_e: [*mut *mut ::core::ffi::c_int; 2] =
        [::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int; 2];
    pub(super) static mut atv_ijk_e: [*mut *mut ::core::ffi::c_int; 2] =
        [::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int; 2];
    pub(super) static mut Max_FSNAN_e: [::core::ffi::c_int; 2] = [0; 2];
    pub(super) static mut ScaleSize_e: [::core::ffi::c_double; 2] = [0.; 2];
    pub(super) static mut TCpyCell_e: [::core::ffi::c_int; 2] = [0; 2];
    pub(super) static mut S00_e: [*mut dcomplex; 2] =
        [::core::ptr::null::<dcomplex>() as *mut dcomplex; 2];
    pub(super) static mut S01_e: [*mut dcomplex; 2] =
        [::core::ptr::null::<dcomplex>() as *mut dcomplex; 2];
    pub(super) static mut H00_e: [*mut *mut dcomplex; 2] =
        [::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex; 2];
    pub(super) static mut H01_e: [*mut *mut dcomplex; 2] =
        [::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex; 2];
    pub(super) static mut SCC: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut SCL: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut SCR: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut HCC: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    pub(super) static mut HCL: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    pub(super) static mut HCR: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    pub(super) static mut tran_transmission: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    pub(super) static mut tran_surfgreen_iteration_max: ::core::ffi::c_int = 0;
    pub(super) static mut tran_surfgreen_eps: ::core::ffi::c_double = 0.;
    pub(super) static mut Tran_current_num_step: ::core::ffi::c_int = 0;
    pub(super) static mut Tran_current_energy_step: ::core::ffi::c_double = 0.;
    pub(super) static mut Tran_current_cutoff: ::core::ffi::c_double = 0.;
    pub(super) static mut Tran_current_im_energy: ::core::ffi::c_double = 0.;
    pub(super) static mut Tran_current_lower_bound: ::core::ffi::c_double = 0.;
    pub(super) static mut SCF_tran_bias_apply: ::core::ffi::c_int = 0;
    pub(super) static mut tran_transmission_on: ::core::ffi::c_int = 0;
    pub(super) static mut tran_transmission_energyrange: [::core::ffi::c_double; 3] = [0.; 3];
    pub(super) static mut tran_transmission_energydiv: ::core::ffi::c_int = 0;
    pub(super) static mut tran_interpolate: ::core::ffi::c_int = 0;
    pub(super) static mut interpolate_filename1: [::core::ffi::c_char; 500] = [0; 500];
    pub(super) static mut interpolate_filename2: [::core::ffi::c_char; 500] = [0; 500];
    pub(super) static mut interpolate_c1: ::core::ffi::c_double = 0.;
    pub(super) static mut interpolate_c2: ::core::ffi::c_double = 0.;
    pub(super) static mut TRAN_TKspace_grid3: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_TKspace_grid2: ::core::ffi::c_int = 0;
    pub(super) static mut current: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut Order_Lead_Side: [::core::ffi::c_int; 2] = [0; 2];
    pub(super) static mut tran_bias_apply: ::core::ffi::c_int = 0;
    pub(super) static mut tran_biasvoltage_e: [::core::ffi::c_double; 2] = [0.; 2];
    pub(super) static mut filepath: [::core::ffi::c_char; 100] = [0; 100];
    pub(super) static mut filename: [::core::ffi::c_char; 100] = [0; 100];
    pub(super) static mut tranbfilename: [::core::ffi::c_char; 100] = [0; 100];
    pub(super) static mut TRAN_Channel: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_CurrentDensity: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_OffDiagonalCurrent: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_Channel_Num: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_Channel_Nkpoint: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_Channel_Nenergy: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_Channel_kpoint: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut TRAN_Channel_energy: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut VCC: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    pub(super) static mut RhoNL: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut Jmat: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut JLocASym: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut JLocSym: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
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
