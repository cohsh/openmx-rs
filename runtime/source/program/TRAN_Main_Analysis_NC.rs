// Original source: source/TRAN_Main_Analysis_NC.c.
// /**********************************************************************
//   TRAN_Main_Analysis_NC.c:
//
//   TRAN_Main_Analysis_NC.c is a subroutine to analyze transport properties
//   such as electronic transmission, current, eigen channel, and current
//   distribution in real space based on the non-colliear density functional
//   theories and the non-equilibrium Green's function method.
//
//   Log of TRAN_Main_Analysis_NC.c:
//
//      15/Dec./2011  released by Y. Xiao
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
    fn TRAN_Calc_CurrentDensity_NC(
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
        JLocSym: *mut *mut *mut *mut ::core::ffi::c_double,
        JLocAsym: *mut *mut *mut ::core::ffi::c_double,
        RhoNLNL: *mut *mut *mut ::core::ffi::c_double,
        Jmat: *mut *mut *mut *mut ::core::ffi::c_double,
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
    fn MTRAN_EigenChannel_NC(
        comm1: MPI_Comm,
        numprocs: ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        myid0: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ChemP_e: *mut ::core::ffi::c_double,
        NUM_c: ::core::ffi::c_int,
        NUM_e: *mut ::core::ffi::c_int,
        H00_e: *mut *mut dcomplex,
        S00_e: *mut *mut dcomplex,
        H01_e: *mut *mut dcomplex,
        S01_e: *mut *mut dcomplex,
        HCC: *mut dcomplex,
        HCL: *mut dcomplex,
        HCR: *mut dcomplex,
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
        EChannel: *mut *mut *mut dcomplex,
        eigentrans: *mut *mut ::core::ffi::c_double,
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
pub unsafe extern "C" fn TRAN_Main_Analysis_NC(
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
    let mut eigentrans: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut eigentrans_sum: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut EChannel: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut dcomplex>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NUM_cs: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut comm_tmp: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut fnameout: [::core::ffi::c_char; 100] = [0; 100];
    MPI_Comm_size(comm1, &raw mut numprocs0);
    MPI_Comm_rank(comm1, &raw mut myid0);
    if myid0 == Host_ID {
        'port_c_scope_39329: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Welcome to TranMain_NC                                \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This is a post-processing code of OpenMX to calculate \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" electronic transmission and current.                  \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Copyright (C), 2002-2026, H.Kino and T.Ozaki          \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" TranMain_NC comes with ABSOLUTELY NO WARRANTY.         \n\0" as *const u8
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
    );
    MTRAN_Read_Tran_HS(
        comm1,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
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
        'port_c_scope_30511: {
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
        'port_c_scope_25937: {
            CGlobals::current = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_TKspace_grid2 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_25939: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_29785: {
                        let fresh0 = &raw mut *CGlobals::current.offset(i2 as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_TKspace_grid3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_29787: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_29791: {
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
            'port_c_scope_25941: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_29721: {
                        let fresh2 = &raw mut *op_flag.offset(i2 as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_TKspace_grid3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_29723: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_29727: {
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
            'port_c_scope_25943: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_29677: {
                        'port_c_scope_29678: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_29682: {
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
            'port_c_scope_25951: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_29466: {
                        k2 = -0.5f64
                            + (2.0f64 * i2 as ::core::ffi::c_double + 1.0f64)
                                / (2.0f64 * CGlobals::TRAN_TKspace_grid2 as ::core::ffi::c_double)
                            + Shift_K_Point;
                        'port_c_scope_29468: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_29472: {
                                    k3 = -0.5f64
                                        + (2.0f64 * i3 as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64
                                                * CGlobals::TRAN_TKspace_grid3
                                                    as ::core::ffi::c_double)
                                        - Shift_K_Point;
                                    if (0 as ::core::ffi::c_int)
                                        < *(*op_flag.offset(i2 as isize)).offset(i3 as isize)
                                    {
                                        'port_c_scope_29476: {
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
                'port_c_scope_29119: {
                    parallel_mode = 0 as ::core::ffi::c_int;
                    'port_c_scope_29274: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs0 {
                            'port_c_scope_29356: {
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
                                'port_c_scope_29362: {
                                    k = S_knum;
                                    while k <= E_knum {
                                        'port_c_scope_29366: {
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
                'port_c_scope_29120: {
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
                    'port_c_scope_29133: {
                        k = 0 as ::core::ffi::c_int;
                        while k < T_knum {
                            'port_c_scope_29137: {
                                *T_k_ID.offset(k as isize) =
                                    *Comm_World_StartID1.offset(k as isize);
                            }
                            k += 1;
                        }
                    }
                }
            }
            NUM_cs = CGlobals::NUM_c / 2 as ::core::ffi::c_int;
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
            'port_c_scope_25959: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_28663: {
                        let fresh3 = &raw mut *CGlobals::JLocSym.offset(k as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_28665: {
                            iside = 0 as ::core::ffi::c_int;
                            while iside < 3 as ::core::ffi::c_int {
                                'port_c_scope_28915: {
                                    let fresh4 = &raw mut *(*CGlobals::JLocSym.offset(k as isize))
                                        .offset(iside as isize);
                                    *fresh4 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(NUM_cs as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_28917: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < NUM_cs {
                                            'port_c_scope_28921: {
                                                let fresh5 = &raw mut *(*(*CGlobals::JLocSym
                                                    .offset(k as isize))
                                                .offset(iside as isize))
                                                .offset(i as isize);
                                                *fresh5 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(NUM_cs as size_t),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_28923: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NUM_cs {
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
                        'port_c_scope_28667: {
                            iside = 0 as ::core::ffi::c_int;
                            while iside < 2 as ::core::ffi::c_int {
                                'port_c_scope_28801: {
                                    let fresh7 = &raw mut *(*CGlobals::Jmat.offset(k as isize))
                                        .offset(iside as isize);
                                    *fresh7 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(NUM_cs as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_28803: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < NUM_cs {
                                            'port_c_scope_28807: {
                                                let fresh8 = &raw mut *(*(*CGlobals::Jmat
                                                    .offset(k as isize))
                                                .offset(iside as isize))
                                                .offset(i as isize);
                                                *fresh8 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(NUM_cs as size_t),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_28809: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NUM_cs {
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
                                .wrapping_mul(NUM_cs as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        let fresh10 = &raw mut *CGlobals::RhoNL.offset(k as isize);
                        *fresh10 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(NUM_cs as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_28670: {
                            i = 0 as ::core::ffi::c_int;
                            while i < NUM_cs {
                                'port_c_scope_28674: {
                                    let fresh11 = &raw mut *(*CGlobals::JLocASym
                                        .offset(k as isize))
                                    .offset(i as isize);
                                    *fresh11 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(NUM_cs as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    let fresh12 = &raw mut *(*CGlobals::RhoNL.offset(k as isize))
                                        .offset(i as isize);
                                    *fresh12 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(NUM_cs as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_28677: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < NUM_cs {
                                            'port_c_scope_28681: {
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
            'port_c_scope_25963: {
                kloop0 = 0 as ::core::ffi::c_int;
                while kloop0 < num_kloop0 {
                    'port_c_scope_25967: {
                        kloop = S_knum + kloop0;
                        k2 = *T_KGrids2.offset(kloop as isize);
                        k3 = *T_KGrids3.offset(kloop as isize);
                        i2 = *T_IGrids2.offset(kloop as isize);
                        i3 = *T_IGrids3.offset(kloop as isize);
                        k_op = *T_op_flag.offset(kloop as isize);
                        printf(
                            b"  myid0=%5d i2=%2d i3=%2d  k2=%8.4f k3=%8.4f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid0,
                            i2,
                            i3,
                            k2,
                            k3,
                        );
                        fflush(CGlobals::stdout);
                        if parallel_mode != 0 {
                            'port_c_scope_28527: {
                                comm_tmp = *MPI_CommWD1.offset(myworld1 as isize);
                                numprocs_tmp = numprocs1;
                                myid_tmp = myid1;
                            }
                        } else {
                            'port_c_scope_28528: {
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
                            &raw mut CGlobals::iHNL_e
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
                            &raw mut CGlobals::H00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut dcomplex,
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
                            &raw mut CGlobals::iHNL_e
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
                            &raw mut CGlobals::H00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut dcomplex,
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
                            CGlobals::iHNL,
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
                            &raw mut CGlobals::H00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut dcomplex,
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
                            &raw mut CGlobals::H00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut dcomplex,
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
                    }
                    kloop0 += 1;
                }
            }
        }
    }
    'port_c_scope_9450: {
        k = 0 as ::core::ffi::c_int;
        while k < T_knum {
            'port_c_scope_25867: {
                ID = *T_k_ID.offset(k as isize);
                i2 = *T_IGrids2.offset(k as isize);
                i3 = *T_IGrids3.offset(k as isize);
                MPI_Bcast(
                    *(*CGlobals::current.offset(i2 as isize)).offset(i3 as isize)
                        as *mut ::core::ffi::c_void,
                    2 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    comm1,
                );
                MPI_Barrier(comm1);
            }
            k += 1;
        }
    }
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_25070: {
            MPI_Barrier(comm1);
            if myid0 == Host_ID {
                printf(b"\nTransmission:  files\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fflush(CGlobals::stdout);
            MPI_Barrier(comm1);
            'port_c_scope_25075: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_25079: {
                        ID = *T_k_ID.offset(k as isize);
                        k2 = *T_KGrids2.offset(k as isize);
                        k3 = *T_KGrids3.offset(k as isize);
                        i2 = *T_IGrids2.offset(k as isize);
                        i3 = *T_IGrids3.offset(k as isize);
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
                    }
                    k += 1;
                }
            }
        }
    }
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_24240: {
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
        'port_c_scope_23070: {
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
        'port_c_scope_22541: {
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
            'port_c_scope_22546: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_22590: {
                        'port_c_scope_22591: {
                            iside = 0 as ::core::ffi::c_int;
                            while iside < 3 as ::core::ffi::c_int {
                                'port_c_scope_22892: {
                                    'port_c_scope_22893: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < NUM_cs {
                                            'port_c_scope_22897: {
                                                'port_c_scope_22898: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NUM_cs {
                                                        *(*(*(*CGlobals::JLocSym
                                                            .offset(k as isize))
                                                        .offset(iside as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize) =
                                                            *(*(*(*CGlobals::JLocSym
                                                                .offset(k as isize))
                                                            .offset(iside as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                / (CGlobals::TRAN_TKspace_grid2
                                                                    * CGlobals::TRAN_TKspace_grid3)
                                                                    as ::core::ffi::c_double;
                                                        j += 1;
                                                    }
                                                }
                                                MPI_Allreduce(
                                                    MPI_IN_PLACE,
                                                    *(*(*CGlobals::JLocSym.offset(k as isize))
                                                        .offset(iside as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                    NUM_cs,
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
                        'port_c_scope_22592: {
                            iside = 0 as ::core::ffi::c_int;
                            while iside < 2 as ::core::ffi::c_int {
                                'port_c_scope_22770: {
                                    'port_c_scope_22771: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < NUM_cs {
                                            'port_c_scope_22775: {
                                                'port_c_scope_22776: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NUM_cs {
                                                        *(*(*(*CGlobals::Jmat
                                                            .offset(k as isize))
                                                        .offset(iside as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize) =
                                                            *(*(*(*CGlobals::Jmat
                                                                .offset(k as isize))
                                                            .offset(iside as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                / (CGlobals::TRAN_TKspace_grid2
                                                                    * CGlobals::TRAN_TKspace_grid3)
                                                                    as ::core::ffi::c_double;
                                                        j += 1;
                                                    }
                                                }
                                                MPI_Allreduce(
                                                    MPI_IN_PLACE,
                                                    *(*(*CGlobals::Jmat.offset(k as isize))
                                                        .offset(iside as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                    NUM_cs,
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
                        'port_c_scope_22593: {
                            i = 0 as ::core::ffi::c_int;
                            while i < NUM_cs {
                                'port_c_scope_22597: {
                                    'port_c_scope_22598: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < NUM_cs {
                                            'port_c_scope_22676: {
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
                                        NUM_cs,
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
                                        NUM_cs,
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
                NUM_cs,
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
    'port_c_scope_9455: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_22322: {
                'port_c_scope_22323: {
                    iside = 0 as ::core::ffi::c_int;
                    while iside < 3 as ::core::ffi::c_int {
                        'port_c_scope_22475: {
                            'port_c_scope_22476: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NUM_cs {
                                    'port_c_scope_22495: {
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
                'port_c_scope_22325: {
                    iside = 0 as ::core::ffi::c_int;
                    while iside < 2 as ::core::ffi::c_int {
                        'port_c_scope_22406: {
                            'port_c_scope_22407: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NUM_cs {
                                    'port_c_scope_22427: {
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
                'port_c_scope_22327: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_cs {
                        'port_c_scope_22353: {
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
        'port_c_scope_9682: {
            if myid0 == Host_ID {
                'port_c_scope_22246: {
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
                        b"  File index : *.traneval#k_#E_#spin *.tranevec#k_#E_#spin \n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            fflush(CGlobals::stdout);
            MPI_Barrier(comm1);
            eigentrans = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nkpoint as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            eigentrans_sum = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nkpoint as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            EChannel = malloc(
                (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::TRAN_Channel_Nkpoint as size_t),
            ) as *mut *mut *mut *mut dcomplex;
            'port_c_scope_9689: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_21940: {
                        let fresh13 = &raw mut *eigentrans.offset(kloop as isize);
                        *fresh13 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_Channel_Nenergy as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        let fresh14 = &raw mut *eigentrans_sum.offset(kloop as isize);
                        *fresh14 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_Channel_Nenergy as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        let fresh15 = &raw mut *EChannel.offset(kloop as isize);
                        *fresh15 = malloc(
                            (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                .wrapping_mul(CGlobals::TRAN_Channel_Nenergy as size_t),
                        ) as *mut *mut *mut dcomplex;
                        'port_c_scope_21944: {
                            iw = 0 as ::core::ffi::c_int;
                            while iw < CGlobals::TRAN_Channel_Nenergy {
                                'port_c_scope_21948: {
                                    let fresh16 = &raw mut *(*eigentrans.offset(kloop as isize))
                                        .offset(iw as isize);
                                    *fresh16 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::TRAN_Channel_Num
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    let fresh17 = &raw mut *(*eigentrans_sum
                                        .offset(kloop as isize))
                                    .offset(iw as isize);
                                    *fresh17 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(1 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    *(*(*eigentrans_sum.offset(kloop as isize))
                                        .offset(iw as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                                    let fresh18 = &raw mut *(*EChannel.offset(kloop as isize))
                                        .offset(iw as isize);
                                    *fresh18 = malloc(
                                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::TRAN_Channel_Num
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut dcomplex;
                                    'port_c_scope_21953: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::TRAN_Channel_Num
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21957: {
                                                *(*(*eigentrans.offset(kloop as isize))
                                                    .offset(iw as isize))
                                                .offset(i as isize) = 0.0f64;
                                                let fresh19 = &raw mut *(*(*EChannel
                                                    .offset(kloop as isize))
                                                .offset(iw as isize))
                                                .offset(i as isize);
                                                *fresh19 = malloc(
                                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                                        .wrapping_mul(CGlobals::NUM_c as size_t),
                                                )
                                                    as *mut dcomplex;
                                                'port_c_scope_21960: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::NUM_c {
                                                        'port_c_scope_21964: {
                                                            (*(*(*(*EChannel
                                                                .offset(kloop as isize))
                                                            .offset(iw as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .r = 0.0f64;
                                                            (*(*(*(*EChannel
                                                                .offset(kloop as isize))
                                                            .offset(iw as isize))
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
                'port_c_scope_21557: {
                    parallel_mode = 0 as ::core::ffi::c_int;
                    'port_c_scope_21728: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs0 {
                            'port_c_scope_21812: {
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
                                'port_c_scope_21818: {
                                    k = S_knum;
                                    while k <= E_knum {
                                        'port_c_scope_21822: {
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
                'port_c_scope_21558: {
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
                    'port_c_scope_21571: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::TRAN_Channel_Nkpoint {
                            'port_c_scope_21575: {
                                *T_k_ID.offset(k as isize) =
                                    *Comm_World_StartID2.offset(k as isize);
                            }
                            k += 1;
                        }
                    }
                }
            }
            'port_c_scope_9693: {
                kloop0 = 0 as ::core::ffi::c_int;
                while kloop0 < num_kloop0 {
                    'port_c_scope_10349: {
                        kloop = kloop0 + S_knum;
                        k2 = *(*CGlobals::TRAN_Channel_kpoint.offset(kloop as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        k3 = *(*CGlobals::TRAN_Channel_kpoint.offset(kloop as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        if parallel_mode != 0 {
                            'port_c_scope_21477: {
                                comm_tmp = *MPI_CommWD2.offset(myworld2 as isize);
                                numprocs_tmp = numprocs2;
                                myid_tmp = myid2;
                            }
                        } else {
                            'port_c_scope_21478: {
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
                            &raw mut CGlobals::iHNL_e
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
                            &raw mut CGlobals::H00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut dcomplex,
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
                            &raw mut CGlobals::iHNL_e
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
                            &raw mut CGlobals::H00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut dcomplex,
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
                            CGlobals::iHNL,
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
                        MTRAN_EigenChannel_NC(
                            comm_tmp,
                            numprocs_tmp,
                            myid_tmp,
                            myid0,
                            CGlobals::SpinP_switch,
                            &raw mut CGlobals::ChemP_e as *mut ::core::ffi::c_double,
                            CGlobals::NUM_c,
                            &raw mut CGlobals::NUM_e as *mut ::core::ffi::c_int,
                            &raw mut CGlobals::H00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::S00_e as *mut *mut dcomplex,
                            &raw mut CGlobals::H01_e as *mut *mut dcomplex,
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
            'port_c_scope_9697: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_10075: {
                        'port_c_scope_10076: {
                            iw = 0 as ::core::ffi::c_int;
                            while iw < CGlobals::TRAN_Channel_Nenergy {
                                'port_c_scope_10080: {
                                    MPI_Allreduce(
                                        MPI_IN_PLACE,
                                        *(*eigentrans.offset(kloop as isize)).offset(iw as isize)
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
                                    MPI_Allreduce(
                                        MPI_IN_PLACE,
                                        *(*eigentrans_sum.offset(kloop as isize))
                                            .offset(iw as isize)
                                            as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_dblprec
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        &raw mut CGlobals::ompi_mpi_op_sum
                                            as *mut ::core::ffi::c_void
                                            as MPI_Op,
                                        comm1,
                                    );
                                    'port_c_scope_10083: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::TRAN_Channel_Num {
                                            'port_c_scope_10087: {
                                                MPI_Allreduce(
                                                    MPI_IN_PLACE,
                                                    *(*(*EChannel.offset(kloop as isize))
                                                        .offset(iw as isize))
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
                'port_c_scope_10020: {
                    printf(
                        b"\n  Eigenchannel calculation finished \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"  They are written in plottable files. \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"  File index : *.tranec#k_#E_#spin_#branch_r.xsf  \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"               *.tranec#k_#E_#spin_#branch_i.xsf  \n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            'port_c_scope_9700: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_9887: {
                        'port_c_scope_9888: {
                            iw = 0 as ::core::ffi::c_int;
                            while iw < CGlobals::TRAN_Channel_Nenergy {
                                'port_c_scope_9892: {
                                    'port_c_scope_9893: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::TRAN_Channel_Num {
                                            'port_c_scope_9897: {
                                                'port_c_scope_9898: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < 2 as ::core::ffi::c_int {
                                                        'port_c_scope_9902: {
                                                            TRAN_Output_ChannelCube(
                                                                kloop,
                                                                iw,
                                                                k,
                                                                i,
                                                                CGlobals::NUM_c
                                                                    / 2 as ::core::ffi::c_int,
                                                                *CGlobals::TRAN_Channel_kpoint
                                                                    .offset(kloop as isize),
                                                                (*(*(*EChannel
                                                                    .offset(kloop as isize))
                                                                .offset(iw as isize))
                                                                .offset(i as isize))
                                                                .offset(
                                                                    (k * CGlobals::NUM_c
                                                                        / 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                    as *mut dcomplex,
                                                                MP,
                                                                *(*(*eigentrans
                                                                    .offset(kloop as isize))
                                                                .offset(iw as isize))
                                                                .offset(i as isize),
                                                                *CGlobals::TRAN_Channel_energy
                                                                    .offset(iw as isize),
                                                            );
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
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
            'port_c_scope_9702: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_9763: {
                        'port_c_scope_9764: {
                            iw = 0 as ::core::ffi::c_int;
                            while iw < CGlobals::TRAN_Channel_Nenergy {
                                'port_c_scope_9791: {
                                    'port_c_scope_9792: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::TRAN_Channel_Num
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_9827: {
                                                free(
                                                    *(*(*EChannel.offset(kloop as isize))
                                                        .offset(iw as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(*(*eigentrans.offset(kloop as isize)).offset(iw as isize)
                                        as *mut ::core::ffi::c_void);
                                    free(*(*EChannel.offset(kloop as isize)).offset(iw as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                iw += 1;
                            }
                        }
                        free(*eigentrans.offset(kloop as isize) as *mut ::core::ffi::c_void);
                        free(*EChannel.offset(kloop as isize) as *mut ::core::ffi::c_void);
                    }
                    kloop += 1;
                }
            }
            free(eigentrans as *mut ::core::ffi::c_void);
            free(EChannel as *mut ::core::ffi::c_void);
            free(NPROCS_ID2 as *mut ::core::ffi::c_void);
            free(Comm_World2 as *mut ::core::ffi::c_void);
            free(NPROCS_WD2 as *mut ::core::ffi::c_void);
            free(Comm_World_StartID2 as *mut ::core::ffi::c_void);
            free(MPI_CommWD2 as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_9464: {
            'port_c_scope_9465: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_9629: {
                        'port_c_scope_9630: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_9645: {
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
            'port_c_scope_9467: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_9597: {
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
                'port_c_scope_9477: {
                    if Num_Comm_World1 <= numprocs0 {
                        'port_c_scope_9521: {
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
        'port_c_scope_39090: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
                ext,
            );
        }
    } else if CGlobals::tran_interpolate == 1 as ::core::ffi::c_int {
        'port_c_scope_39093: {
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
        'port_c_scope_39054: {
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
    let fresh31 = i;
    i = i + 1;
    CGlobals::SpinP_switch = iv[fresh31 as usize];
    let fresh32 = i;
    i = i + 1;
    CGlobals::NUM_c = iv[fresh32 as usize];
    let fresh33 = i;
    i = i + 1;
    CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] = iv[fresh33 as usize];
    let fresh34 = i;
    i = i + 1;
    CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] = iv[fresh34 as usize];
    i = 0 as ::core::ffi::c_int;
    fread(
        &raw mut v as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    let fresh35 = i;
    i = i + 1;
    CGlobals::ChemP = v[fresh35 as usize];
    let fresh36 = i;
    i = i + 1;
    CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] = v[fresh36 as usize];
    let fresh37 = i;
    i = i + 1;
    CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] = v[fresh37 as usize];
    if myid0 == 0 as ::core::ffi::c_int && CGlobals::tran_interpolate == 0 as ::core::ffi::c_int {
        'port_c_scope_38863: {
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
    let fresh38 = i;
    i = i + 1;
    CGlobals::atomnum = iv[fresh38 as usize];
    let fresh39 = i;
    i = i + 1;
    CGlobals::atomnum_e[0 as ::core::ffi::c_int as usize] = iv[fresh39 as usize];
    let fresh40 = i;
    i = i + 1;
    CGlobals::atomnum_e[1 as ::core::ffi::c_int as usize] = iv[fresh40 as usize];
    i = 0 as ::core::ffi::c_int;
    fread(
        &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        3 as size_t,
        fp,
    );
    let fresh41 = i;
    i = i + 1;
    CGlobals::SpeciesNum = iv[fresh41 as usize];
    let fresh42 = i;
    i = i + 1;
    CGlobals::SpeciesNum_e[0 as ::core::ffi::c_int as usize] = iv[fresh42 as usize];
    let fresh43 = i;
    i = i + 1;
    CGlobals::SpeciesNum_e[1 as ::core::ffi::c_int as usize] = iv[fresh43 as usize];
    i = 0 as ::core::ffi::c_int;
    fread(
        &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        3 as size_t,
        fp,
    );
    let fresh44 = i;
    i = i + 1;
    CGlobals::TCpyCell = iv[fresh44 as usize];
    let fresh45 = i;
    i = i + 1;
    CGlobals::TCpyCell_e[0 as ::core::ffi::c_int as usize] = iv[fresh45 as usize];
    let fresh46 = i;
    i = i + 1;
    CGlobals::TCpyCell_e[1 as ::core::ffi::c_int as usize] = iv[fresh46 as usize];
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
    'port_c_scope_32358: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_38356: {
                let fresh47 = &raw mut *CGlobals::natn.offset(i as isize);
                *fresh47 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(size1 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_32359: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_38326: {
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
    'port_c_scope_32362: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_38234: {
                let fresh48 = &raw mut *CGlobals::ncn.offset(i as isize);
                *fresh48 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(size1 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_32363: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_38204: {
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
    'port_c_scope_32369: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
            'port_c_scope_38079: {
                let fresh49 = &raw mut *CGlobals::atv_ijk.offset(i as isize);
                *fresh49 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    id = 0 as ::core::ffi::c_int;
    'port_c_scope_32371: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
            'port_c_scope_37994: {
                'port_c_scope_37995: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_38037: {
                            let fresh50 = id;
                            id = id + 1;
                            *(*CGlobals::atv_ijk.offset(i as isize)).offset(j as isize) =
                                *ia_vec.offset(fresh50 as isize);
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
    'port_c_scope_32374: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_37712: {
                let fresh51 = &raw mut *CGlobals::OLP.offset(k as isize);
                *fresh51 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_37715: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_37719: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_37908: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_37909: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh52 = &raw mut *(*CGlobals::OLP.offset(k as isize))
                                .offset(Gc_AN as isize);
                            *fresh52 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_37722: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_37726: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_37829: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_37830: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh53 = &raw mut *(*(*CGlobals::OLP
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh53 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_37729: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_37733: {
                                                    let fresh54 = &raw mut *(*(*(*CGlobals::OLP
                                                        .offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh54 =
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
                                                        'port_c_scope_37737: {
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
    'port_c_scope_32376: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_37429: {
                let fresh55 = &raw mut *CGlobals::H.offset(k as isize);
                *fresh55 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_37432: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_37436: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_37625: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_37626: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh56 =
                                &raw mut *(*CGlobals::H.offset(k as isize)).offset(Gc_AN as isize);
                            *fresh56 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_37439: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_37443: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_37546: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_37547: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh57 = &raw mut *(*(*CGlobals::H
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh57 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_37446: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_37450: {
                                                    let fresh58 = &raw mut *(*(*(*CGlobals::H
                                                        .offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh58 =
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
                                                        'port_c_scope_37454: {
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
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_37139: {
            CGlobals::iHNL = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_37141: {
                k = 0 as ::core::ffi::c_int;
                while k < 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
                    'port_c_scope_37145: {
                        let fresh59 = &raw mut *CGlobals::iHNL.offset(k as isize);
                        *fresh59 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        'port_c_scope_37148: {
                            Gc_AN = 0 as ::core::ffi::c_int;
                            while Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_37152: {
                                    if Gc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_37341: {
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_37342: {
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                        }
                                    }
                                    let fresh60 = &raw mut *(*CGlobals::iHNL.offset(k as isize))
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
                                    'port_c_scope_37155: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_37159: {
                                                if Gc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_37262: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_37263: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                let fresh61 = &raw mut *(*(*CGlobals::iHNL
                                                    .offset(k as isize))
                                                .offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                                *fresh61 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(tno0 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_37162: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_37166: {
                                                            let fresh62 =
                                                                &raw mut *(*(*(*CGlobals::iHNL
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize);
                                                            *fresh62 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(tno1 as size_t),
                                                            )
                                                                as *mut ::core::ffi::c_double;
                                                            if Gc_AN != 0 as ::core::ffi::c_int {
                                                                'port_c_scope_37170: {
                                                                    fread(
                                                                        *(*(*(*CGlobals::iHNL.offset(k as isize)).offset(Gc_AN as isize))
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
    }
    CGlobals::H0 = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_32379: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_36865: {
                let fresh63 = &raw mut *CGlobals::H0.offset(k as isize);
                *fresh63 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_36868: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_36872: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_37061: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_37062: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh64 =
                                &raw mut *(*CGlobals::H0.offset(k as isize)).offset(Gc_AN as isize);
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
                            'port_c_scope_36875: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_36879: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_36982: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_36983: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh65 = &raw mut *(*(*CGlobals::H0
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh65 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_36882: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_36886: {
                                                    let fresh66 = &raw mut *(*(*(*CGlobals::H0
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
                                                        'port_c_scope_36890: {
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
    'port_c_scope_32380: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_35211: {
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
                'port_c_scope_35223: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_36584: {
                            let fresh67 =
                                &raw mut *CGlobals::natn_e[iside as usize].offset(i as isize);
                            *fresh67 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(size1 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_35224: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_36547: {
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
                'port_c_scope_35226: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_36489: {
                            let fresh68 =
                                &raw mut *CGlobals::ncn_e[iside as usize].offset(i as isize);
                            *fresh68 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(size1 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_35227: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_36452: {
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
                'port_c_scope_35232: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int {
                        'port_c_scope_36356: {
                            let fresh69 =
                                &raw mut *CGlobals::atv_ijk_e[iside as usize].offset(i as isize);
                            *fresh69 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(4 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        i += 1;
                    }
                }
                id = 0 as ::core::ffi::c_int;
                'port_c_scope_35234: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int {
                        'port_c_scope_36301: {
                            'port_c_scope_36302: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_36306: {
                                        let fresh70 = id;
                                        id = id + 1;
                                        *(*CGlobals::atv_ijk_e[iside as usize]
                                            .offset(i as isize))
                                        .offset(j as isize) = *ia_vec.offset(fresh70 as isize);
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
                'port_c_scope_35237: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 4 as ::core::ffi::c_int {
                        'port_c_scope_35943: {
                            let fresh71 =
                                &raw mut *CGlobals::OLP_e[iside as usize].offset(k as isize);
                            *fresh71 = malloc(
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
                            'port_c_scope_35946: {
                                Gc_AN = 0 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                    'port_c_scope_35950: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_36175: {
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_36176: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                            }
                                        }
                                        let fresh72 = &raw mut *(*CGlobals::OLP_e[iside as usize]
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize);
                                        *fresh72 =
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
                                        'port_c_scope_35953: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN
                                                <= *CGlobals::FNAN_e[iside as usize]
                                                    .offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_35957: {
                                                    if Gc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_36072: {
                                                            tno1 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_36073: {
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
                                                    let fresh73 = &raw mut *(*(*CGlobals::OLP_e
                                                        [iside as usize]
                                                        .offset(k as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    *fresh73 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(tno0 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_35960: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_35964: {
                                                                let fresh74 =
                                                                    &raw mut *(*(*(*CGlobals::OLP_e[iside as usize]
                                                                        .offset(k as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize);
                                                                *fresh74 = malloc(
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
                                                                    'port_c_scope_35968: {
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
                'port_c_scope_35239: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                        'port_c_scope_35596: {
                            let fresh75 =
                                &raw mut *CGlobals::H_e[iside as usize].offset(k as isize);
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
                            'port_c_scope_35599: {
                                Gc_AN = 0 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                    'port_c_scope_35603: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_35828: {
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_35829: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                            }
                                        }
                                        let fresh76 = &raw mut *(*CGlobals::H_e[iside as usize]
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
                                        'port_c_scope_35606: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN
                                                <= *CGlobals::FNAN_e[iside as usize]
                                                    .offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_35610: {
                                                    if Gc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_35725: {
                                                            tno1 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_35726: {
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
                                                    let fresh77 = &raw mut *(*(*CGlobals::H_e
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
                                                    'port_c_scope_35613: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_35617: {
                                                                let fresh78 = &raw mut *(*(*(*CGlobals::H_e
                                                                    [iside as usize]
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
                                                                    'port_c_scope_35621: {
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
                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                    'port_c_scope_35242: {
                        CGlobals::iHNL_e[iside as usize] = malloc(
                            (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(
                                    (2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_35244: {
                            k = 0 as ::core::ffi::c_int;
                            while k < 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
                                'port_c_scope_35248: {
                                    let fresh79 = &raw mut *CGlobals::iHNL_e[iside as usize]
                                        .offset(k as isize);
                                    *fresh79 =
                                        malloc(
                                            (::core::mem::size_of::<
                                                *mut *mut *mut ::core::ffi::c_double,
                                            >()
                                                as size_t)
                                                .wrapping_mul(
                                                    (CGlobals::atomnum_e[iside as usize]
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut *mut *mut ::core::ffi::c_double;
                                    *CGlobals::FNAN_e[iside as usize]
                                        .offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    'port_c_scope_35251: {
                                        Gc_AN = 0 as ::core::ffi::c_int;
                                        while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                            'port_c_scope_35255: {
                                                if Gc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_35480: {
                                                        tno0 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_35481: {
                                                        Cwan = *CGlobals::WhatSpecies_e
                                                            [iside as usize]
                                                            .offset(Gc_AN as isize);
                                                        tno0 = *CGlobals::Spe_Total_CNO_e
                                                            [iside as usize]
                                                            .offset(Cwan as isize);
                                                    }
                                                }
                                                let fresh80 = &raw mut *(*CGlobals::iHNL_e
                                                    [iside as usize]
                                                    .offset(k as isize))
                                                .offset(Gc_AN as isize);
                                                *fresh80 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (*CGlobals::FNAN_e[iside as usize]
                                                                .offset(Gc_AN as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_35258: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN_e[iside as usize]
                                                            .offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_35262: {
                                                            if Gc_AN == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_35377: {
                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_35378: {
                                                                    Gh_AN = *(*CGlobals::natn_e
                                                                        [iside as usize]
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies_e
                                                                        [iside as usize]
                                                                        .offset(Gh_AN as isize);
                                                                    tno1 =
                                                                        *CGlobals::Spe_Total_CNO_e
                                                                            [iside as usize]
                                                                            .offset(Hwan as isize);
                                                                }
                                                            }
                                                            let fresh81 =
                                                                &raw mut *(*(*CGlobals::iHNL_e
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
                                                            'port_c_scope_35265: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_35269: {
                                                                        let fresh82 = &raw mut *(*(*(*CGlobals::iHNL_e[iside as usize]
                                                                            .offset(k as isize))
                                                                            .offset(Gc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize);
                                                                        *fresh82 = malloc(
                                                                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                .wrapping_mul(tno1 as size_t),
                                                                        ) as *mut ::core::ffi::c_double;
                                                                        if Gc_AN != 0 as ::core::ffi::c_int {
                                                                            'port_c_scope_35273: {
                                                                                fread(
                                                                                    *(*(*(*CGlobals::iHNL_e[iside as usize].offset(k as isize))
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
                }
            }
            iside += 1;
        }
    }
    fclose(fp);
    if CGlobals::tran_interpolate == 1 as ::core::ffi::c_int {
        'port_c_scope_32384: {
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
                'port_c_scope_35148: {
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
                'port_c_scope_34932: {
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
            'port_c_scope_32431: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_34465: {
                        let fresh99 = &raw mut *CGlobals::natn.offset(i as isize);
                        *fresh99 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(size1 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_32432: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_34435: {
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
            'port_c_scope_32434: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_34392: {
                        let fresh100 = &raw mut *CGlobals::ncn.offset(i as isize);
                        *fresh100 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(size1 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_32435: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_34362: {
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
            'port_c_scope_32440: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                    'port_c_scope_34286: {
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
            'port_c_scope_32442: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                    'port_c_scope_34238: {
                        'port_c_scope_34239: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_34243: {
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
            'port_c_scope_32444: {
                k = 0 as ::core::ffi::c_int;
                while k < 4 as ::core::ffi::c_int {
                    'port_c_scope_34099: {
                        'port_c_scope_34100: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_34104: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                    'port_c_scope_34107: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_34111: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                                'port_c_scope_34115: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_34119: {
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
            'port_c_scope_32445: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_33905: {
                        'port_c_scope_33906: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_33910: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                    'port_c_scope_33913: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_33917: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                                'port_c_scope_33921: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_33925: {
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
                                                            'port_c_scope_33927: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_33931: {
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
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_33704: {
                    'port_c_scope_33705: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
                            'port_c_scope_33709: {
                                'port_c_scope_33710: {
                                    Gc_AN = 1 as ::core::ffi::c_int;
                                    while Gc_AN <= CGlobals::atomnum {
                                        'port_c_scope_33714: {
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_33717: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_33721: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_33725: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_33729: {
                                                                    fread(
                                                                        (&raw mut vtmp as *mut ::core::ffi::c_double)
                                                                            .offset(0 as ::core::ffi::c_int as isize)
                                                                            as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                        tno1 as size_t,
                                                                        fp,
                                                                    );
                                                                    'port_c_scope_33731: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno1 {
                                                                            'port_c_scope_33735: {
                                                                                *(*(*(*(*CGlobals::iHNL.offset(k as isize)).offset(Gc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) = CGlobals::interpolate_c1
                                                                                    * *(*(*(*(*CGlobals::iHNL.offset(k as isize)).offset(Gc_AN as isize))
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
            }
            'port_c_scope_32447: {
                iside = 0 as ::core::ffi::c_int;
                while iside <= 1 as ::core::ffi::c_int {
                    'port_c_scope_32480: {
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
                        'port_c_scope_32491: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_33462: {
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
                        'port_c_scope_32492: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_33425: {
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
                        'port_c_scope_32494: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_33367: {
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
                        'port_c_scope_32495: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_33330: {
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
                        'port_c_scope_32500: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_33233: {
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
                        'port_c_scope_32502: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_33176: {
                                    'port_c_scope_33177: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_33181: {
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
                        'port_c_scope_32504: {
                            k = 0 as ::core::ffi::c_int;
                            while k < 4 as ::core::ffi::c_int {
                                'port_c_scope_32992: {
                                    'port_c_scope_32993: {
                                        Gc_AN = 1 as ::core::ffi::c_int;
                                        while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                            'port_c_scope_32997: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                                'port_c_scope_33001: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN_e[iside as usize]
                                                            .offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_33005: {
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
                                                            'port_c_scope_33009: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_33013: {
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
                        'port_c_scope_32505: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                'port_c_scope_32762: {
                                    'port_c_scope_32763: {
                                        Gc_AN = 1 as ::core::ffi::c_int;
                                        while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                            'port_c_scope_32767: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                                'port_c_scope_32770: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN_e[iside as usize]
                                                            .offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_32774: {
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
                                                            'port_c_scope_32778: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_32782: {
                                                                        fread(
                                                                            (&raw mut vtmp as *mut ::core::ffi::c_double)
                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            tno1 as size_t,
                                                                            fp,
                                                                        );
                                                                        'port_c_scope_32784: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno1 {
                                                                                'port_c_scope_32788: {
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
                        if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                            'port_c_scope_32508: {
                                'port_c_scope_32509: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
                                        'port_c_scope_32513: {
                                            'port_c_scope_32514: {
                                                Gc_AN = 1 as ::core::ffi::c_int;
                                                while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                                    'port_c_scope_32518: {
                                                        Cwan = *CGlobals::WhatSpecies_e
                                                            [iside as usize]
                                                            .offset(Gc_AN as isize);
                                                        tno0 = *CGlobals::Spe_Total_CNO_e
                                                            [iside as usize]
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_32521: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN_e[iside as usize]
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_32525: {
                                                                    Gh_AN = *(*CGlobals::natn_e
                                                                        [iside as usize]
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies_e
                                                                        [iside as usize]
                                                                        .offset(Gh_AN as isize);
                                                                    tno1 =
                                                                        *CGlobals::Spe_Total_CNO_e
                                                                            [iside as usize]
                                                                            .offset(Hwan as isize);
                                                                    'port_c_scope_32529: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_32533: {
                                                                                fread(
                                                                                    (&raw mut vtmp as *mut ::core::ffi::c_double)
                                                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                                                        as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                    tno1 as size_t,
                                                                                    fp,
                                                                                );
                                                                                'port_c_scope_32535: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno1 {
                                                                                        'port_c_scope_32539: {
                                                                                            *(*(*(*(*CGlobals::iHNL_e[iside as usize].offset(k as isize))
                                                                                                .offset(Gc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) = CGlobals::interpolate_c1
                                                                                                * *(*(*(*(*CGlobals::iHNL_e[iside as usize].offset(k as isize))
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
                        }
                    }
                    iside += 1;
                }
            }
            if inconsistency != 0 as ::core::ffi::c_int {
                'port_c_scope_32450: {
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
    mut H00_e: *mut *mut dcomplex,
    mut S00_e: *mut *mut dcomplex,
    mut H01_e: *mut *mut dcomplex,
    mut S01_e: *mut *mut dcomplex,
    mut HCC: *mut dcomplex,
    mut HCL: *mut dcomplex,
    mut HCR: *mut dcomplex,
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
    'port_c_scope_27291: {
        k = 0 as ::core::ffi::c_int;
        while k <= 1 as ::core::ffi::c_int {
            'port_c_scope_28177: {
                'port_c_scope_28178: {
                    iw = 0 as ::core::ffi::c_int;
                    while iw < tran_transmission_energydiv {
                        'port_c_scope_28182: {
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
    'port_c_scope_27294: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_28128: {
                let fresh23 = &raw mut *iwIdx.offset(i as isize);
                *fresh23 = malloc(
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
    'port_c_scope_27296: {
        Miw = 0 as ::core::ffi::c_int;
        while Miw < Miwmax {
            'port_c_scope_27580: {
                iw = *(*iwIdx.offset(myid as isize)).offset(Miw as isize);
                if iw >= 0 as ::core::ffi::c_int {
                    'port_c_scope_27584: {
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
                        'port_c_scope_27587: {
                            k = 0 as ::core::ffi::c_int;
                            while k <= 0 as ::core::ffi::c_int {
                                'port_c_scope_27591: {
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *H00_e.offset(iside as isize),
                                        *H01_e.offset(iside as isize),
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
                                        HCL,
                                        SCL,
                                        SigmaL_R,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *H00_e.offset(iside as isize),
                                        *H01_e.offset(iside as isize),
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
                                        HCR,
                                        SCR,
                                        SigmaR_R,
                                    );
                                    TRAN_Calc_CentGreen(
                                        w, NUM_c, SigmaL_R, SigmaR_R, HCC, SCC, GC_R,
                                    );
                                    w.i = -w.i;
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *H00_e.offset(iside as isize),
                                        *H01_e.offset(iside as isize),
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
                                        HCL,
                                        SCL,
                                        SigmaL_A,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *H00_e.offset(iside as isize),
                                        *H01_e.offset(iside as isize),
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
                                        HCR,
                                        SCR,
                                        SigmaR_A,
                                    );
                                    TRAN_Calc_CentGreen(
                                        w, NUM_c, SigmaL_A, SigmaR_A, HCC, SCC, GC_A,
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
                                    if SpinP_switch == 3 as ::core::ffi::c_int {
                                        'port_c_scope_27614: {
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
    'port_c_scope_27297: {
        k = 0 as ::core::ffi::c_int;
        while k <= 1 as ::core::ffi::c_int {
            'port_c_scope_27414: {
                'port_c_scope_27415: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_27419: {
                            'port_c_scope_27420: {
                                Miw = 0 as ::core::ffi::c_int;
                                while Miw < Miwmax {
                                    'port_c_scope_27424: {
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
                                            'port_c_scope_27469: {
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
    'port_c_scope_27308: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_27320: {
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
    mut H00_e: *mut *mut dcomplex,
    mut S00_e: *mut *mut dcomplex,
    mut H01_e: *mut *mut dcomplex,
    mut S01_e: *mut *mut dcomplex,
    mut HCC: *mut dcomplex,
    mut HCL: *mut dcomplex,
    mut HCR: *mut dcomplex,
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
    'port_c_scope_26103: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_26917: {
                let fresh22 = &raw mut *iwIdx.offset(i as isize);
                *fresh22 = malloc(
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
    'port_c_scope_26105: {
        k = 0 as ::core::ffi::c_int;
        while k <= 1 as ::core::ffi::c_int {
            my_current[k as usize] = 0.0f64;
            k += 1;
        }
    }
    'port_c_scope_26106: {
        Miw = 0 as ::core::ffi::c_int;
        while Miw < Miwmax {
            'port_c_scope_26300: {
                iw = *(*iwIdx.offset(myid as isize)).offset(Miw as isize);
                if iw >= 0 as ::core::ffi::c_int {
                    'port_c_scope_26304: {
                        w.r = CGlobals::Tran_current_lower_bound
                            + iw as ::core::ffi::c_double * CGlobals::Tran_current_energy_step;
                        w.i = CGlobals::Tran_current_im_energy;
                        iside = 0 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            *NUM_e.offset(iside as isize),
                            *H00_e.offset(iside as isize),
                            *H01_e.offset(iside as isize),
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
                            HCL,
                            SCL,
                            SigmaL_R,
                        );
                        iside = 1 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            *NUM_e.offset(iside as isize),
                            *H00_e.offset(iside as isize),
                            *H01_e.offset(iside as isize),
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
                            HCR,
                            SCR,
                            SigmaR_R,
                        );
                        TRAN_Calc_CentGreen(w, NUM_c, SigmaL_R, SigmaR_R, HCC, SCC, GC_R);
                        w.i = -w.i;
                        iside = 0 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            *NUM_e.offset(iside as isize),
                            *H00_e.offset(iside as isize),
                            *H01_e.offset(iside as isize),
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
                            HCL,
                            SCL,
                            SigmaL_A,
                        );
                        iside = 1 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            *NUM_e.offset(iside as isize),
                            *H00_e.offset(iside as isize),
                            *H01_e.offset(iside as isize),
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
                            HCR,
                            SCR,
                            SigmaR_A,
                        );
                        TRAN_Calc_CentGreen(w, NUM_c, SigmaL_A, SigmaR_A, HCC, SCC, GC_A);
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
                        xL = (w.r - *ChemP_e.offset(0 as ::core::ffi::c_int as isize)) * Beta;
                        fL = 1.0f64 / (1.0f64 + exp(xL));
                        xR = (w.r - *ChemP_e.offset(1 as ::core::ffi::c_int as isize)) * Beta;
                        fR = 1.0f64 / (1.0f64 + exp(xR));
                        my_current[0 as ::core::ffi::c_int as usize] -=
                            (fL - fR) * value.r * CGlobals::Tran_current_energy_step
                                / (2.0f64 * PI);
                        my_current[1 as ::core::ffi::c_int as usize] -=
                            (fL - fR) * value.r * CGlobals::Tran_current_energy_step
                                / (2.0f64 * PI);
                        if CGlobals::TRAN_CurrentDensity == 1 as ::core::ffi::c_int {
                            TRAN_Calc_CurrentDensity_NC(
                                NUM_c,
                                GC_R,
                                SigmaL_R,
                                SigmaR_R,
                                CGlobals::VCC,
                                Sinv,
                                &raw mut kvec as *mut ::core::ffi::c_double,
                                fL,
                                fR,
                                CGlobals::Tran_current_energy_step,
                                CGlobals::JLocSym,
                                CGlobals::JLocASym,
                                CGlobals::RhoNL,
                                CGlobals::Jmat,
                            );
                        }
                    }
                }
            }
            Miw += 1;
        }
    }
    'port_c_scope_26107: {
        k = 0 as ::core::ffi::c_int;
        while k <= 1 as ::core::ffi::c_int {
            'port_c_scope_26224: {
                if 2 as ::core::ffi::c_int <= numprocs {
                    'port_c_scope_26236: {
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
                    'port_c_scope_26237: {
                        *current.offset(k as isize) = my_current[k as usize];
                    }
                }
                *current.offset(k as isize) *= 0.0066236178f64;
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
    'port_c_scope_26118: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_26130: {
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
        'port_c_scope_25759: {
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
        'port_c_scope_25713: {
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
        b"# iw w.real(au) w.imag(au) w.real(eV) w.imag(eV) trans.real trans.imag\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_25188: {
        iw = 0 as ::core::ffi::c_int;
        while iw < tran_transmission_energydiv {
            'port_c_scope_25199: {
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
                    b"%3d % 9.6e % 9.6e % 9.6e % 9.6e % 9.6e % 9.6e\n\0" as *const u8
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
        'port_c_scope_25016: {
            return;
        }
    }
    printf(
        b"  %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        fname,
    );
    fp = fopen(fname, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_24975: {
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
    'port_c_scope_24302: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < TRAN_TKspace_grid2 {
            'port_c_scope_24914: {
                'port_c_scope_24915: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < TRAN_TKspace_grid3 {
                        'port_c_scope_24919: {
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
        b"# average current (ampere)=% 9.6e \n\0" as *const u8 as *const ::core::ffi::c_char,
        crt0,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"# i2 i3 k2 k3  current (ampere) \n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_24354: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < TRAN_TKspace_grid2 {
            'port_c_scope_24373: {
                k2 = -0.5f64
                    + (2.0f64 * i2 as ::core::ffi::c_double + 1.0f64)
                        / (2.0f64 * TRAN_TKspace_grid2 as ::core::ffi::c_double);
                'port_c_scope_24375: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < TRAN_TKspace_grid3 {
                        'port_c_scope_24379: {
                            k3 = -0.5f64
                                + (2.0f64 * i3 as ::core::ffi::c_double + 1.0f64)
                                    / (2.0f64 * TRAN_TKspace_grid3 as ::core::ffi::c_double);
                            fprintf(
                                fp,
                                b"%3d %3d %8.4f %8.4f % 9.6e \n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i2,
                                i3,
                                k2,
                                k3,
                                *(*(*current.offset(i2 as isize)).offset(i3 as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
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
    'port_c_scope_23159: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < TRAN_TKspace_grid2 {
            'port_c_scope_24081: {
                let fresh20 = &raw mut *conductance.offset(i2 as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(TRAN_TKspace_grid3 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_24083: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < TRAN_TKspace_grid3 {
                        'port_c_scope_24087: {
                            let fresh21 =
                                &raw mut *(*conductance.offset(i2 as isize)).offset(i3 as isize);
                            *fresh21 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_24089: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < 2 as ::core::ffi::c_int {
                                    'port_c_scope_24093: {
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
    'port_c_scope_23162: {
        iw = 0 as ::core::ffi::c_int;
        while iw < tran_transmission_energydiv {
            'port_c_scope_23939: {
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
                    'port_c_scope_23944: {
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
    'port_c_scope_23165: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= 1 as ::core::ffi::c_int {
            'port_c_scope_23735: {
                'port_c_scope_23736: {
                    k = 0 as ::core::ffi::c_int;
                    while k < T_knum {
                        'port_c_scope_23740: {
                            ID = *T_k_ID.offset(k as isize);
                            k2 = *T_KGrids2.offset(k as isize);
                            k3 = *T_KGrids3.offset(k as isize);
                            i2 = *T_IGrids2.offset(k as isize);
                            i3 = *T_IGrids3.offset(k as isize);
                            if myid == ID {
                                'port_c_scope_23778: {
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
                        }
                        k += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_23166: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= 1 as ::core::ffi::c_int {
            'port_c_scope_23647: {
                cond[spin as usize] = 0.0f64;
                'port_c_scope_23649: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < TRAN_TKspace_grid2 {
                        'port_c_scope_23675: {
                            'port_c_scope_23676: {
                                i3 = 0 as ::core::ffi::c_int;
                                while i3 < TRAN_TKspace_grid3 {
                                    'port_c_scope_23680: {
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
    if myid == Host_ID {
        'port_c_scope_23231: {
            fp = fopen(fname, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if fp.is_null() {
                'port_c_scope_23603: {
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
                b"# average conductance (G0)=% 9.6e \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                cond[0 as ::core::ffi::c_int as usize],
            );
            fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp,
                b"# i2 i3 k2 k3  conductance (G0)\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(fp, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_23255: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < TRAN_TKspace_grid2 {
                    'port_c_scope_23266: {
                        k2 = -0.5f64
                            + (2.0f64 * i2 as ::core::ffi::c_double + 1.0f64)
                                / (2.0f64 * TRAN_TKspace_grid2 as ::core::ffi::c_double);
                        'port_c_scope_23268: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < TRAN_TKspace_grid3 {
                                'port_c_scope_23272: {
                                    k3 = -0.5f64
                                        + (2.0f64 * i3 as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64
                                                * TRAN_TKspace_grid3 as ::core::ffi::c_double);
                                    fprintf(
                                        fp,
                                        b"%3d %3d %8.4f %8.4f % 9.6e \n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i2,
                                        i3,
                                        k2,
                                        k3,
                                        *(*(*conductance.offset(i2 as isize)).offset(i3 as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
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
    'port_c_scope_23168: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < TRAN_TKspace_grid2 {
            'port_c_scope_23180: {
                'port_c_scope_23181: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < TRAN_TKspace_grid3 {
                        'port_c_scope_23197: {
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
        'port_c_scope_32242: {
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
        b"NEGF.tran.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    *TRAN_TKspace_grid2 = i_vec[0 as ::core::ffi::c_int as usize];
    *TRAN_TKspace_grid3 = i_vec[1 as ::core::ffi::c_int as usize];
    if *TRAN_TKspace_grid2 <= 0 as ::core::ffi::c_int {
        'port_c_scope_32071: {
            printf(
                b"NEGF.tran.Kgrid should be over 1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    }
    if *TRAN_TKspace_grid3 <= 0 as ::core::ffi::c_int {
        'port_c_scope_32049: {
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
        'port_c_scope_31812: {
            i = 0 as ::core::ffi::c_int;
            let fresh24 = i;
            i = i + 1;
            r_vec[fresh24 as usize] = -10.0f64;
            let fresh25 = i;
            i = i + 1;
            r_vec[fresh25 as usize] = 10.0f64;
            let fresh26 = i;
            i = i + 1;
            r_vec[fresh26 as usize] = 1.0e-3f64;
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
            'port_c_scope_31838: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < *TRAN_TKspace_grid2 {
                    'port_c_scope_31842: {
                        let fresh27 = &raw mut *(*tran_transmission).offset(i2 as isize);
                        *fresh27 = malloc(
                            (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                .wrapping_mul(*TRAN_TKspace_grid3 as size_t),
                        ) as *mut *mut *mut dcomplex;
                        'port_c_scope_31844: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < *TRAN_TKspace_grid3 {
                                'port_c_scope_31848: {
                                    let fresh28 = &raw mut *(*(*tran_transmission)
                                        .offset(i2 as isize))
                                    .offset(i3 as isize);
                                    *fresh28 = malloc(
                                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                            .wrapping_mul(3 as size_t),
                                    )
                                        as *mut *mut dcomplex;
                                    'port_c_scope_31850: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 3 as ::core::ffi::c_int {
                                            'port_c_scope_31854: {
                                                let fresh29 = &raw mut *(*(*(*tran_transmission)
                                                    .offset(i2 as isize))
                                                .offset(i3 as isize))
                                                .offset(i as isize);
                                                *fresh29 = malloc(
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
        'port_c_scope_31813: {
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
        'port_c_scope_31652: {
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
                'port_c_scope_31661: {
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
        'port_c_scope_31611: {
            CGlobals::Order_Lead_Side[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Order_Lead_Side[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_31612: {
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
        'port_c_scope_31583: {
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
        'port_c_scope_31423: {
            f0 = 1.0f64 / (1.0f64 + exp((x - *ChemP_e.offset(side0 as isize)) * Beta));
            f1 = 1.0f64 / (1.0f64 + exp((x - *ChemP_e.offset(side1 as isize)) * Beta));
            if fabs(f1 - f0) < CGlobals::Tran_current_cutoff {
                'port_c_scope_31442: {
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
        'port_c_scope_31339: {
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
        'port_c_scope_30783: {
            input_int(
                b"NEGF.Channel.Nkpoint\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::TRAN_Channel_Nkpoint,
                1 as ::core::ffi::c_int,
            );
            if CGlobals::TRAN_Channel_Nkpoint < 1 as ::core::ffi::c_int {
                'port_c_scope_31300: {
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
            'port_c_scope_30787: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_31264: {
                        let fresh30 = &raw mut *CGlobals::TRAN_Channel_kpoint.offset(i as isize);
                        *fresh30 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            fp = input_find(b"<NEGF.Channel.kpoint\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_31100: {
                    'port_c_scope_31148: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::TRAN_Channel_Nkpoint - 1 as ::core::ffi::c_int {
                            'port_c_scope_31202: {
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
                        'port_c_scope_31152: {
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
                'port_c_scope_31103: {
                    *(*CGlobals::TRAN_Channel_kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                    *(*CGlobals::TRAN_Channel_kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
                }
            } else if CGlobals::TRAN_Channel_Nkpoint > 1 as ::core::ffi::c_int {
                'port_c_scope_31106: {
                    printf(
                        b"NEGF.Channel.Nkpoint > 1 and NEGF.Channel.kpoint is NOT found \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(1 as ::core::ffi::c_int);
                }
            }
            if myid == Host_ID {
                'port_c_scope_31057: {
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
                'port_c_scope_31029: {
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
                'port_c_scope_30881: {
                    'port_c_scope_30916: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::TRAN_Channel_Nenergy - 1 as ::core::ffi::c_int {
                            'port_c_scope_30962: {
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
                        'port_c_scope_30920: {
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
                'port_c_scope_30884: {
                    *CGlobals::TRAN_Channel_energy.offset(0 as ::core::ffi::c_int as isize) =
                        0.0f64;
                }
            } else if CGlobals::TRAN_Channel_Nenergy > 1 as ::core::ffi::c_int {
                'port_c_scope_30887: {
                    printf(
                        b"NEGF.Channel.Nenergy > 1 and NEGF.Channel.energy is NOT found \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(1 as ::core::ffi::c_int);
                }
            }
            'port_c_scope_30794: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TRAN_Channel_Nenergy {
                    'port_c_scope_30842: {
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
                10 as ::core::ffi::c_int,
            );
            if myid == Host_ID {
                printf(
                    b"  TRAN_Channel_Num %d \n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::TRAN_Channel_Num,
                );
            }
            if CGlobals::TRAN_Channel_Num < 0 as ::core::ffi::c_int {
                'port_c_scope_30799: {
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
        'port_c_scope_30740: {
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
        'port_c_scope_30672: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"Parameters for the calculation of the current\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  lower bound:    %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                x0 * eV2Hartree,
            );
            printf(
                b"  upper bound:    %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                x1 * eV2Hartree,
            );
            printf(
                b"  energy step:    %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Tran_current_energy_step * eV2Hartree,
            );
            printf(
                b"  imginary energy %15.12f (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Tran_current_im_energy * eV2Hartree,
            );
            printf(
                b"  number of steps: %3d     \n\0" as *const u8 as *const ::core::ffi::c_char,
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
) {
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut r_vec1: [::core::ffi::c_double; 20] = [0.; 20];
    if input_open(file) == 0 as ::core::ffi::c_int {
        'port_c_scope_39311: {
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
        'port_c_scope_39193: {
            printf(
                b"The sum of coefficients for the interpolation should be unity.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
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
    'port_c_scope_10260: {
        i = 1 as ::core::ffi::c_int;
        while i <= anum {
            'port_c_scope_10274: {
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
    mut iHNL_e: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut SpeciesNum_e: *mut ::core::ffi::c_int,
    mut WhatSpecies_e: *mut *mut ::core::ffi::c_int,
    mut Spe_Total_CNO_e: *mut *mut ::core::ffi::c_int,
    mut FNAN_e: *mut *mut ::core::ffi::c_int,
    mut natn_e: *mut *mut *mut ::core::ffi::c_int,
    mut ncn_e: *mut *mut *mut ::core::ffi::c_int,
    mut atv_ijk_e: *mut *mut *mut ::core::ffi::c_int,
    mut S00_e: *mut *mut dcomplex,
    mut S01_e: *mut *mut dcomplex,
    mut H00_e: *mut *mut dcomplex,
    mut H01_e: *mut *mut dcomplex,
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
    let mut a00: ::core::ffi::c_double = 0.;
    let mut a11: ::core::ffi::c_double = 0.;
    let mut a01r: ::core::ffi::c_double = 0.;
    let mut a01i: ::core::ffi::c_double = 0.;
    let mut b00: ::core::ffi::c_double = 0.;
    let mut b11: ::core::ffi::c_double = 0.;
    let mut b01: ::core::ffi::c_double = 0.;
    let mut NUM0: ::core::ffi::c_int = 0;
    let mut msg: [::core::ffi::c_char; 100] = [0; 100];
    SpinP_switch_e[0 as ::core::ffi::c_int as usize] = SpinP_switch;
    SpinP_switch_e[1 as ::core::ffi::c_int as usize] = SpinP_switch;
    if strcasecmp(
        position,
        b"left\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_21363: {
            direction = -(1 as ::core::ffi::c_int);
            iside = 0 as ::core::ffi::c_int;
        }
    } else if strcasecmp(
        position,
        b"right\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_21366: {
            direction = 1 as ::core::ffi::c_int;
            iside = 1 as ::core::ffi::c_int;
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((*atomnum_e.offset(iside as isize) + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    MTRAN_Set_MP(
        1 as ::core::ffi::c_int,
        *atomnum_e.offset(iside as isize),
        *WhatSpecies_e.offset(iside as isize),
        *Spe_Total_CNO_e.offset(iside as isize),
        &raw mut NUM,
        MP,
    );
    NUM0 = NUM;
    NUM = 2 as ::core::ffi::c_int * NUM;
    n2 = NUM;
    'port_c_scope_18553: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 * n2 {
            'port_c_scope_21240: {
                (*(*S00_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*S00_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
                (*(*S01_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*S01_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_18554: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 * n2 {
            'port_c_scope_21172: {
                (*(*H00_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*H00_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
                (*(*H01_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*H01_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_18555: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= *atomnum_e.offset(iside as isize) {
            'port_c_scope_18804: {
                wanA = *(*WhatSpecies_e.offset(iside as isize)).offset(GA_AN as isize);
                tnoA = *(*Spe_Total_CNO_e.offset(iside as isize)).offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_18808: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *(*FNAN_e.offset(iside as isize)).offset(GA_AN as isize) {
                        'port_c_scope_18812: {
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
                                'port_c_scope_19903: {
                                    'port_c_scope_19904: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_19908: {
                                                'port_c_scope_19909: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_19913: {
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
                                                            (*(*S00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i + NUM0)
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
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i + NUM0)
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
                                                            a00 = *(*(*(*(*(*H_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a11 = *(*(*(*(*(*H_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a01r = *(*(*(*(*(*H_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a01i = *(*(*(*(*(*H_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b00 = *(*(*(*(*(*iHNL_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b11 = *(*(*(*(*(*iHNL_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b01 = *(*(*(*(*(*iHNL_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            (*(*H00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .r += co * a00 - si * b00;
                                                            (*(*H00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .i += co * b00 + si * a00;
                                                            (*(*H00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .r += co * a01r - si * (a01i + b01);
                                                            (*(*H00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .i += si * a01r + co * (a01i + b01);
                                                            (*(*H00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i + NUM0)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .r += co * a11 - si * b11;
                                                            (*(*H00_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i + NUM0)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .i += co * b11 + si * a11;
                                                            if tran_bias_apply
                                                                == 1 as ::core::ffi::c_int
                                                                && CGlobals::periodic_flag
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_19933: {
                                                                    (*(*H00_e.offset(iside as isize))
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
                                                                    (*(*H00_e.offset(iside as isize))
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
                                                                    (*(*H00_e.offset(iside as isize))
                                                                        .offset(
                                                                            ((Bnum + j + NUM0 - 1 as ::core::ffi::c_int) * NUM
                                                                                + (Anum + i + NUM0) - 1 as ::core::ffi::c_int) as isize,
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
                                                                    (*(*H00_e.offset(iside as isize))
                                                                        .offset(
                                                                            ((Bnum + j + NUM0 - 1 as ::core::ffi::c_int) * NUM
                                                                                + (Anum + i + NUM0) - 1 as ::core::ffi::c_int) as isize,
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
                                'port_c_scope_18827: {
                                    'port_c_scope_18828: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_18832: {
                                                'port_c_scope_18833: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_18837: {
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
                                                            (*(*S01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i + NUM0)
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
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i + NUM0)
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
                                                            a00 = *(*(*(*(*(*H_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a11 = *(*(*(*(*(*H_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a01r = *(*(*(*(*(*H_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a01i = *(*(*(*(*(*H_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b00 = *(*(*(*(*(*iHNL_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b11 = *(*(*(*(*(*iHNL_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b01 = *(*(*(*(*(*iHNL_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            (*(*H01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .r += co * a00 - si * b00;
                                                            (*(*H01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .i += co * b00 + si * a00;
                                                            (*(*H01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .r += co * a01r - si * (a01i + b01);
                                                            (*(*H01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .i += si * a01r + co * (a01i + b01);
                                                            (*(*H01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i + NUM0)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .r += co * a11 - si * b11;
                                                            (*(*H01_e.offset(iside as isize))
                                                                .offset(
                                                                    ((Bnum + j + NUM0
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * NUM
                                                                        + (Anum + i + NUM0)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .i += co * b11 + si * a11;
                                                            if tran_bias_apply
                                                                == 1 as ::core::ffi::c_int
                                                                && CGlobals::periodic_flag
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_18857: {
                                                                    (*(*H01_e.offset(iside as isize))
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
                                                                    (*(*H01_e.offset(iside as isize))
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
                                                                    (*(*H01_e.offset(iside as isize))
                                                                        .offset(
                                                                            ((Bnum + j + NUM0 - 1 as ::core::ffi::c_int) * NUM
                                                                                + (Anum + i + NUM0) - 1 as ::core::ffi::c_int) as isize,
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
                                                                    (*(*H01_e.offset(iside as isize))
                                                                        .offset(
                                                                            ((Bnum + j + NUM0 - 1 as ::core::ffi::c_int) * NUM
                                                                                + (Anum + i + NUM0) - 1 as ::core::ffi::c_int) as isize,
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
    'port_c_scope_18556: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM0 {
            'port_c_scope_18568: {
                'port_c_scope_18569: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM0 {
                        'port_c_scope_18573: {
                            (*(*H00_e.offset(iside as isize)).offset(
                                ((j - 1 as ::core::ffi::c_int) * NUM + i + NUM0
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*(*H00_e.offset(iside as isize)).offset(
                                ((i + NUM0 - 1 as ::core::ffi::c_int) * NUM + j
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*(*H00_e.offset(iside as isize)).offset(
                                ((j - 1 as ::core::ffi::c_int) * NUM + i + NUM0
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = -(*(*H00_e.offset(iside as isize)).offset(
                                ((i + NUM0 - 1 as ::core::ffi::c_int) * NUM + j
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                            (*(*H01_e.offset(iside as isize)).offset(
                                ((j - 1 as ::core::ffi::c_int) * NUM + i + NUM0
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*(*H01_e.offset(iside as isize)).offset(
                                ((i + NUM0 - 1 as ::core::ffi::c_int) * NUM + j
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*(*H01_e.offset(iside as isize)).offset(
                                ((j - 1 as ::core::ffi::c_int) * NUM + i + NUM0
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = -(*(*H01_e.offset(iside as isize)).offset(
                                ((i + NUM0 - 1 as ::core::ffi::c_int) * NUM + j
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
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
    mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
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
    let mut nc0: ::core::ffi::c_int = 0;
    let mut nc: ::core::ffi::c_int = 0;
    let mut na0: ::core::ffi::c_int = 0;
    let mut na: ::core::ffi::c_int = 0;
    let mut nb0: ::core::ffi::c_int = 0;
    let mut nb: ::core::ffi::c_int = 0;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    MTRAN_Set_MP(
        1 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut i,
        MP,
    );
    nc0 = i;
    nc = 2 as ::core::ffi::c_int * i;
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
    na0 = i;
    na = 2 as ::core::ffi::c_int * i;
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
    nb0 = i;
    nb = 2 as ::core::ffi::c_int * i;
    'port_c_scope_10594: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_18259: {
                (*CGlobals::SCC.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCC.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_10595: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(0 as ::core::ffi::c_int as isize) {
            'port_c_scope_18223: {
                (*CGlobals::SCL.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCL.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_10596: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(1 as ::core::ffi::c_int as isize) {
            'port_c_scope_18187: {
                (*CGlobals::SCR.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCR.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_10597: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_18136: {
                (*CGlobals::HCC.offset(i as isize)).r = 0.0f64;
                (*CGlobals::HCC.offset(i as isize)).i = 0.0f64;
                (*CGlobals::VCC.offset(i as isize)).r = 0.0f64;
                (*CGlobals::VCC.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_10598: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(0 as ::core::ffi::c_int as isize) {
            'port_c_scope_18100: {
                (*CGlobals::HCL.offset(i as isize)).r = 0.0f64;
                (*CGlobals::HCL.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_10599: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(1 as ::core::ffi::c_int as isize) {
            'port_c_scope_18063: {
                (*CGlobals::HCR.offset(i as isize)).r = 0.0f64;
                (*CGlobals::HCR.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    if job & 1 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        'port_c_scope_16591: {
            let mut MA_AN: ::core::ffi::c_int = 0;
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
            let mut q: ::core::ffi::c_int = 0;
            let mut AN: ::core::ffi::c_int = 0;
            let mut Rn: ::core::ffi::c_int = 0;
            let mut kRn: ::core::ffi::c_double = 0.;
            let mut si: ::core::ffi::c_double = 0.;
            let mut co: ::core::ffi::c_double = 0.;
            let mut tmp: ::core::ffi::c_double = 0.;
            let mut s0: ::core::ffi::c_double = 0.;
            let mut h0: ::core::ffi::c_double = 0.;
            let mut a00: ::core::ffi::c_double = 0.;
            let mut a11: ::core::ffi::c_double = 0.;
            let mut a01r: ::core::ffi::c_double = 0.;
            let mut a01i: ::core::ffi::c_double = 0.;
            let mut b00: ::core::ffi::c_double = 0.;
            let mut b11: ::core::ffi::c_double = 0.;
            let mut b01: ::core::ffi::c_double = 0.;
            'port_c_scope_16599: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= atomnum {
                    'port_c_scope_16805: {
                        wanA = *WhatSpecies.offset(GA_AN as isize);
                        tnoA = *Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_16809: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *FNAN.offset(GA_AN as isize) {
                                'port_c_scope_16813: {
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
                                    kRn = k2 * l2 as ::core::ffi::c_double
                                        + k3 * l3 as ::core::ffi::c_double;
                                    si = sin(2.0f64 * PI * kRn);
                                    co = cos(2.0f64 * PI * kRn);
                                    'port_c_scope_16825: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_16829: {
                                                'port_c_scope_16830: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_16834: {
                                                            if l1 == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_16837: {
                                                                    (*CGlobals::SCC
                                                                        .offset(
                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * nc + (Anum + i)
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r
                                                                        += co
                                                                            * *(*(*(*(*OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                    (*CGlobals::SCC
                                                                        .offset(
                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * nc + (Anum + i)
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i
                                                                        += si
                                                                            * *(*(*(*(*OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                    (*CGlobals::SCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r
                                                                        += co
                                                                            * *(*(*(*(*OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                    (*CGlobals::SCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i
                                                                        += si
                                                                            * *(*(*(*(*OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                    a00 = *(*(*(*(*H.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    a11 = *(*(*(*(*H.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    a01r = *(*(*(*(*H.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    a01i = *(*(*(*(*H.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    b00 = *(*(*(*(*iHNL.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    b11 = *(*(*(*(*iHNL.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    b01 = *(*(*(*(*iHNL.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    (*CGlobals::HCC
                                                                        .offset(
                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * nc + (Anum + i)
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r += co * a00 - si * b00;
                                                                    (*CGlobals::HCC
                                                                        .offset(
                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * nc + (Anum + i)
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i += co * b00 + si * a00;
                                                                    (*CGlobals::HCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r += co * a01r - si * (a01i + b01);
                                                                    (*CGlobals::HCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i += si * a01r + co * (a01i + b01);
                                                                    (*CGlobals::HCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r += co * a11 - si * b11;
                                                                    (*CGlobals::HCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i += co * b11 + si * a11;
                                                                    a00 = *(*(*(*(*H.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        - *(*(*(*(*CGlobals::H0.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(GA_AN as isize))
                                                                        .offset(LB_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                    a11 = *(*(*(*(*H.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        - *(*(*(*(*CGlobals::H0.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(GA_AN as isize))
                                                                        .offset(LB_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                    (*CGlobals::VCC
                                                                        .offset(
                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * nc + (Anum + i)
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r += co * a00 - si * b00;
                                                                    (*CGlobals::VCC
                                                                        .offset(
                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * nc + (Anum + i)
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i += co * b00 + si * a00;
                                                                    (*CGlobals::VCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r += co * a01r - si * (a01i + b01);
                                                                    (*CGlobals::VCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i += si * a01r + co * (a01i + b01);
                                                                    (*CGlobals::VCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r += co * a11 - si * b11;
                                                                    (*CGlobals::VCC
                                                                        .offset(
                                                                            ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i += co * b11 + si * a11;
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
            'port_c_scope_16600: {
                i = 1 as ::core::ffi::c_int;
                while i <= nc0 {
                    'port_c_scope_16604: {
                        'port_c_scope_16605: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= nc0 {
                                'port_c_scope_16609: {
                                    (*CGlobals::HCC.offset(
                                        ((j - 1 as ::core::ffi::c_int) * nc + i + nc0
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*CGlobals::HCC.offset(
                                        ((i + nc0 - 1 as ::core::ffi::c_int) * nc + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                                    (*CGlobals::HCC.offset(
                                        ((j - 1 as ::core::ffi::c_int) * nc + i + nc0
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = -(*CGlobals::HCC.offset(
                                        ((i + nc0 - 1 as ::core::ffi::c_int) * nc + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                                    (*CGlobals::VCC.offset(
                                        ((j - 1 as ::core::ffi::c_int) * nc + i + nc0
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*CGlobals::VCC.offset(
                                        ((i + nc0 - 1 as ::core::ffi::c_int) * nc + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                                    (*CGlobals::VCC.offset(
                                        ((j - 1 as ::core::ffi::c_int) * nc + i + nc0
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = -(*CGlobals::VCC.offset(
                                        ((i + nc0 - 1 as ::core::ffi::c_int) * nc + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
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
    }
    if job & 2 as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
        'port_c_scope_10632: {
            'port_c_scope_10633: {
                let mut MA_AN: ::core::ffi::c_int = 0;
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
                'port_c_scope_14599: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= atomnum {
                        'port_c_scope_14603: {
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_14607: {
                                GB_AN = 1 as ::core::ffi::c_int;
                                while GB_AN <= atomnum {
                                    'port_c_scope_14611: {
                                        if *TRAN_region.offset(GA_AN as isize)
                                            == 12 as ::core::ffi::c_int
                                            && *TRAN_region.offset(GB_AN as isize)
                                                == 12 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_14614: {
                                                GA_AN_e = *TRAN_Original_Id.offset(GA_AN as isize);
                                                Anum_e =
                                                    *MP_e[iside as usize].offset(GA_AN_e as isize);
                                                wanB = *WhatSpecies.offset(GB_AN as isize);
                                                tnoB = *Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                GB_AN_e = *TRAN_Original_Id.offset(GB_AN as isize);
                                                Bnum_e =
                                                    *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                'port_c_scope_14622: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_14626: {
                                                            'port_c_scope_14627: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_14631: {
                                                                        (*CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                        + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                        + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                        + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                        + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                        + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                        + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                        + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                        + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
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
            'port_c_scope_10634: {
                let mut MA_AN: ::core::ffi::c_int = 0;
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
                'port_c_scope_12602: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= atomnum {
                        'port_c_scope_12606: {
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_12610: {
                                GB_AN = 1 as ::core::ffi::c_int;
                                while GB_AN <= atomnum {
                                    'port_c_scope_12614: {
                                        if *TRAN_region.offset(GA_AN as isize)
                                            == 13 as ::core::ffi::c_int
                                            && *TRAN_region.offset(GB_AN as isize)
                                                == 13 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12617: {
                                                GA_AN_e = *TRAN_Original_Id.offset(GA_AN as isize);
                                                Anum_e =
                                                    *MP_e[iside as usize].offset(GA_AN_e as isize);
                                                wanB = *WhatSpecies.offset(GB_AN as isize);
                                                tnoB = *Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                GB_AN_e = *TRAN_Original_Id.offset(GB_AN as isize);
                                                Bnum_e =
                                                    *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                'port_c_scope_12625: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_12629: {
                                                            'port_c_scope_12630: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_12634: {
                                                                        (*CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                        + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                        + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                        + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                        + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::SCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::S00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                        + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                        + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                        + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i;
                                                                        (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::VCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            + (*CGlobals::H00_e[iside as usize]
                                                                                .offset(
                                                                                    ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                        + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                            - (*CGlobals::HCC
                                                                                .offset(
                                                                                    ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                        + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCC
                                                                            .offset(
                                                                                ((Bnum + j + nc0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H00_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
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
            'port_c_scope_10635: {
                let mut iside: ::core::ffi::c_int = 0;
                let mut MA_AN: ::core::ffi::c_int = 0;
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
                'port_c_scope_11622: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= atomnum {
                        'port_c_scope_11626: {
                            if *TRAN_region.offset(GA_AN as isize) % 10 as ::core::ffi::c_int
                                == 2 as ::core::ffi::c_int
                                || *TRAN_region.offset(GA_AN as isize) == 6 as ::core::ffi::c_int
                            {
                                'port_c_scope_11629: {
                                    wanA = *WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    GA_AN_e = *TRAN_Original_Id.offset(GA_AN as isize);
                                    Anum_e = *MP_e[iside as usize].offset(GA_AN_e as isize);
                                    'port_c_scope_11635: {
                                        GB_AN_e = 1 as ::core::ffi::c_int;
                                        while GB_AN_e <= *atomnum_e.offset(iside as isize) {
                                            'port_c_scope_11639: {
                                                wanB_e = *(*WhatSpecies_e.offset(iside as isize))
                                                    .offset(GB_AN_e as isize);
                                                tnoB_e = *(*Spe_Total_CNO_e.offset(iside as isize))
                                                    .offset(wanB_e as isize);
                                                Bnum_e =
                                                    *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                'port_c_scope_11643: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_11647: {
                                                            'port_c_scope_11648: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB_e {
                                                                    'port_c_scope_11652: {
                                                                        (*CGlobals::SCL
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::SCL
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCL
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCL
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCL
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCL
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::SCL
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::SCL
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCL
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCL
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCL
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCL
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + na0 - 1 as ::core::ffi::c_int) * na
                                                                                    + (Anum_e + i + na0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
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
            'port_c_scope_10636: {
                let mut iside: ::core::ffi::c_int = 0;
                let mut MA_AN: ::core::ffi::c_int = 0;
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
                'port_c_scope_10642: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= atomnum {
                        'port_c_scope_10646: {
                            if *TRAN_region.offset(GA_AN as isize) % 10 as ::core::ffi::c_int
                                == 3 as ::core::ffi::c_int
                                || *TRAN_region.offset(GA_AN as isize) == 6 as ::core::ffi::c_int
                            {
                                'port_c_scope_10649: {
                                    wanA = *WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    GA_AN_e = *TRAN_Original_Id.offset(GA_AN as isize);
                                    Anum_e = *MP_e[iside as usize].offset(GA_AN_e as isize);
                                    'port_c_scope_10655: {
                                        GB_AN_e = 1 as ::core::ffi::c_int;
                                        while GB_AN_e <= *atomnum_e.offset(iside as isize) {
                                            'port_c_scope_10659: {
                                                wanB_e = *(*WhatSpecies_e.offset(iside as isize))
                                                    .offset(GB_AN_e as isize);
                                                tnoB_e = *(*Spe_Total_CNO_e.offset(iside as isize))
                                                    .offset(wanB_e as isize);
                                                Bnum_e =
                                                    *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                'port_c_scope_10663: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_10667: {
                                                            'port_c_scope_10668: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB_e {
                                                                    'port_c_scope_10672: {
                                                                        (*CGlobals::SCR
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::SCR
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCR
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCR
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCR
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::HCR
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r;
                                                                        (*CGlobals::SCR
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::SCR
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::S01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCR
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCR
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCR
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i;
                                                                        (*CGlobals::HCR
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nc
                                                                                    + (Anum + i + nc0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i = (*CGlobals::H01_e[iside as usize]
                                                                            .offset(
                                                                                ((Bnum_e + j + nb0 - 1 as ::core::ffi::c_int) * nb
                                                                                    + (Anum_e + i + nb0) - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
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
    'port_c_scope_29872: {
        side = 0 as ::core::ffi::c_int;
        while side <= 1 as ::core::ffi::c_int {
            'port_c_scope_30235: {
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
                'port_c_scope_30238: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *NUM_e.offset(side as isize) * *NUM_e.offset(side as isize) {
                        'port_c_scope_30376: {
                            (*CGlobals::S00_e[side as usize].offset(i as isize)).r = 0.0f64;
                            (*CGlobals::S00_e[side as usize].offset(i as isize)).i = 0.0f64;
                            (*CGlobals::S01_e[side as usize].offset(i as isize)).r = 0.0f64;
                            (*CGlobals::S01_e[side as usize].offset(i as isize)).i = 0.0f64;
                        }
                        i += 1;
                    }
                }
                CGlobals::H00_e[side as usize] = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(*NUM_e.offset(side as isize) as size_t)
                        .wrapping_mul(*NUM_e.offset(side as isize) as size_t),
                ) as *mut dcomplex;
                CGlobals::H01_e[side as usize] = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(*NUM_e.offset(side as isize) as size_t)
                        .wrapping_mul(*NUM_e.offset(side as isize) as size_t),
                ) as *mut dcomplex;
                'port_c_scope_30241: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *NUM_e.offset(side as isize) * *NUM_e.offset(side as isize) {
                        'port_c_scope_30245: {
                            (*CGlobals::H00_e[side as usize].offset(i as isize)).r = 0.0f64;
                            (*CGlobals::H00_e[side as usize].offset(i as isize)).i = 0.0f64;
                            (*CGlobals::H01_e[side as usize].offset(i as isize)).r = 0.0f64;
                            (*CGlobals::H01_e[side as usize].offset(i as isize)).i = 0.0f64;
                        }
                        i += 1;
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
    'port_c_scope_29876: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_30151: {
                (*CGlobals::SCC.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCC.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_29877: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(0 as ::core::ffi::c_int as isize) {
            'port_c_scope_30115: {
                (*CGlobals::SCL.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCL.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_29878: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(1 as ::core::ffi::c_int as isize) {
            'port_c_scope_30079: {
                (*CGlobals::SCR.offset(i as isize)).r = 0.0f64;
                (*CGlobals::SCR.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    CGlobals::HCC = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    CGlobals::VCC = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    'port_c_scope_29881: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_29998: {
                (*CGlobals::HCC.offset(i as isize)).r = 0.0f64;
                (*CGlobals::HCC.offset(i as isize)).i = 0.0f64;
                (*CGlobals::VCC.offset(i as isize)).r = 0.0f64;
                (*CGlobals::VCC.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    CGlobals::HCL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    'port_c_scope_29883: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(0 as ::core::ffi::c_int as isize) {
            'port_c_scope_29944: {
                (*CGlobals::HCL.offset(i as isize)).r = 0.0f64;
                (*CGlobals::HCL.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    CGlobals::HCR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    'port_c_scope_29885: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * *NUM_e.offset(1 as ::core::ffi::c_int as isize) {
            'port_c_scope_29889: {
                (*CGlobals::HCR.offset(i as isize)).r = 0.0f64;
                (*CGlobals::HCR.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    };
}
unsafe extern "C" fn MTRAN_Free_All_NC() {
    let mut i: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    'port_c_scope_39500: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_40772: {
                free(CGlobals::S00_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::S01_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::H00_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::H01_e[iside as usize] as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    free(CGlobals::SCC as *mut ::core::ffi::c_void);
    free(CGlobals::HCC as *mut ::core::ffi::c_void);
    free(CGlobals::VCC as *mut ::core::ffi::c_void);
    free(CGlobals::SCL as *mut ::core::ffi::c_void);
    free(CGlobals::SCR as *mut ::core::ffi::c_void);
    free(CGlobals::HCL as *mut ::core::ffi::c_void);
    free(CGlobals::HCR as *mut ::core::ffi::c_void);
    if CGlobals::tran_transmission_on != 0 {
        'port_c_scope_40633: {
            'port_c_scope_40634: {
                i2 = 0 as ::core::ffi::c_int;
                while i2 < CGlobals::TRAN_TKspace_grid2 {
                    'port_c_scope_40645: {
                        'port_c_scope_40646: {
                            i3 = 0 as ::core::ffi::c_int;
                            while i3 < CGlobals::TRAN_TKspace_grid3 {
                                'port_c_scope_40662: {
                                    'port_c_scope_40663: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 3 as ::core::ffi::c_int {
                                            'port_c_scope_40683: {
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
        'port_c_scope_40590: {
            'port_c_scope_40591: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::TRAN_Channel_Nkpoint {
                    'port_c_scope_40609: {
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
    free(CGlobals::TRAN_region as *mut ::core::ffi::c_void);
    free(CGlobals::TRAN_Original_Id as *mut ::core::ffi::c_void);
    free(CGlobals::WhatSpecies as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Total_CNO as *mut ::core::ffi::c_void);
    free(CGlobals::FNAN as *mut ::core::ffi::c_void);
    'port_c_scope_39515: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_40516: {
                free(*CGlobals::natn.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::ncn.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::atv_ijk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::natn as *mut ::core::ffi::c_void);
    free(CGlobals::ncn as *mut ::core::ffi::c_void);
    free(CGlobals::atv_ijk as *mut ::core::ffi::c_void);
    'port_c_scope_39519: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_40135: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_40137: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_40185: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_40446: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_40447: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_40187: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_40251: {
                                        'port_c_scope_40252: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_40332: {
                                                    free(
                                                        *(*(*(*CGlobals::OLP.offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    free(
                                                        *(*(*(*CGlobals::H.offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    free(
                                                        *(*(*(*CGlobals::H0.offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    free(
                                                        *(*(*(*CGlobals::iHNL.offset(k as isize))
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
                                        free(
                                            *(*(*CGlobals::H.offset(k as isize))
                                                .offset(Gc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::H0.offset(k as isize))
                                                .offset(Gc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::iHNL.offset(k as isize))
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
                            free(*(*CGlobals::H.offset(k as isize)).offset(Gc_AN as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*CGlobals::H0.offset(k as isize)).offset(Gc_AN as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*CGlobals::iHNL.offset(k as isize)).offset(Gc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::OLP.offset(k as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::H.offset(k as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::H0.offset(k as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::iHNL.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::OLP as *mut ::core::ffi::c_void);
    free(CGlobals::H as *mut ::core::ffi::c_void);
    free(CGlobals::H0 as *mut ::core::ffi::c_void);
    free(CGlobals::iHNL as *mut ::core::ffi::c_void);
    'port_c_scope_39524: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_39686: {
                'port_c_scope_39687: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 4 as ::core::ffi::c_int {
                        'port_c_scope_39724: {
                            *CGlobals::FNAN_e[iside as usize]
                                .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                            'port_c_scope_39726: {
                                Gc_AN = 0 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum_e[iside as usize] {
                                    'port_c_scope_39776: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_40023: {
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_40024: {
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                Cwan = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(Gc_AN as isize);
                                                tno0 = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(Cwan as isize);
                                            }
                                        }
                                        'port_c_scope_39778: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN
                                                <= *CGlobals::FNAN_e[iside as usize]
                                                    .offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_39840: {
                                                    'port_c_scope_39841: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_39915: {
                                                                free(
                                                                    *(*(*(*CGlobals::OLP_e
                                                                        [iside as usize]
                                                                        .offset(k as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                                free(
                                                                    *(*(*(*CGlobals::H_e
                                                                        [iside as usize]
                                                                        .offset(k as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                                free(
                                                                    *(*(*(*CGlobals::iHNL_e
                                                                        [iside as usize]
                                                                        .offset(k as isize))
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
                                                        *(*(*CGlobals::OLP_e[iside as usize]
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    free(
                                                        *(*(*CGlobals::H_e[iside as usize]
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    free(
                                                        *(*(*CGlobals::iHNL_e[iside as usize]
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        free(
                                            *(*CGlobals::OLP_e[iside as usize].offset(k as isize))
                                                .offset(Gc_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*CGlobals::H_e[iside as usize].offset(k as isize))
                                                .offset(Gc_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*CGlobals::iHNL_e[iside as usize].offset(k as isize))
                                                .offset(Gc_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            free(*CGlobals::OLP_e[iside as usize].offset(k as isize)
                                as *mut ::core::ffi::c_void);
                            free(*CGlobals::H_e[iside as usize].offset(k as isize)
                                as *mut ::core::ffi::c_void);
                            free(*CGlobals::iHNL_e[iside as usize].offset(k as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        k += 1;
                    }
                }
                free(CGlobals::OLP_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::H_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::iHNL_e[iside as usize] as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    'port_c_scope_39525: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_39529: {
                free(CGlobals::WhatSpecies_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::Spe_Total_CNO_e[iside as usize] as *mut ::core::ffi::c_void);
                free(CGlobals::FNAN_e[iside as usize] as *mut ::core::ffi::c_void);
                'port_c_scope_39533: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum_e[iside as usize] {
                        'port_c_scope_39603: {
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
                'port_c_scope_39536: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                        'port_c_scope_39552: {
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
    pub(super) static mut SpinP_switch: ::core::ffi::c_int = 0;
    pub(super) static mut SpinP_switch2: ::core::ffi::c_int = 0;
    pub(super) static mut NUM_c: ::core::ffi::c_int = 0;
    pub(super) static mut NUM_e: [::core::ffi::c_int; 2] = [0; 2];
    pub(super) static mut E_Temp: ::core::ffi::c_double = 0.;
    pub(super) static mut periodic_flag: ::core::ffi::c_int = 0;
    pub(super) static mut ChemP: ::core::ffi::c_double = 0.;
    pub(super) static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double =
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
    pub(super) static mut iHNL_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2] =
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
    pub(super) static mut H00_e: [*mut dcomplex; 2] =
        [::core::ptr::null::<dcomplex>() as *mut dcomplex; 2];
    pub(super) static mut H01_e: [*mut dcomplex; 2] =
        [::core::ptr::null::<dcomplex>() as *mut dcomplex; 2];
    pub(super) static mut SCC: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut SCL: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut SCR: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut HCC: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut HCL: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut HCR: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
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
    pub(super) static mut TRAN_TKspace_grid2: ::core::ffi::c_int = 0;
    pub(super) static mut TRAN_TKspace_grid3: ::core::ffi::c_int = 0;
    pub(super) static mut current: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut Order_Lead_Side: [::core::ffi::c_int; 2] = [0; 2];
    pub(super) static mut tran_bias_apply: ::core::ffi::c_int = 0;
    pub(super) static mut tran_biasvoltage_e: [::core::ffi::c_double; 2] = [0.; 2];
    pub(super) static mut filepath: [::core::ffi::c_char; 100] = [0; 100];
    pub(super) static mut filename: [::core::ffi::c_char; 100] = [0; 100];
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
    pub(super) static mut VCC: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub(super) static mut RhoNL: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut JLocASym: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut Jmat: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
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
