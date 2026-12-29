// Original source: source/exx_interface_openmx.c.
// /*----------------------------------------------------------------------
//   exx_interface_openmx.c:
//
//   07/JAN/2010 Coded by M. Toyoda
// ----------------------------------------------------------------------*/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

    fn MPI_Allgather(
        sendbuf: *const ::core::ffi::c_void,
        sendcount: ::core::ffi::c_int,
        sendtype: MPI_Datatype,
        recvbuf: *mut ::core::ffi::c_void,
        recvcount: ::core::ffi::c_int,
        recvtype: MPI_Datatype,
        comm: MPI_Comm,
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

    fn EXX_New(
        natom: ::core::ffi::c_int,
        atom_v: *const ::core::ffi::c_double,
        atom_sp: *const ::core::ffi::c_int,
        nspec: ::core::ffi::c_int,
        spec_rc: *const ::core::ffi::c_double,
        spec_nb: *const ::core::ffi::c_int,
        pvec: *const ::core::ffi::c_double,
        w_scr: ::core::ffi::c_double,
        rc_cut: ::core::ffi::c_double,
        mode: ::core::ffi::c_int,
        cachedir: *const ::core::ffi::c_char,
    ) -> *mut EXX_t;
    fn EXX_Free(_: *mut EXX_t);
    fn EXX_natom(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_atom_rc(self_0: *const EXX_t) -> *const ::core::ffi::c_double;
    fn EXX_atom_v(self_0: *const EXX_t) -> *const ::core::ffi::c_double;
    fn EXX_atom_nb(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_pvec(self_0: *const EXX_t) -> *const ::core::ffi::c_double;
    fn EXX_w_scr(self_0: *const EXX_t) -> ::core::ffi::c_double;
    fn EXX_rc_cut(self_0: *const EXX_t) -> ::core::ffi::c_double;
    fn EXX_nbmax(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_Number_of_OP_Shells(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_Number_of_OP(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_Array_OP_Atom1(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_Array_OP_Atom2(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_Array_OP_Cell(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_Number_of_EP_Shells(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_Number_of_EP(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_Array_EP_Atom1(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_Array_EP_Atom2(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_Array_EP_Cell(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_Step1(
        exx: *mut EXX_t,
        natom: ::core::ffi::c_int,
        atom_sp: *mut ::core::ffi::c_int,
        nspec: ::core::ffi::c_int,
        spec_nb: *mut ::core::ffi::c_int,
        spec_rc: *mut ::core::ffi::c_double,
        spec_l: *mut *mut ::core::ffi::c_int,
        spec_m: *mut *mut ::core::ffi::c_int,
        spec_mul: *mut *mut ::core::ffi::c_int,
        spec_fr: *mut *mut *mut *mut ::core::ffi::c_double,
        spec_xr: *mut *mut ::core::ffi::c_double,
        spec_nmesh: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EXX_Vector_C2F(
        v_f: *mut ::core::ffi::c_double,
        v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
    );
    fn EXX_Error(
        msg: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    );
    fn EXX_Log_Open();
    fn EXX_Log_Close();
    fn EXX_Log_Print(fmt: *const ::core::ffi::c_char, ...);
    fn EXX_Index_Cell2XYZ(
        icell: ::core::ffi::c_int,
        nshell: ::core::ffi::c_int,
        c: *mut ::core::ffi::c_int,
    );
    fn EXX_Index_XYZ2Cell(
        c: *mut ::core::ffi::c_int,
        nshell: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EXX_File_ERI_Read_NRecord(exx: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_File_ERI_Read_Data_Head(
        exx: *const EXX_t,
        record: ::core::ffi::c_int,
        iop1: *mut ::core::ffi::c_int,
        iop2: *mut ::core::ffi::c_int,
        nb1: *mut ::core::ffi::c_int,
        nb2: *mut ::core::ffi::c_int,
        nb3: *mut ::core::ffi::c_int,
        nb4: *mut ::core::ffi::c_int,
        nrn: *mut ::core::ffi::c_int,
    );
    fn EXX_File_ERI_Read(
        exx: *const EXX_t,
        record: ::core::ffi::c_int,
        out_eri: *mut ::core::ffi::c_double,
        out_iRd: *mut ::core::ffi::c_int,
        in_iop1: ::core::ffi::c_int,
        in_iop2: ::core::ffi::c_int,
        in_nrn: ::core::ffi::c_int,
        in_n: ::core::ffi::c_int,
    );
    fn EXX_Step2(exx: *const EXX_t) -> ::core::ffi::c_int;
    pub fn EXX_Cluster(
        H: *mut *mut ::core::ffi::c_double,
        Ux: *mut ::core::ffi::c_double,
        exx: *mut EXX_t,
        exx_CDM: *mut *mut *mut dcomplex,
        MP: *const ::core::ffi::c_int,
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

// EXX_USE_MPI is an empty define in the original Linux MPI configuration.
pub const EXX_USE_MPI: bool = true;
pub const EXX_MIX_DM: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EXX_SYSTEM_PERIODIC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EXX_SYSTEM_CLUSTER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn EXX_on_OpenMX_Init(mut comm: MPI_Comm) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut system_type: ::core::ffi::c_int = 0;
    let mut myrank: ::core::ffi::c_int = 0;
    let mut nproc: ::core::ffi::c_int = 0;
    let mut pvec: [::core::ffi::c_double; 9] = [0.; 9];
    let mut v: [::core::ffi::c_double; 3] = [0.; 3];
    let mut natom: ::core::ffi::c_int = 0;
    let mut nspec: ::core::ffi::c_int = 0;
    let mut atom_v: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut spec_rc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut atom_sp: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut spec_nb: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut w_scr: ::core::ffi::c_double = 0.;
    let mut rc_cut: ::core::ffi::c_double = 0.;
    let mut nbmax: ::core::ffi::c_int = 0;
    let mut spec_l: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut spec_m: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut spec_n: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut spec_nmesh: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut pao_fr: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut pao_xr: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut lmax: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut nmesh: ::core::ffi::c_int = 0;
    let mut nb: ::core::ffi::c_int = 0;
    let mut nmul: ::core::ffi::c_int = 0;
    let mut nm: ::core::ffi::c_int = 0;
    let mut iep: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut exx_atm1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut exx_atm2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    CGlobals::g_exx_mpicomm = comm;
    MPI_Comm_size(CGlobals::g_exx_mpicomm, &raw mut nproc);
    MPI_Comm_rank(CGlobals::g_exx_mpicomm, &raw mut myrank);
    EXX_Log_Open();
    if EXX_USE_MPI {
        EXX_Log_Print(
            b"MPI MODE (NPROC= %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            nproc,
        );
    }
    EXX_Log_Print(
        b"  MYRANK= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        myrank,
    );
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    match CGlobals::Solver {
        2 => {
            EXX_Log_Print(b"SOLVER= CLUSTER\n\0" as *const u8 as *const ::core::ffi::c_char);
            system_type = EXX_SYSTEM_CLUSTER;
            rc_cut = 0.0f64;
            w_scr = 0.0f64;
        }
        3 => {
            EXX_Log_Print(b"SOLVER= PERIODIC\n\0" as *const u8 as *const ::core::ffi::c_char);
            system_type = EXX_SYSTEM_PERIODIC;
            rc_cut = 10.0f64 / BohrR;
            w_scr = 0.0f64;
        }
        _ => {
            EXX_Error(
                b"EXX is available for 'CLUSTER' or 'BAND' solvers.\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"exx_interface_openmx.c\0" as *const u8 as *const ::core::ffi::c_char,
                94 as ::core::ffi::c_int,
            );
        }
    }
    if CGlobals::g_exx_rc_cut > 1e-10f64 {
        'port_c_scope_11259: {
            rc_cut = CGlobals::g_exx_rc_cut;
        }
    }
    if CGlobals::g_exx_w_scr > 1e-10f64 {
        'port_c_scope_11249: {
            w_scr = CGlobals::g_exx_w_scr;
        }
    }
    if EXX_SYSTEM_PERIODIC == system_type && rc_cut < 1e-10f64 {
        'port_c_scope_11228: {
            EXX_Error(
                b"finite rc_cut is required for periodic mode.\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"exx_interface_openmx.c\0" as *const u8 as *const ::core::ffi::c_char,
                102 as ::core::ffi::c_int,
            );
        }
    }
    EXX_Log_Print(
        b"SKIPPING STEP1 = %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::g_exx_skip1,
    );
    EXX_Log_Print(
        b"SKIPPING STEP2 = %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::g_exx_skip2,
    );
    EXX_Log_Print(
        b"CACHDIR= %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::g_exx_cachedir as *mut ::core::ffi::c_char,
    );
    EXX_Log_Print(
        b"LIBERI_LMAX= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::g_exx_liberi_lmax,
    );
    EXX_Log_Print(
        b"LIBERI_NGRID= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::g_exx_liberi_ngrid,
    );
    EXX_Log_Print(
        b"LIBERI_NGL= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::g_exx_liberi_ngl,
    );
    EXX_Log_Print(
        b"OUTPUT DM= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::g_exx_switch_output_DM,
    );
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    pvec[0 as ::core::ffi::c_int as usize] =
        CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    pvec[1 as ::core::ffi::c_int as usize] =
        CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    pvec[2 as ::core::ffi::c_int as usize] =
        CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    pvec[3 as ::core::ffi::c_int as usize] =
        CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    pvec[4 as ::core::ffi::c_int as usize] =
        CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    pvec[5 as ::core::ffi::c_int as usize] =
        CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    pvec[6 as ::core::ffi::c_int as usize] =
        CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    pvec[7 as ::core::ffi::c_int as usize] =
        CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    pvec[8 as ::core::ffi::c_int as usize] =
        CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    natom = CGlobals::atomnum;
    nspec = CGlobals::SpeciesNum;
    atom_v = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(3 as size_t)
            .wrapping_mul(natom as size_t),
    ) as *mut ::core::ffi::c_double;
    atom_sp = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(natom as size_t),
    ) as *mut ::core::ffi::c_int;
    spec_rc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nspec as size_t),
    ) as *mut ::core::ffi::c_double;
    spec_nb = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nspec as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_8585: {
        i = 0 as ::core::ffi::c_int;
        while i < natom {
            'port_c_scope_10902: {
                v[0 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                    .offset((i + 1 as ::core::ffi::c_int) as isize))
                .offset(1 as ::core::ffi::c_int as isize);
                v[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                    .offset((i + 1 as ::core::ffi::c_int) as isize))
                .offset(2 as ::core::ffi::c_int as isize);
                v[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                    .offset((i + 1 as ::core::ffi::c_int) as isize))
                .offset(3 as ::core::ffi::c_int as isize);
                EXX_Vector_C2F(
                    atom_v.offset((3 as ::core::ffi::c_int * i) as isize)
                        as *mut ::core::ffi::c_double,
                    &raw mut v as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                    &raw mut pvec as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                );
            }
            i += 1;
        }
    }
    'port_c_scope_8586: {
        i = 0 as ::core::ffi::c_int;
        while i < natom {
            'port_c_scope_10875: {
                *atom_sp.offset(i as isize) =
                    *CGlobals::WhatSpecies.offset((i + 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_8587: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_10849: {
                *spec_rc.offset(i as isize) = *CGlobals::Spe_Atom_Cut1.offset(i as isize);
            }
            i += 1;
        }
    }
    nbmax = 0 as ::core::ffi::c_int;
    'port_c_scope_8589: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_10759: {
                *spec_nb.offset(i as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_10761: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= *CGlobals::Spe_MaxL_Basis.offset(i as isize) {
                        'port_c_scope_10785: {
                            mul = *(*CGlobals::Spe_Num_Basis.offset(i as isize)).offset(l as isize);
                            *spec_nb.offset(i as isize) +=
                                mul * (2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int);
                        }
                        l += 1;
                    }
                }
                if nbmax < *spec_nb.offset(i as isize) {
                    'port_c_scope_10764: {
                        nbmax = *spec_nb.offset(i as isize);
                    }
                }
            }
            i += 1;
        }
    }
    spec_l = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(nspec as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    spec_m = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(nspec as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    spec_n = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(nspec as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_8593: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_10665: {
                let fresh0 = &raw mut *spec_l.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(nbmax as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh1 = &raw mut *spec_m.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(nbmax as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh2 = &raw mut *spec_n.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(nbmax as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    spec_nmesh = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nspec as size_t),
    ) as *mut ::core::ffi::c_int;
    pao_fr = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(nspec as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    pao_xr = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(nspec as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_8597: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_10475: {
                lmax = *CGlobals::Spe_PAO_LMAX.offset(i as isize) + 1 as ::core::ffi::c_int;
                mul = *CGlobals::Spe_PAO_Mul.offset(i as isize);
                nmesh = *CGlobals::Spe_Num_Mesh_PAO.offset(i as isize);
                let fresh3 = &raw mut *pao_fr.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(lmax as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_10480: {
                    l = 0 as ::core::ffi::c_int;
                    while l < lmax {
                        'port_c_scope_10500: {
                            nb = mul * (2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int);
                            let fresh4 = &raw mut *(*pao_fr.offset(i as isize)).offset(l as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(nb as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_10503: {
                                m = 0 as ::core::ffi::c_int;
                                while m < nb {
                                    'port_c_scope_10507: {
                                        let fresh5 = &raw mut *(*(*pao_fr.offset(i as isize))
                                            .offset(l as isize))
                                        .offset(m as isize);
                                        *fresh5 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(nmesh as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    m += 1;
                                }
                            }
                        }
                        l += 1;
                    }
                }
                let fresh6 = &raw mut *pao_xr.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(nmesh as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_8598: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_9961: {
                j = 0 as ::core::ffi::c_int;
                'port_c_scope_9963: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= *CGlobals::Spe_MaxL_Basis.offset(i as isize) {
                        'port_c_scope_10123: {
                            nmul =
                                *(*CGlobals::Spe_Num_Basis.offset(i as isize)).offset(l as isize);
                            nm = 2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int;
                            'port_c_scope_10126: {
                                mul = 0 as ::core::ffi::c_int;
                                while mul < nmul {
                                    'port_c_scope_10130: {
                                        'port_c_scope_10131: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < nm {
                                                'port_c_scope_10135: {
                                                    *(*spec_l.offset(i as isize))
                                                        .offset(j as isize) = l;
                                                    if l == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_10155: {
                                                            match m {
                                                                0 => {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        1 as ::core::ffi::c_int;
                                                                }
                                                                1 => {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        -(1 as ::core::ffi::c_int);
                                                                }
                                                                2 => {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        0 as ::core::ffi::c_int;
                                                                }
                                                                _ => {
                                                                    EXX_Error(
                                                                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        b"exx_interface_openmx.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        197 as ::core::ffi::c_int,
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    } else if l == 2 as ::core::ffi::c_int {
                                                        'port_c_scope_10158: {
                                                            match m {
                                                                0 => {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        0 as ::core::ffi::c_int;
                                                                }
                                                                1 => {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        2 as ::core::ffi::c_int;
                                                                }
                                                                2 => {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        -(2 as ::core::ffi::c_int);
                                                                }
                                                                3 => {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        1 as ::core::ffi::c_int;
                                                                }
                                                                4 => {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        -(1 as ::core::ffi::c_int);
                                                                }
                                                                _ => {
                                                                    EXX_Error(
                                                                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        b"exx_interface_openmx.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        207 as ::core::ffi::c_int,
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        'port_c_scope_10159: {
                                                            if m == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_10162: {
                                                                    *(*spec_m.offset(i as isize))
                                                                        .offset(j as isize) =
                                                                        0 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_10163: {
                                                                    if 0 as ::core::ffi::c_int
                                                                        == m % 2
                                                                            as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_10166: {
                                                                            *(*spec_m.offset(i as isize)).offset(j as isize) = -(m
                                                                                + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_10167: {
                                                                            *(*spec_m.offset(i as isize)).offset(j as isize) = (m
                                                                                + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    *(*spec_n.offset(i as isize))
                                                        .offset(j as isize) = mul;
                                                    j += 1;
                                                }
                                                m += 1;
                                            }
                                        }
                                    }
                                    mul += 1;
                                }
                            }
                        }
                        l += 1;
                    }
                }
                *spec_nmesh.offset(i as isize) = *CGlobals::Spe_Num_Mesh_PAO.offset(i as isize);
                lmax = *CGlobals::Spe_PAO_LMAX.offset(i as isize) + 1 as ::core::ffi::c_int;
                mul = *CGlobals::Spe_PAO_Mul.offset(i as isize);
                nmesh = *CGlobals::Spe_Num_Mesh_PAO.offset(i as isize);
                'port_c_scope_9968: {
                    l = 0 as ::core::ffi::c_int;
                    while l < lmax {
                        'port_c_scope_10008: {
                            'port_c_scope_10009: {
                                m = 0 as ::core::ffi::c_int;
                                while m < mul {
                                    'port_c_scope_10013: {
                                        'port_c_scope_10014: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < nmesh {
                                                'port_c_scope_10018: {
                                                    *(*(*(*pao_fr.offset(i as isize))
                                                        .offset(l as isize))
                                                    .offset(m as isize))
                                                    .offset(k as isize) =
                                                        *(*(*(*CGlobals::Spe_PAO_RWF
                                                            .offset(i as isize))
                                                        .offset(l as isize))
                                                        .offset(m as isize))
                                                        .offset(k as isize);
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    m += 1;
                                }
                            }
                        }
                        l += 1;
                    }
                }
                'port_c_scope_9969: {
                    k = 0 as ::core::ffi::c_int;
                    while k < nmesh {
                        'port_c_scope_9973: {
                            *(*pao_xr.offset(i as isize)).offset(k as isize) =
                                *(*CGlobals::Spe_PAO_RV.offset(i as isize)).offset(k as isize);
                        }
                        k += 1;
                    }
                }
            }
            i += 1;
        }
    }
    EXX_Log_Print(b"Species:\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_8600: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_9886: {
                'port_c_scope_9887: {
                    j = 0 as ::core::ffi::c_int;
                    while j < *spec_nb.offset(i as isize) {
                        'port_c_scope_9891: {
                            EXX_Log_Print(
                                b"  %3d, %3d : %3d %3d %3d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i,
                                j,
                                *(*spec_l.offset(i as isize)).offset(j as isize),
                                *(*spec_m.offset(i as isize)).offset(j as isize),
                                *(*spec_n.offset(i as isize)).offset(j as isize),
                            );
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    MPI_Barrier(CGlobals::g_exx_mpicomm);
    CGlobals::g_exx = EXX_New(
        natom,
        atom_v,
        atom_sp,
        nspec,
        spec_rc,
        spec_nb,
        &raw mut pvec as *mut ::core::ffi::c_double,
        w_scr,
        rc_cut,
        system_type,
        &raw mut CGlobals::g_exx_cachedir as *mut ::core::ffi::c_char,
    );
    if Host_ID == myrank {
        'port_c_scope_9823: {
            printf(b"<EXX_Init> EXX Initialized\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    EXX_Log_Print(b"EXX Initiatlized:\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(
        b"  natom= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_natom(CGlobals::g_exx),
    );
    EXX_Log_Print(
        b"  nbmax= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_nbmax(CGlobals::g_exx),
    );
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(b"Atoms:\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(
        b"   #  : X         Y         Z         RC        NB\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    'port_c_scope_8611: {
        i = 0 as ::core::ffi::c_int;
        while i < EXX_natom(CGlobals::g_exx) {
            'port_c_scope_9693: {
                EXX_Log_Print(
                    b"  %3d : %8.4f  %8.4f  %8.4f  %8.4f  %2d\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    i,
                    *EXX_atom_v(CGlobals::g_exx)
                        .offset((3 as ::core::ffi::c_int * i + 0 as ::core::ffi::c_int) as isize),
                    *EXX_atom_v(CGlobals::g_exx)
                        .offset((3 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) as isize),
                    *EXX_atom_v(CGlobals::g_exx)
                        .offset((3 as ::core::ffi::c_int * i + 2 as ::core::ffi::c_int) as isize),
                    *EXX_atom_rc(CGlobals::g_exx).offset(i as isize),
                    *EXX_atom_nb(CGlobals::g_exx).offset(i as isize),
                );
            }
            i += 1;
        }
    }
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(b"Translational Vectors:\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(
        b"  a= %8.4f  %8.4f  %8.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
        *EXX_pvec(CGlobals::g_exx).offset(0 as ::core::ffi::c_int as isize),
        *EXX_pvec(CGlobals::g_exx).offset(1 as ::core::ffi::c_int as isize),
        *EXX_pvec(CGlobals::g_exx).offset(2 as ::core::ffi::c_int as isize),
    );
    EXX_Log_Print(
        b"  b= %8.4f  %8.4f  %8.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
        *EXX_pvec(CGlobals::g_exx).offset(3 as ::core::ffi::c_int as isize),
        *EXX_pvec(CGlobals::g_exx).offset(4 as ::core::ffi::c_int as isize),
        *EXX_pvec(CGlobals::g_exx).offset(5 as ::core::ffi::c_int as isize),
    );
    EXX_Log_Print(
        b"  c= %8.4f  %8.4f  %8.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
        *EXX_pvec(CGlobals::g_exx).offset(6 as ::core::ffi::c_int as isize),
        *EXX_pvec(CGlobals::g_exx).offset(7 as ::core::ffi::c_int as isize),
        *EXX_pvec(CGlobals::g_exx).offset(8 as ::core::ffi::c_int as isize),
    );
    EXX_Log_Print(
        b"  w_scr= %8.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_w_scr(CGlobals::g_exx),
    );
    EXX_Log_Print(
        b"  rc_cut= %8.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_rc_cut(CGlobals::g_exx),
    );
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(b"Overlapping Pairs:\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(
        b"  nshell_op= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_Number_of_OP_Shells(CGlobals::g_exx),
    );
    EXX_Log_Print(
        b"  nop= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_Number_of_OP(CGlobals::g_exx),
    );
    EXX_Log_Print(b"   #  : A1  A2  CELL \n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_8624: {
        i = 0 as ::core::ffi::c_int;
        while i < EXX_Number_of_OP(CGlobals::g_exx) {
            'port_c_scope_9468: {
                EXX_Log_Print(
                    b"  %3d : %3d %3d %5d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    *EXX_Array_OP_Atom1(CGlobals::g_exx).offset(i as isize),
                    *EXX_Array_OP_Atom2(CGlobals::g_exx).offset(i as isize),
                    *EXX_Array_OP_Cell(CGlobals::g_exx).offset(i as isize),
                );
            }
            i += 1;
        }
    }
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(b"Exchanging Pairs:\n\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_Log_Print(
        b"  nshell_ep= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_Number_of_EP_Shells(CGlobals::g_exx),
    );
    EXX_Log_Print(
        b"  nep= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_Number_of_EP(CGlobals::g_exx),
    );
    EXX_Log_Print(b"   #  : A1  A2  CELL \n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_8630: {
        i = 0 as ::core::ffi::c_int;
        while i < EXX_Number_of_EP(CGlobals::g_exx) {
            'port_c_scope_9372: {
                EXX_Log_Print(
                    b"  %3d : %3d %3d %5d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    *EXX_Array_EP_Atom1(CGlobals::g_exx).offset(i as isize),
                    *EXX_Array_EP_Atom2(CGlobals::g_exx).offset(i as isize),
                    *EXX_Array_EP_Cell(CGlobals::g_exx).offset(i as isize),
                );
            }
            i += 1;
        }
    }
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    exx_atm1 = EXX_Array_EP_Atom1(CGlobals::g_exx);
    exx_atm2 = EXX_Array_EP_Atom2(CGlobals::g_exx);
    nep = EXX_Number_of_EP(CGlobals::g_exx);
    CGlobals::g_exx_DM = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut *mut *mut *mut dcomplex;
    'port_c_scope_8636: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] {
            'port_c_scope_9041: {
                let fresh7 = &raw mut *CGlobals::g_exx_DM.offset(m as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut dcomplex;
                'port_c_scope_9043: {
                    k = 0 as ::core::ffi::c_int;
                    while k <= CGlobals::SpinP_switch {
                        'port_c_scope_9047: {
                            let fresh8 = &raw mut *(*CGlobals::g_exx_DM.offset(m as isize))
                                .offset(k as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                    .wrapping_mul(nep as size_t),
                            ) as *mut *mut *mut dcomplex;
                            'port_c_scope_9049: {
                                iep = 0 as ::core::ffi::c_int;
                                while iep < nep {
                                    'port_c_scope_9053: {
                                        Gc_AN = *exx_atm1.offset(iep as isize)
                                            + 1 as ::core::ffi::c_int;
                                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        Gh_AN = *exx_atm2.offset(iep as isize)
                                            + 1 as ::core::ffi::c_int;
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                        let fresh9 = &raw mut *(*(*CGlobals::g_exx_DM
                                            .offset(m as isize))
                                        .offset(k as isize))
                                        .offset(iep as isize);
                                        *fresh9 = malloc(
                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut dcomplex;
                                        'port_c_scope_9061: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_9065: {
                                                    let fresh10 =
                                                        &raw mut *(*(*(*CGlobals::g_exx_DM
                                                            .offset(m as isize))
                                                        .offset(k as isize))
                                                        .offset(iep as isize))
                                                        .offset(i as isize);
                                                    *fresh10 = malloc(
                                                        (::core::mem::size_of::<dcomplex>()
                                                            as size_t)
                                                            .wrapping_mul(tno1 as size_t),
                                                    )
                                                        as *mut dcomplex;
                                                    'port_c_scope_9067: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_9071: {
                                                                (*(*(*(*(*CGlobals::g_exx_DM
                                                                    .offset(m as isize))
                                                                .offset(k as isize))
                                                                .offset(iep as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .r = 0.0f64;
                                                                (*(*(*(*(*CGlobals::g_exx_DM
                                                                    .offset(m as isize))
                                                                .offset(k as isize))
                                                                .offset(iep as isize))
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
                                    iep += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
            }
            m += 1;
        }
    }
    dtime(&raw mut time0);
    'port_c_scope_8638: {
        EXX_Step1(
            CGlobals::g_exx,
            natom,
            atom_sp,
            nspec,
            spec_nb,
            spec_rc,
            spec_l,
            spec_m,
            spec_n,
            pao_fr,
            pao_xr,
            spec_nmesh,
        );
    }
    dtime(&raw mut time1);
    CGlobals::time_step1 = time1 - time0;
    if Host_ID == myrank {
        'port_c_scope_8958: {
            printf(
                b"<EXX_Init> Overlaps (NOP=%5d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                EXX_Number_of_OP(CGlobals::g_exx),
            );
        }
    }
    dtime(&raw mut time0);
    'port_c_scope_8643: {
        EXX_Step2(CGlobals::g_exx);
    }
    dtime(&raw mut time1);
    CGlobals::time_step2 = time1 - time0;
    if Host_ID == myrank {
        'port_c_scope_8902: {
            printf(
                b"<EXX_Init> ERIs (NEP=%10d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                EXX_Number_of_EP(CGlobals::g_exx),
            );
        }
    }
    free(atom_v as *mut ::core::ffi::c_void);
    free(atom_sp as *mut ::core::ffi::c_void);
    free(spec_rc as *mut ::core::ffi::c_void);
    free(spec_nb as *mut ::core::ffi::c_void);
    'port_c_scope_8651: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_8831: {
                free(*spec_l.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*spec_m.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*spec_n.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(spec_l as *mut ::core::ffi::c_void);
    free(spec_m as *mut ::core::ffi::c_void);
    free(spec_n as *mut ::core::ffi::c_void);
    free(spec_nmesh as *mut ::core::ffi::c_void);
    'port_c_scope_8656: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_8680: {
                lmax = *CGlobals::Spe_PAO_LMAX.offset(i as isize) + 1 as ::core::ffi::c_int;
                mul = *CGlobals::Spe_PAO_Mul.offset(i as isize);
                'port_c_scope_8683: {
                    l = 0 as ::core::ffi::c_int;
                    while l < lmax {
                        'port_c_scope_8710: {
                            'port_c_scope_8711: {
                                m = 0 as ::core::ffi::c_int;
                                while m < mul {
                                    'port_c_scope_8731: {
                                        free(
                                            *(*(*pao_fr.offset(i as isize)).offset(l as isize))
                                                .offset(m as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    m += 1;
                                }
                            }
                            free(*(*pao_fr.offset(i as isize)).offset(l as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        l += 1;
                    }
                }
                free(*pao_fr.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*pao_xr.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(pao_fr as *mut ::core::ffi::c_void);
    free(pao_xr as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Time_Report() {
    printf(
        b"  EXX_Step1         = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::time_step1,
    );
    printf(
        b"  EXX_Step2         = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::time_step2,
    );
}
#[no_mangle]
pub unsafe extern "C" fn EXX_on_OpenMX_Free() {
    let mut m: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut iep: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut exx_atm1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    exx_atm1 = EXX_Array_EP_Atom1(CGlobals::g_exx);
    nep = EXX_Number_of_EP(CGlobals::g_exx);
    'port_c_scope_11402: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] {
            'port_c_scope_11432: {
                'port_c_scope_11433: {
                    k = 0 as ::core::ffi::c_int;
                    while k <= CGlobals::SpinP_switch {
                        'port_c_scope_11449: {
                            'port_c_scope_11450: {
                                iep = 0 as ::core::ffi::c_int;
                                while iep < nep {
                                    'port_c_scope_11470: {
                                        Gc_AN = *exx_atm1.offset(iep as isize)
                                            + 1 as ::core::ffi::c_int;
                                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        'port_c_scope_11474: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_11498: {
                                                    free(
                                                        *(*(*(*CGlobals::g_exx_DM
                                                            .offset(m as isize))
                                                        .offset(k as isize))
                                                        .offset(iep as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::g_exx_DM.offset(m as isize))
                                                .offset(k as isize))
                                            .offset(iep as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    iep += 1;
                                }
                            }
                            free(*(*CGlobals::g_exx_DM.offset(m as isize)).offset(k as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        k += 1;
                    }
                }
                free(*CGlobals::g_exx_DM.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(CGlobals::g_exx_DM as *mut ::core::ffi::c_void);
    EXX_Free(CGlobals::g_exx);
    CGlobals::g_exx = ::core::ptr::null_mut::<EXX_t>();
    EXX_Log_Close();
}
unsafe extern "C" fn find_EP(
    mut exx: *mut EXX_t,
    mut ia1: ::core::ffi::c_int,
    mut ia2: ::core::ffi::c_int,
    mut r: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut ic: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut nshep: ::core::ffi::c_int = 0;
    let mut ep_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_cell: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    nep = EXX_Number_of_EP(exx);
    nshep = EXX_Number_of_EP_Shells(exx);
    ep_atom1 = EXX_Array_EP_Atom1(exx);
    ep_atom2 = EXX_Array_EP_Atom2(exx);
    ep_cell = EXX_Array_EP_Cell(exx);
    ic = EXX_Index_XYZ2Cell(r, nshep);
    'port_c_scope_13638: {
        i = 0 as ::core::ffi::c_int;
        while i < nep {
            if ia1 == *ep_atom1.offset(i as isize)
                && ia2 == *ep_atom2.offset(i as isize)
                && ic == *ep_cell.offset(i as isize)
            {
                break;
            }
            i += 1;
        }
    }
    if i == nep {
        'port_c_scope_13645: {
            fprintf(
                CGlobals::stderr,
                b"EP not found!\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                CGlobals::stderr,
                b"  ia1= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                ia1,
            );
            fprintf(
                CGlobals::stderr,
                b"  ia2= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                ia2,
            );
            fprintf(
                CGlobals::stderr,
                b"  ic = %d ( %3d %3d %3d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                ic,
                *r.offset(0 as ::core::ffi::c_int as isize),
                *r.offset(1 as ::core::ffi::c_int as isize),
                *r.offset(2 as ::core::ffi::c_int as isize),
            );
            abort();
        }
    }
    return i;
}
unsafe extern "C" fn EXX_OP2EP_Band(
    mut exx: *mut EXX_t,
    mut iop1: ::core::ffi::c_int,
    mut iop2: ::core::ffi::c_int,
    mut icell: ::core::ffi::c_int,
    mut iep1: *mut ::core::ffi::c_int,
    mut iep2: *mut ::core::ffi::c_int,
    mut iRd: *mut ::core::ffi::c_int,
    mut mul: *mut ::core::ffi::c_int,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut ic1: ::core::ffi::c_int = 0;
    let mut ic2: ::core::ffi::c_int = 0;
    let mut nshop: ::core::ffi::c_int = 0;
    let mut nshep: ::core::ffi::c_int = 0;
    let mut r1: [::core::ffi::c_int; 3] = [0; 3];
    let mut r2: [::core::ffi::c_int; 3] = [0; 3];
    let mut rd: [::core::ffi::c_int; 3] = [0; 3];
    let mut ep_r1: [::core::ffi::c_int; 3] = [0; 3];
    let mut ep_r2: [::core::ffi::c_int; 3] = [0; 3];
    let mut ep_rd: [::core::ffi::c_int; 3] = [0; 3];
    let mut op_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_cell: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut Rd_is_0: ::core::ffi::c_int = 0;
    let mut R1_is_0: ::core::ffi::c_int = 0;
    let mut R2_is_0: ::core::ffi::c_int = 0;
    nshop = EXX_Number_of_OP_Shells(exx);
    nshep = EXX_Number_of_EP_Shells(exx);
    op_atom1 = EXX_Array_OP_Atom1(exx);
    op_atom2 = EXX_Array_OP_Atom2(exx);
    op_cell = EXX_Array_OP_Cell(exx);
    i = *op_atom1.offset(iop1 as isize);
    j = *op_atom2.offset(iop1 as isize);
    k = *op_atom1.offset(iop2 as isize);
    l = *op_atom2.offset(iop2 as isize);
    ic1 = *op_cell.offset(iop1 as isize);
    ic2 = *op_cell.offset(iop2 as isize);
    EXX_Index_Cell2XYZ(ic1, nshop, &raw mut r1 as *mut ::core::ffi::c_int);
    EXX_Index_Cell2XYZ(ic2, nshop, &raw mut r2 as *mut ::core::ffi::c_int);
    EXX_Index_Cell2XYZ(icell, nshep, &raw mut rd as *mut ::core::ffi::c_int);
    'port_c_scope_13366: {
        m = 0 as ::core::ffi::c_int;
        while m < 3 as ::core::ffi::c_int {
            'port_c_scope_14597: {
                ep_r1[m as usize] = rd[m as usize];
                ep_r2[m as usize] = rd[m as usize] + r2[m as usize] - r1[m as usize];
                ep_rd[m as usize] = r1[m as usize];
            }
            m += 1;
        }
    }
    *iep1.offset(0 as ::core::ffi::c_int as isize) =
        find_EP(exx, i, k, &raw mut ep_r1 as *mut ::core::ffi::c_int);
    *iep2.offset(0 as ::core::ffi::c_int as isize) =
        find_EP(exx, j, l, &raw mut ep_r2 as *mut ::core::ffi::c_int);
    *iRd.offset(0 as ::core::ffi::c_int as isize) =
        EXX_Index_XYZ2Cell(&raw mut ep_rd as *mut ::core::ffi::c_int, nshep);
    'port_c_scope_13370: {
        m = 0 as ::core::ffi::c_int;
        while m < 3 as ::core::ffi::c_int {
            'port_c_scope_14488: {
                ep_r1[m as usize] = rd[m as usize] - r1[m as usize];
                ep_r2[m as usize] = rd[m as usize] + r2[m as usize];
                ep_rd[m as usize] = -r1[m as usize];
            }
            m += 1;
        }
    }
    *iep1.offset(1 as ::core::ffi::c_int as isize) =
        find_EP(exx, j, k, &raw mut ep_r1 as *mut ::core::ffi::c_int);
    *iep2.offset(1 as ::core::ffi::c_int as isize) =
        find_EP(exx, i, l, &raw mut ep_r2 as *mut ::core::ffi::c_int);
    *iRd.offset(1 as ::core::ffi::c_int as isize) =
        EXX_Index_XYZ2Cell(&raw mut ep_rd as *mut ::core::ffi::c_int, nshep);
    'port_c_scope_13374: {
        m = 0 as ::core::ffi::c_int;
        while m < 3 as ::core::ffi::c_int {
            'port_c_scope_14380: {
                ep_r1[m as usize] = rd[m as usize] + r2[m as usize];
                ep_r2[m as usize] = rd[m as usize] - r1[m as usize];
                ep_rd[m as usize] = r1[m as usize];
            }
            m += 1;
        }
    }
    *iep1.offset(2 as ::core::ffi::c_int as isize) =
        find_EP(exx, i, l, &raw mut ep_r1 as *mut ::core::ffi::c_int);
    *iep2.offset(2 as ::core::ffi::c_int as isize) =
        find_EP(exx, j, k, &raw mut ep_r2 as *mut ::core::ffi::c_int);
    *iRd.offset(2 as ::core::ffi::c_int as isize) =
        EXX_Index_XYZ2Cell(&raw mut ep_rd as *mut ::core::ffi::c_int, nshep);
    'port_c_scope_13378: {
        m = 0 as ::core::ffi::c_int;
        while m < 3 as ::core::ffi::c_int {
            'port_c_scope_14271: {
                ep_r1[m as usize] = rd[m as usize] + r2[m as usize] - r1[m as usize];
                ep_r2[m as usize] = rd[m as usize];
                ep_rd[m as usize] = -r1[m as usize];
            }
            m += 1;
        }
    }
    *iep1.offset(3 as ::core::ffi::c_int as isize) =
        find_EP(exx, j, l, &raw mut ep_r1 as *mut ::core::ffi::c_int);
    *iep2.offset(3 as ::core::ffi::c_int as isize) =
        find_EP(exx, i, k, &raw mut ep_r2 as *mut ::core::ffi::c_int);
    *iRd.offset(3 as ::core::ffi::c_int as isize) =
        EXX_Index_XYZ2Cell(&raw mut ep_rd as *mut ::core::ffi::c_int, nshep);
    'port_c_scope_13382: {
        m = 0 as ::core::ffi::c_int;
        while m < 3 as ::core::ffi::c_int {
            'port_c_scope_14162: {
                ep_r1[m as usize] = -rd[m as usize];
                ep_r2[m as usize] = r1[m as usize] - r2[m as usize] - rd[m as usize];
                ep_rd[m as usize] = r2[m as usize];
            }
            m += 1;
        }
    }
    *iep1.offset(4 as ::core::ffi::c_int as isize) =
        find_EP(exx, k, i, &raw mut ep_r1 as *mut ::core::ffi::c_int);
    *iep2.offset(4 as ::core::ffi::c_int as isize) =
        find_EP(exx, l, j, &raw mut ep_r2 as *mut ::core::ffi::c_int);
    *iRd.offset(4 as ::core::ffi::c_int as isize) =
        EXX_Index_XYZ2Cell(&raw mut ep_rd as *mut ::core::ffi::c_int, nshep);
    'port_c_scope_13386: {
        m = 0 as ::core::ffi::c_int;
        while m < 3 as ::core::ffi::c_int {
            'port_c_scope_14053: {
                ep_r1[m as usize] = r1[m as usize] - rd[m as usize];
                ep_r2[m as usize] = -r2[m as usize] - rd[m as usize];
                ep_rd[m as usize] = r2[m as usize];
            }
            m += 1;
        }
    }
    *iep1.offset(5 as ::core::ffi::c_int as isize) =
        find_EP(exx, k, j, &raw mut ep_r1 as *mut ::core::ffi::c_int);
    *iep2.offset(5 as ::core::ffi::c_int as isize) =
        find_EP(exx, l, i, &raw mut ep_r2 as *mut ::core::ffi::c_int);
    *iRd.offset(5 as ::core::ffi::c_int as isize) =
        EXX_Index_XYZ2Cell(&raw mut ep_rd as *mut ::core::ffi::c_int, nshep);
    'port_c_scope_13390: {
        m = 0 as ::core::ffi::c_int;
        while m < 3 as ::core::ffi::c_int {
            'port_c_scope_13943: {
                ep_r1[m as usize] = -r2[m as usize] - rd[m as usize];
                ep_r2[m as usize] = r1[m as usize] - rd[m as usize];
                ep_rd[m as usize] = -r2[m as usize];
            }
            m += 1;
        }
    }
    *iep1.offset(6 as ::core::ffi::c_int as isize) =
        find_EP(exx, l, i, &raw mut ep_r1 as *mut ::core::ffi::c_int);
    *iep2.offset(6 as ::core::ffi::c_int as isize) =
        find_EP(exx, k, j, &raw mut ep_r2 as *mut ::core::ffi::c_int);
    *iRd.offset(6 as ::core::ffi::c_int as isize) =
        EXX_Index_XYZ2Cell(&raw mut ep_rd as *mut ::core::ffi::c_int, nshep);
    'port_c_scope_13394: {
        m = 0 as ::core::ffi::c_int;
        while m < 3 as ::core::ffi::c_int {
            'port_c_scope_13832: {
                ep_r1[m as usize] = r1[m as usize] - r2[m as usize] - rd[m as usize];
                ep_r2[m as usize] = -rd[m as usize];
                ep_rd[m as usize] = -r2[m as usize];
            }
            m += 1;
        }
    }
    *iep1.offset(7 as ::core::ffi::c_int as isize) =
        find_EP(exx, l, j, &raw mut ep_r1 as *mut ::core::ffi::c_int);
    *iep2.offset(7 as ::core::ffi::c_int as isize) =
        find_EP(exx, k, i, &raw mut ep_r2 as *mut ::core::ffi::c_int);
    *iRd.offset(7 as ::core::ffi::c_int as isize) =
        EXX_Index_XYZ2Cell(&raw mut ep_rd as *mut ::core::ffi::c_int, nshep);
    Rd_is_0 = (0 as ::core::ffi::c_int == rd[0 as ::core::ffi::c_int as usize]
        && 0 as ::core::ffi::c_int == rd[1 as ::core::ffi::c_int as usize]
        && 0 as ::core::ffi::c_int == rd[2 as ::core::ffi::c_int as usize])
        as ::core::ffi::c_int;
    R1_is_0 = (0 as ::core::ffi::c_int == r1[0 as ::core::ffi::c_int as usize]
        && 0 as ::core::ffi::c_int == r1[1 as ::core::ffi::c_int as usize]
        && 0 as ::core::ffi::c_int == r1[2 as ::core::ffi::c_int as usize])
        as ::core::ffi::c_int;
    R2_is_0 = (0 as ::core::ffi::c_int == r2[0 as ::core::ffi::c_int as usize]
        && 0 as ::core::ffi::c_int == r2[1 as ::core::ffi::c_int as usize]
        && 0 as ::core::ffi::c_int == r2[2 as ::core::ffi::c_int as usize])
        as ::core::ffi::c_int;
    if Rd_is_0 != 0 && iop1 == iop2 {
        'port_c_scope_13403: {
            if R1_is_0 != 0 && i == j {
                'port_c_scope_13470: {
                    *mul = 8 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_13471: {
                    *mul = 2 as ::core::ffi::c_int;
                }
            }
        }
    } else {
        'port_c_scope_13404: {
            if R1_is_0 != 0 && i == j {
                'port_c_scope_13407: {
                    if R2_is_0 != 0 && k == l {
                        'port_c_scope_13437: {
                            *mul = 4 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_13438: {
                            *mul = 2 as ::core::ffi::c_int;
                        }
                    }
                }
            } else {
                'port_c_scope_13408: {
                    if R2_is_0 != 0 && k == l {
                        'port_c_scope_13411: {
                            *mul = 2 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_13412: {
                            *mul = 1 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
    };
}
unsafe extern "C" fn find_EP_cluster(
    mut exx: *mut EXX_t,
    mut ia1: ::core::ffi::c_int,
    mut ia2: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut ep_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    nep = EXX_Number_of_EP(exx);
    ep_atom1 = EXX_Array_EP_Atom1(exx);
    ep_atom2 = EXX_Array_EP_Atom2(exx);
    'port_c_scope_20298: {
        i = 0 as ::core::ffi::c_int;
        while i < nep {
            if ia1 == *ep_atom1.offset(i as isize) && ia2 == *ep_atom2.offset(i as isize) {
                break;
            }
            i += 1;
        }
    }
    if i == nep {
        'port_c_scope_20305: {
            fprintf(
                CGlobals::stderr,
                b"***Error at %s (%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx_interface_openmx.c\0" as *const u8 as *const ::core::ffi::c_char,
                624 as ::core::ffi::c_int,
            );
            fprintf(
                CGlobals::stderr,
                b"   EP not found!\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            abort();
        }
    }
    return i;
}
unsafe extern "C" fn EXX_OP2EP_Cluster(
    mut exx: *mut EXX_t,
    mut iop1: ::core::ffi::c_int,
    mut iop2: ::core::ffi::c_int,
    mut iep1: *mut ::core::ffi::c_int,
    mut iep2: *mut ::core::ffi::c_int,
    mut mul: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut op_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    nep = EXX_Number_of_OP(exx);
    op_atom1 = EXX_Array_OP_Atom1(exx);
    op_atom2 = EXX_Array_OP_Atom2(exx);
    i = *op_atom1.offset(iop1 as isize);
    j = *op_atom2.offset(iop1 as isize);
    k = *op_atom1.offset(iop2 as isize);
    l = *op_atom2.offset(iop2 as isize);
    *iep1.offset(0 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, i, k);
    *iep2.offset(0 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, j, l);
    *iep1.offset(1 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, j, k);
    *iep2.offset(1 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, i, l);
    *iep1.offset(2 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, i, l);
    *iep2.offset(2 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, j, k);
    *iep1.offset(3 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, j, l);
    *iep2.offset(3 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, i, k);
    *iep1.offset(4 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, k, i);
    *iep2.offset(4 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, l, j);
    *iep1.offset(5 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, k, j);
    *iep2.offset(5 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, l, i);
    *iep1.offset(6 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, l, i);
    *iep2.offset(6 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, k, j);
    *iep1.offset(7 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, l, j);
    *iep2.offset(7 as ::core::ffi::c_int as isize) = find_EP_cluster(exx, k, i);
    if iop1 == iop2 {
        'port_c_scope_20431: {
            if i == j {
                'port_c_scope_20487: {
                    *mul = 8 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_20488: {
                    *mul = 2 as ::core::ffi::c_int;
                }
            }
        }
    } else {
        'port_c_scope_20432: {
            if i == j {
                'port_c_scope_20435: {
                    if k == l {
                        'port_c_scope_20461: {
                            *mul = 4 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_20462: {
                            *mul = 2 as ::core::ffi::c_int;
                        }
                    }
                }
            } else {
                'port_c_scope_20436: {
                    if k == l {
                        'port_c_scope_20439: {
                            *mul = 2 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_20440: {
                            *mul = 1 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
    };
}
unsafe extern "C" fn EXX_Basis_Index(
    mut ib1: ::core::ffi::c_int,
    mut ib2: ::core::ffi::c_int,
    mut ib3: ::core::ffi::c_int,
    mut ib4: ::core::ffi::c_int,
    mut ib1_op: *mut ::core::ffi::c_int,
    mut ib2_op: *mut ::core::ffi::c_int,
    mut ib3_op: *mut ::core::ffi::c_int,
    mut ib4_op: *mut ::core::ffi::c_int,
    mut mul: ::core::ffi::c_int,
) {
    match mul {
        0 => {
            *ib1_op = ib1;
            *ib2_op = ib3;
            *ib3_op = ib2;
            *ib4_op = ib4;
        }
        1 => {
            *ib1_op = ib3;
            *ib2_op = ib1;
            *ib3_op = ib2;
            *ib4_op = ib4;
        }
        2 => {
            *ib1_op = ib1;
            *ib2_op = ib3;
            *ib3_op = ib4;
            *ib4_op = ib2;
        }
        3 => {
            *ib1_op = ib3;
            *ib2_op = ib1;
            *ib3_op = ib4;
            *ib4_op = ib2;
        }
        4 => {
            *ib1_op = ib2;
            *ib2_op = ib4;
            *ib3_op = ib1;
            *ib4_op = ib3;
        }
        5 => {
            *ib1_op = ib4;
            *ib2_op = ib2;
            *ib3_op = ib1;
            *ib4_op = ib3;
        }
        6 => {
            *ib1_op = ib2;
            *ib2_op = ib4;
            *ib3_op = ib3;
            *ib4_op = ib1;
        }
        7 => {
            *ib1_op = ib4;
            *ib2_op = ib2;
            *ib3_op = ib3;
            *ib4_op = ib1;
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Fock_Cluster(
    mut H: *mut *mut ::core::ffi::c_double,
    mut Ux: *mut ::core::ffi::c_double,
    mut exx: *mut EXX_t,
    mut exx_CDM: *mut *mut *mut dcomplex,
    mut MP: *const ::core::ffi::c_int,
) {
    let mut local_H: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H_n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ir: ::core::ffi::c_int = 0;
    let mut nr: ::core::ffi::c_int = 0;
    let mut irn: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut iop1: ::core::ffi::c_int = 0;
    let mut iop2: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nb2: ::core::ffi::c_int = 0;
    let mut nb3: ::core::ffi::c_int = 0;
    let mut nb4: ::core::ffi::c_int = 0;
    let mut nrn: ::core::ffi::c_int = 0;
    let mut ia1: ::core::ffi::c_int = 0;
    let mut ia2: ::core::ffi::c_int = 0;
    let mut ia3: ::core::ffi::c_int = 0;
    let mut ia4: ::core::ffi::c_int = 0;
    let mut ib1: ::core::ffi::c_int = 0;
    let mut ib2: ::core::ffi::c_int = 0;
    let mut ib3: ::core::ffi::c_int = 0;
    let mut ib4: ::core::ffi::c_int = 0;
    let mut ib1_ep: ::core::ffi::c_int = 0;
    let mut ib2_ep: ::core::ffi::c_int = 0;
    let mut ib3_ep: ::core::ffi::c_int = 0;
    let mut ib4_ep: ::core::ffi::c_int = 0;
    let mut nb1_ep: ::core::ffi::c_int = 0;
    let mut nb2_ep: ::core::ffi::c_int = 0;
    let mut nb3_ep: ::core::ffi::c_int = 0;
    let mut nb4_ep: ::core::ffi::c_int = 0;
    let mut ep_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut atom_nb: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut iep1: [::core::ffi::c_int; 8] = [0; 8];
    let mut iep2: [::core::ffi::c_int; 8] = [0; 8];
    let mut mul: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_double = 0.;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut eri: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut neri: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut den: ::core::ffi::c_double = 0.;
    let mut nproc: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut iproc: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut local_Ux: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::g_exx_mpicomm, &raw mut nproc);
    MPI_Comm_rank(CGlobals::g_exx_mpicomm, &raw mut myid);
    op_atom1 = EXX_Array_OP_Atom1(exx);
    op_atom2 = EXX_Array_OP_Atom2(exx);
    ep_atom1 = EXX_Array_EP_Atom1(exx);
    ep_atom2 = EXX_Array_EP_Atom2(exx);
    atom_nb = EXX_atom_nb(exx);
    H_n = 0 as ::core::ffi::c_int;
    'port_c_scope_20827: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_21534: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                H_n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    local_H = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(H_n as size_t)
            .wrapping_mul(H_n as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_20829: {
        i = 0 as ::core::ffi::c_int;
        while i < H_n * H_n {
            'port_c_scope_21496: {
                *local_H.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    nr = EXX_File_ERI_Read_NRecord(exx);
    local_Ux = 0.0f64;
    'port_c_scope_20832: {
        ir = 0 as ::core::ffi::c_int;
        while ir < nr {
            'port_c_scope_20914: {
                EXX_File_ERI_Read_Data_Head(
                    exx,
                    ir,
                    &raw mut iop1,
                    &raw mut iop2,
                    &raw mut nb1,
                    &raw mut nb2,
                    &raw mut nb3,
                    &raw mut nb4,
                    &raw mut nrn,
                );
                if nrn != 1 as ::core::ffi::c_int {
                    'port_c_scope_21424: {
                        fprintf(
                            CGlobals::stderr,
                            b"***Error at %s (%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                            b"exx_interface_openmx.c\0" as *const u8 as *const ::core::ffi::c_char,
                            803 as ::core::ffi::c_int,
                        );
                        fprintf(
                            CGlobals::stderr,
                            b"   file is broken.\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        abort();
                    }
                }
                neri = nb1 * nb2 * nb3 * nb4 * nrn;
                eri = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(neri as size_t),
                ) as *mut ::core::ffi::c_double;
                EXX_File_ERI_Read(
                    exx,
                    ir,
                    eri,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    iop1,
                    iop2,
                    nrn,
                    neri,
                );
                EXX_OP2EP_Cluster(
                    exx,
                    iop1,
                    iop2,
                    &raw mut iep1 as *mut ::core::ffi::c_int,
                    &raw mut iep2 as *mut ::core::ffi::c_int,
                    &raw mut mul,
                );
                w = 1.0f64 / mul as ::core::ffi::c_double;
                'port_c_scope_20922: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 8 as ::core::ffi::c_int {
                        'port_c_scope_20934: {
                            ia1 = *ep_atom1.offset(iep1[j as usize] as isize);
                            ia2 = *ep_atom2.offset(iep1[j as usize] as isize);
                            ia3 = *ep_atom1.offset(iep2[j as usize] as isize);
                            ia4 = *ep_atom2.offset(iep2[j as usize] as isize);
                            nb1_ep = *atom_nb.offset(ia1 as isize);
                            nb2_ep = *atom_nb.offset(ia2 as isize);
                            nb3_ep = *atom_nb.offset(ia3 as isize);
                            nb4_ep = *atom_nb.offset(ia4 as isize);
                            GA_AN = ia1 + 1 as ::core::ffi::c_int;
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            GB_AN = ia2 + 1 as ::core::ffi::c_int;
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            'port_c_scope_20951: {
                                ib1_ep = 0 as ::core::ffi::c_int;
                                while ib1_ep < nb1_ep {
                                    'port_c_scope_20955: {
                                        'port_c_scope_20956: {
                                            ib2_ep = 0 as ::core::ffi::c_int;
                                            while ib2_ep < nb2_ep {
                                                'port_c_scope_20960: {
                                                    'port_c_scope_20961: {
                                                        ib3_ep = 0 as ::core::ffi::c_int;
                                                        while ib3_ep < nb3_ep {
                                                            'port_c_scope_20965: {
                                                                'port_c_scope_20966: {
                                                                    ib4_ep =
                                                                        0 as ::core::ffi::c_int;
                                                                    while ib4_ep < nb4_ep {
                                                                        'port_c_scope_20970: {
                                                                            EXX_Basis_Index(
                                                                                ib1_ep,
                                                                                ib2_ep,
                                                                                ib3_ep,
                                                                                ib4_ep,
                                                                                &raw mut ib1,
                                                                                &raw mut ib2,
                                                                                &raw mut ib3,
                                                                                &raw mut ib4,
                                                                                j,
                                                                            );
                                                                            i = (((ib1 * nb2
                                                                                + ib2)
                                                                                * nb3
                                                                                + ib3)
                                                                                * nb4
                                                                                + ib4)
                                                                                * nrn;
                                                                            den =
                                                                                (*(*(*exx_CDM
                                                                                    .offset(
                                                                                    iep2[j as usize]
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    ib3_ep as isize,
                                                                                ))
                                                                                .offset(
                                                                                    ib4_ep as isize,
                                                                                ))
                                                                                .r;
                                                                            sum = *eri
                                                                                .offset(i as isize)
                                                                                * den;
                                                                            i = (Anum + ib1_ep - 1 as ::core::ffi::c_int) * H_n
                                                                                + (Bnum + ib2_ep - 1 as ::core::ffi::c_int);
                                                                            *local_H.offset(
                                                                                i as isize,
                                                                            ) += -w * sum;
                                                                            den =
                                                                                (*(*(*exx_CDM
                                                                                    .offset(
                                                                                    iep1[j as usize]
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    ib1_ep as isize,
                                                                                ))
                                                                                .offset(
                                                                                    ib2_ep as isize,
                                                                                ))
                                                                                .r;
                                                                            local_Ux += -0.5f64
                                                                                * w
                                                                                * sum
                                                                                * den;
                                                                        }
                                                                        ib4_ep += 1;
                                                                    }
                                                                }
                                                            }
                                                            ib3_ep += 1;
                                                        }
                                                    }
                                                }
                                                ib2_ep += 1;
                                            }
                                        }
                                    }
                                    ib1_ep += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                free(eri as *mut ::core::ffi::c_void);
            }
            ir += 1;
        }
    }
    MPI_Allreduce(
        local_H as *const ::core::ffi::c_void,
        local_H as *mut ::core::ffi::c_void,
        H_n * H_n,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::g_exx_mpicomm,
    );
    MPI_Allreduce(
        &raw mut local_Ux as *const ::core::ffi::c_void,
        &raw mut local_Ux as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::g_exx_mpicomm,
    );
    *Ux = local_Ux;
    CGlobals::g_step += 1;
    free(local_H as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Simple_Mixing_DM(
    mut exx: *mut EXX_t,
    mut mix_wgt: ::core::ffi::c_double,
    mut exx_CDM: *mut *mut *mut dcomplex,
    mut exx_PDM: *mut *mut *mut dcomplex,
    mut exx_P2DM: *mut *mut *mut dcomplex,
) {
    let mut iep: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ep_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut w1: ::core::ffi::c_double = 0.;
    let mut w2: ::core::ffi::c_double = 0.;
    nep = EXX_Number_of_EP(exx);
    ep_atom1 = EXX_Array_EP_Atom1(exx);
    ep_atom2 = EXX_Array_EP_Atom2(exx);
    w1 = mix_wgt;
    w2 = 1.0f64 - mix_wgt;
    if EXX_MIX_DM != 0 {
        'port_c_scope_11629: {
            iep = 0 as ::core::ffi::c_int;
            while iep < nep {
                'port_c_scope_11633: {
                    Gc_AN = *ep_atom1.offset(iep as isize) + 1 as ::core::ffi::c_int;
                    ian = *CGlobals::Spe_Total_CNO
                        .offset(*CGlobals::WhatSpecies.offset(Gc_AN as isize) as isize);
                    Gh_AN = *ep_atom2.offset(iep as isize) + 1 as ::core::ffi::c_int;
                    jan = *CGlobals::Spe_Total_CNO
                        .offset(*CGlobals::WhatSpecies.offset(Gh_AN as isize) as isize);
                    'port_c_scope_11638: {
                        m = 0 as ::core::ffi::c_int;
                        while m < ian {
                            'port_c_scope_11642: {
                                'port_c_scope_11643: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < jan {
                                        'port_c_scope_11647: {
                                            (*(*(*exx_CDM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .r = w1
                                                * (*(*(*exx_CDM.offset(iep as isize))
                                                    .offset(m as isize))
                                                .offset(n as isize))
                                                .r
                                                + w2 * (*(*(*exx_PDM.offset(iep as isize))
                                                    .offset(m as isize))
                                                .offset(n as isize))
                                                .r;
                                            (*(*(*exx_CDM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .i = w1
                                                * (*(*(*exx_CDM.offset(iep as isize))
                                                    .offset(m as isize))
                                                .offset(n as isize))
                                                .i
                                                + w2 * (*(*(*exx_PDM.offset(iep as isize))
                                                    .offset(m as isize))
                                                .offset(n as isize))
                                                .i;
                                            (*(*(*exx_P2DM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .r = (*(*(*exx_PDM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .r;
                                            (*(*(*exx_P2DM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .i = (*(*(*exx_PDM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .i;
                                            (*(*(*exx_PDM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .r = (*(*(*exx_CDM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .r;
                                            (*(*(*exx_PDM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .i = (*(*(*exx_CDM.offset(iep as isize))
                                                .offset(m as isize))
                                            .offset(n as isize))
                                            .i;
                                        }
                                        n += 1;
                                    }
                                }
                            }
                            m += 1;
                        }
                    }
                }
                iep += 1;
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Fock_Band(
    mut H: *mut *mut dcomplex,
    mut exx: *mut EXX_t,
    mut exx_CDM: *mut *mut *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut spin: ::core::ffi::c_int,
) {
    let mut local_H: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut mpi_H: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H_n: ::core::ffi::c_int = 0;
    let mut nbuf: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ir: ::core::ffi::c_int = 0;
    let mut nr: ::core::ffi::c_int = 0;
    let mut irn: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut iop1: ::core::ffi::c_int = 0;
    let mut iop2: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nb2: ::core::ffi::c_int = 0;
    let mut nb3: ::core::ffi::c_int = 0;
    let mut nb4: ::core::ffi::c_int = 0;
    let mut nrn: ::core::ffi::c_int = 0;
    let mut ia1: ::core::ffi::c_int = 0;
    let mut ia2: ::core::ffi::c_int = 0;
    let mut ia3: ::core::ffi::c_int = 0;
    let mut ia4: ::core::ffi::c_int = 0;
    let mut ib1: ::core::ffi::c_int = 0;
    let mut ib2: ::core::ffi::c_int = 0;
    let mut ib3: ::core::ffi::c_int = 0;
    let mut ib4: ::core::ffi::c_int = 0;
    let mut icell1: ::core::ffi::c_int = 0;
    let mut icell2: ::core::ffi::c_int = 0;
    let mut ib1_ep: ::core::ffi::c_int = 0;
    let mut ib2_ep: ::core::ffi::c_int = 0;
    let mut ib3_ep: ::core::ffi::c_int = 0;
    let mut ib4_ep: ::core::ffi::c_int = 0;
    let mut nb1_ep: ::core::ffi::c_int = 0;
    let mut nb2_ep: ::core::ffi::c_int = 0;
    let mut nb3_ep: ::core::ffi::c_int = 0;
    let mut nb4_ep: ::core::ffi::c_int = 0;
    let mut ep_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_cell: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut atom_nb: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut iep1: [::core::ffi::c_int; 8] = [0; 8];
    let mut iep2: [::core::ffi::c_int; 8] = [0; 8];
    let mut icell3: [::core::ffi::c_int; 8] = [0; 8];
    let mut mul: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_double = 0.;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut neri: ::core::ffi::c_int = 0;
    let mut eri_list: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iRm: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut eri: ::core::ffi::c_double = 0.;
    let mut den: dcomplex = dcomplex { r: 0., i: 0. };
    let mut nproc: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut iproc: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut ncd: ::core::ffi::c_int = 0;
    let mut nshell_ep: ::core::ffi::c_int = 0;
    let mut iRn_x: ::core::ffi::c_int = 0;
    let mut iRn_y: ::core::ffi::c_int = 0;
    let mut iRn_z: ::core::ffi::c_int = 0;
    let mut iRmp_x: ::core::ffi::c_int = 0;
    let mut iRmp_y: ::core::ffi::c_int = 0;
    let mut iRmp_z: ::core::ffi::c_int = 0;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut kRmp: ::core::ffi::c_double = 0.;
    let mut co1: ::core::ffi::c_double = 0.;
    let mut si1: ::core::ffi::c_double = 0.;
    let mut co2: ::core::ffi::c_double = 0.;
    let mut si2: ::core::ffi::c_double = 0.;
    let mut comm: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut k1_list: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut k2_list: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut k3_list: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut spin_list: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    comm = CGlobals::g_exx_mpicomm;
    MPI_Comm_size(comm, &raw mut nproc);
    MPI_Comm_rank(comm, &raw mut myid);
    k1_list = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nproc as size_t),
    ) as *mut ::core::ffi::c_double;
    k2_list = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nproc as size_t),
    ) as *mut ::core::ffi::c_double;
    k3_list = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nproc as size_t),
    ) as *mut ::core::ffi::c_double;
    spin_list = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nproc as size_t),
    ) as *mut ::core::ffi::c_int;
    MPI_Allgather(
        &raw mut k1 as *const ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        k1_list as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        comm,
    );
    MPI_Allgather(
        &raw mut k2 as *const ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        k2_list as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        comm,
    );
    MPI_Allgather(
        &raw mut k3 as *const ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        k3_list as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        comm,
    );
    MPI_Allgather(
        &raw mut spin as *const ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
        spin_list as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
        comm,
    );
    op_atom1 = EXX_Array_OP_Atom1(exx);
    op_atom2 = EXX_Array_OP_Atom2(exx);
    ep_atom1 = EXX_Array_EP_Atom1(exx);
    ep_atom2 = EXX_Array_EP_Atom2(exx);
    ep_cell = EXX_Array_EP_Cell(exx);
    atom_nb = EXX_atom_nb(exx);
    nshell_ep = EXX_Number_of_EP_Shells(exx);
    ncd = 2 as ::core::ffi::c_int * nshell_ep + 1 as ::core::ffi::c_int;
    H_n = 0 as ::core::ffi::c_int;
    'port_c_scope_12050: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_15040: {
                H_n += *CGlobals::Spe_Total_CNO
                    .offset(*CGlobals::WhatSpecies.offset(i as isize) as isize);
            }
            i += 1;
        }
    }
    nbuf = H_n * H_n * 2 as ::core::ffi::c_int;
    local_H = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nbuf as size_t),
    ) as *mut ::core::ffi::c_double;
    mpi_H = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nbuf as size_t),
    ) as *mut ::core::ffi::c_double;
    nr = EXX_File_ERI_Read_NRecord(exx);
    'port_c_scope_12055: {
        i = 0 as ::core::ffi::c_int;
        while i < nbuf {
            'port_c_scope_14979: {
                *local_H.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_12056: {
        ir = 0 as ::core::ffi::c_int;
        while ir < nr {
            'port_c_scope_12261: {
                EXX_File_ERI_Read_Data_Head(
                    exx,
                    ir,
                    &raw mut iop1,
                    &raw mut iop2,
                    &raw mut nb1,
                    &raw mut nb2,
                    &raw mut nb3,
                    &raw mut nb4,
                    &raw mut nrn,
                );
                neri = nb1 * nb2 * nb3 * nb4 * nrn;
                eri_list = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(neri as size_t),
                ) as *mut ::core::ffi::c_double;
                iRm = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(nrn as size_t),
                ) as *mut ::core::ffi::c_int;
                EXX_File_ERI_Read(exx, ir, eri_list, iRm, iop1, iop2, nrn, neri);
                'port_c_scope_12267: {
                    iproc = 0 as ::core::ffi::c_int;
                    while iproc < nproc {
                        'port_c_scope_12287: {
                            'port_c_scope_12288: {
                                i = 0 as ::core::ffi::c_int;
                                while i < nbuf {
                                    'port_c_scope_14833: {
                                        *mpi_H.offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                            k1 = *k1_list.offset(iproc as isize);
                            k2 = *k2_list.offset(iproc as isize);
                            k3 = *k3_list.offset(iproc as isize);
                            spin = *spin_list.offset(iproc as isize);
                            'port_c_scope_12293: {
                                irn = 0 as ::core::ffi::c_int;
                                while irn < nrn {
                                    'port_c_scope_12369: {
                                        EXX_OP2EP_Band(
                                            exx,
                                            iop1,
                                            iop2,
                                            *iRm.offset(irn as isize),
                                            (&raw mut iep1 as *mut ::core::ffi::c_int)
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_int,
                                            (&raw mut iep2 as *mut ::core::ffi::c_int)
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_int,
                                            (&raw mut icell3 as *mut ::core::ffi::c_int)
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_int,
                                            &raw mut mul,
                                        );
                                        w = 1.0f64 / mul as ::core::ffi::c_double;
                                        'port_c_scope_12372: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < 8 as ::core::ffi::c_int {
                                                'port_c_scope_12376: {
                                                    ia1 =
                                                        *ep_atom1.offset(iep1[j as usize] as isize);
                                                    ia2 =
                                                        *ep_atom2.offset(iep1[j as usize] as isize);
                                                    ia3 =
                                                        *ep_atom1.offset(iep2[j as usize] as isize);
                                                    ia4 =
                                                        *ep_atom2.offset(iep2[j as usize] as isize);
                                                    icell1 =
                                                        *ep_cell.offset(iep1[j as usize] as isize);
                                                    icell2 =
                                                        *ep_cell.offset(iep2[j as usize] as isize);
                                                    nb1_ep = *atom_nb.offset(ia1 as isize);
                                                    nb2_ep = *atom_nb.offset(ia2 as isize);
                                                    nb3_ep = *atom_nb.offset(ia3 as isize);
                                                    nb4_ep = *atom_nb.offset(ia4 as isize);
                                                    GA_AN = ia1 + 1 as ::core::ffi::c_int;
                                                    Anum = *MP.offset(GA_AN as isize);
                                                    GB_AN = ia2 + 1 as ::core::ffi::c_int;
                                                    Bnum = *MP.offset(GB_AN as isize);
                                                    iRn_x = icell1 % ncd - nshell_ep;
                                                    iRn_y = icell1 / ncd % ncd - nshell_ep;
                                                    iRn_z = icell1 / ncd / ncd % ncd - nshell_ep;
                                                    kRn = k1 * iRn_x as ::core::ffi::c_double
                                                        + k2 * iRn_y as ::core::ffi::c_double
                                                        + k3 * iRn_z as ::core::ffi::c_double;
                                                    si1 = sin(2.0f64 * PI * kRn);
                                                    co1 = cos(2.0f64 * PI * kRn);
                                                    iRmp_x = icell2 % ncd - nshell_ep;
                                                    iRmp_y = icell2 / ncd % ncd - nshell_ep;
                                                    iRmp_z = icell2 / ncd / ncd % ncd - nshell_ep;
                                                    kRmp = k1 * iRmp_x as ::core::ffi::c_double
                                                        + k2 * iRmp_y as ::core::ffi::c_double
                                                        + k3 * iRmp_z as ::core::ffi::c_double;
                                                    si2 = sin(2.0f64 * PI * kRmp);
                                                    co2 = cos(2.0f64 * PI * kRmp);
                                                    'port_c_scope_12403: {
                                                        ib1_ep = 0 as ::core::ffi::c_int;
                                                        while ib1_ep < nb1_ep {
                                                            'port_c_scope_12407: {
                                                                'port_c_scope_12408: {
                                                                    ib2_ep =
                                                                        0 as ::core::ffi::c_int;
                                                                    while ib2_ep < nb2_ep {
                                                                        'port_c_scope_12412: {
                                                                            'port_c_scope_12413: {
                                                                                ib3_ep = 0 as ::core::ffi::c_int;
                                                                                while ib3_ep
                                                                                    < nb3_ep
                                                                                {
                                                                                    'port_c_scope_12417: {
                                                                                        'port_c_scope_12418: {
                                                                                            ib4_ep = 0 as ::core::ffi::c_int;
                                                                                            while ib4_ep < nb4_ep {
                                                                                                'port_c_scope_12422: {
                                                                                                    EXX_Basis_Index(
                                                                                                        ib1_ep,
                                                                                                        ib2_ep,
                                                                                                        ib3_ep,
                                                                                                        ib4_ep,
                                                                                                        &raw mut ib1,
                                                                                                        &raw mut ib2,
                                                                                                        &raw mut ib3,
                                                                                                        &raw mut ib4,
                                                                                                        j,
                                                                                                    );
                                                                                                    i = (((ib1 * nb2 + ib2) * nb3 + ib3) * nb4 + ib4) * nrn
                                                                                                        + irn;
                                                                                                    eri = *eri_list.offset(i as isize);
                                                                                                    den.r = (*(*(*(*exx_CDM.offset(spin as isize))
                                                                                                        .offset(iep2[j as usize] as isize))
                                                                                                        .offset(ib3_ep as isize))
                                                                                                        .offset(ib4_ep as isize))
                                                                                                        .r;
                                                                                                    den.i = (*(*(*(*exx_CDM.offset(spin as isize))
                                                                                                        .offset(iep2[j as usize] as isize))
                                                                                                        .offset(ib3_ep as isize))
                                                                                                        .offset(ib4_ep as isize))
                                                                                                        .i;
                                                                                                    i = (Anum + ib1_ep - 1 as ::core::ffi::c_int) * H_n
                                                                                                        + (Bnum + ib2_ep - 1 as ::core::ffi::c_int);
                                                                                                    *mpi_H
                                                                                                        .offset(
                                                                                                            (2 as ::core::ffi::c_int * i + 0 as ::core::ffi::c_int)
                                                                                                                as isize,
                                                                                                        ) += -w * eri * (co1 * den.r - si1 * den.i);
                                                                                                    *mpi_H
                                                                                                        .offset(
                                                                                                            (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                                                                                                as isize,
                                                                                                        ) += -w * eri * (co1 * den.i + si1 * den.r);
                                                                                                }
                                                                                                ib4_ep += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    ib3_ep += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        ib2_ep += 1;
                                                                    }
                                                                }
                                                            }
                                                            ib1_ep += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    irn += 1;
                                }
                            }
                            MPI_Reduce(
                                mpi_H as *const ::core::ffi::c_void,
                                mpi_H as *mut ::core::ffi::c_void,
                                nbuf,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                    as MPI_Op,
                                iproc,
                                comm,
                            );
                            if myid == iproc {
                                'port_c_scope_12297: {
                                    'port_c_scope_12298: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < nbuf {
                                            'port_c_scope_12302: {
                                                *local_H.offset(i as isize) =
                                                    *mpi_H.offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                        iproc += 1;
                    }
                }
                free(eri_list as *mut ::core::ffi::c_void);
                free(iRm as *mut ::core::ffi::c_void);
            }
            ir += 1;
        }
    }
    'port_c_scope_12057: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_12077: {
                tnoA = *CGlobals::Spe_Total_CNO
                    .offset(*CGlobals::WhatSpecies.offset(GA_AN as isize) as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_12080: {
                    GB_AN = 1 as ::core::ffi::c_int;
                    while GB_AN <= CGlobals::atomnum {
                        'port_c_scope_12084: {
                            tnoB = *CGlobals::Spe_Total_CNO
                                .offset(*CGlobals::WhatSpecies.offset(GB_AN as isize) as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            'port_c_scope_12087: {
                                ib1 = 0 as ::core::ffi::c_int;
                                while ib1 < tnoA {
                                    'port_c_scope_12091: {
                                        'port_c_scope_12092: {
                                            ib2 = 0 as ::core::ffi::c_int;
                                            while ib2 < tnoB {
                                                'port_c_scope_12096: {
                                                    i = (Anum + ib1 - 1 as ::core::ffi::c_int)
                                                        * H_n
                                                        + (Bnum + ib2 - 1 as ::core::ffi::c_int);
                                                    (*(*H.offset((Anum + ib1) as isize))
                                                        .offset((Bnum + ib2) as isize))
                                                    .r += *local_H.offset(
                                                        (2 as ::core::ffi::c_int * i
                                                            + 0 as ::core::ffi::c_int)
                                                            as isize,
                                                    );
                                                    (*(*H.offset((Anum + ib1) as isize))
                                                        .offset((Bnum + ib2) as isize))
                                                    .i += *local_H.offset(
                                                        (2 as ::core::ffi::c_int * i
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    );
                                                }
                                                ib2 += 1;
                                            }
                                        }
                                    }
                                    ib1 += 1;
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
    free(local_H as *mut ::core::ffi::c_void);
    free(mpi_H as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Energy_Band(
    mut Ux: *mut ::core::ffi::c_double,
    mut exx: *mut EXX_t,
    mut exx_CDM: *mut *mut *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
) {
    let mut myrank: ::core::ffi::c_int = 0;
    let mut nproc: ::core::ffi::c_int = 0;
    let mut iproc: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ir: ::core::ffi::c_int = 0;
    let mut nr: ::core::ffi::c_int = 0;
    let mut irn: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut iop1: ::core::ffi::c_int = 0;
    let mut iop2: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nb2: ::core::ffi::c_int = 0;
    let mut nb3: ::core::ffi::c_int = 0;
    let mut nb4: ::core::ffi::c_int = 0;
    let mut nrn: ::core::ffi::c_int = 0;
    let mut iatm1: ::core::ffi::c_int = 0;
    let mut iatm2: ::core::ffi::c_int = 0;
    let mut iatm3: ::core::ffi::c_int = 0;
    let mut iatm4: ::core::ffi::c_int = 0;
    let mut ib1: ::core::ffi::c_int = 0;
    let mut ib2: ::core::ffi::c_int = 0;
    let mut ib3: ::core::ffi::c_int = 0;
    let mut ib4: ::core::ffi::c_int = 0;
    let mut icell1: ::core::ffi::c_int = 0;
    let mut icell2: ::core::ffi::c_int = 0;
    let mut ib1_ep: ::core::ffi::c_int = 0;
    let mut ib2_ep: ::core::ffi::c_int = 0;
    let mut ib3_ep: ::core::ffi::c_int = 0;
    let mut ib4_ep: ::core::ffi::c_int = 0;
    let mut nb1_ep: ::core::ffi::c_int = 0;
    let mut nb2_ep: ::core::ffi::c_int = 0;
    let mut nb3_ep: ::core::ffi::c_int = 0;
    let mut nb4_ep: ::core::ffi::c_int = 0;
    let mut ep_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_cell: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut atom_nb: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut iep1: [::core::ffi::c_int; 8] = [0; 8];
    let mut iep2: [::core::ffi::c_int; 8] = [0; 8];
    let mut icell3: [::core::ffi::c_int; 8] = [0; 8];
    let mut mul: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_double = 0.;
    let mut neri: ::core::ffi::c_int = 0;
    let mut eri_list: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eri: ::core::ffi::c_double = 0.;
    let mut iRm: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut den1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut den2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut local_Ux: [::core::ffi::c_double; 2] = [0.; 2];
    let mut comm: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    comm = CGlobals::g_exx_mpicomm;
    MPI_Comm_size(comm, &raw mut nproc);
    MPI_Comm_rank(comm, &raw mut myrank);
    op_atom1 = EXX_Array_OP_Atom1(exx);
    op_atom2 = EXX_Array_OP_Atom2(exx);
    ep_atom1 = EXX_Array_EP_Atom1(exx);
    ep_atom2 = EXX_Array_EP_Atom2(exx);
    ep_cell = EXX_Array_EP_Cell(exx);
    atom_nb = EXX_atom_nb(exx);
    nr = EXX_File_ERI_Read_NRecord(exx);
    local_Ux[0 as ::core::ffi::c_int as usize] = 0.0f64;
    local_Ux[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_15345: {
        ir = 0 as ::core::ffi::c_int;
        while ir < nr {
            'port_c_scope_15372: {
                EXX_File_ERI_Read_Data_Head(
                    exx,
                    ir,
                    &raw mut iop1,
                    &raw mut iop2,
                    &raw mut nb1,
                    &raw mut nb2,
                    &raw mut nb3,
                    &raw mut nb4,
                    &raw mut nrn,
                );
                neri = nb1 * nb2 * nb3 * nb4 * nrn;
                eri_list = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(neri as size_t),
                ) as *mut ::core::ffi::c_double;
                iRm = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(nrn as size_t),
                ) as *mut ::core::ffi::c_int;
                EXX_File_ERI_Read(exx, ir, eri_list, iRm, iop1, iop2, nrn, neri);
                'port_c_scope_15378: {
                    irn = 0 as ::core::ffi::c_int;
                    while irn < nrn {
                        'port_c_scope_15427: {
                            EXX_OP2EP_Band(
                                exx,
                                iop1,
                                iop2,
                                *iRm.offset(irn as isize),
                                (&raw mut iep1 as *mut ::core::ffi::c_int)
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_int,
                                (&raw mut iep2 as *mut ::core::ffi::c_int)
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_int,
                                (&raw mut icell3 as *mut ::core::ffi::c_int)
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_int,
                                &raw mut mul,
                            );
                            w = 1.0f64 / mul as ::core::ffi::c_double;
                            'port_c_scope_15430: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 8 as ::core::ffi::c_int {
                                    'port_c_scope_15434: {
                                        iatm1 = *ep_atom1.offset(iep1[j as usize] as isize);
                                        iatm2 = *ep_atom2.offset(iep1[j as usize] as isize);
                                        iatm3 = *ep_atom1.offset(iep2[j as usize] as isize);
                                        iatm4 = *ep_atom2.offset(iep2[j as usize] as isize);
                                        icell1 = *ep_cell.offset(iep1[j as usize] as isize);
                                        icell2 = *ep_cell.offset(iep2[j as usize] as isize);
                                        nb1_ep = *atom_nb.offset(iatm1 as isize);
                                        nb2_ep = *atom_nb.offset(iatm2 as isize);
                                        nb3_ep = *atom_nb.offset(iatm3 as isize);
                                        nb4_ep = *atom_nb.offset(iatm4 as isize);
                                        Anum =
                                            *MP.offset((iatm1 + 1 as ::core::ffi::c_int) as isize);
                                        Bnum =
                                            *MP.offset((iatm2 + 1 as ::core::ffi::c_int) as isize);
                                        'port_c_scope_15447: {
                                            ib1_ep = 0 as ::core::ffi::c_int;
                                            while ib1_ep < nb1_ep {
                                                'port_c_scope_15451: {
                                                    'port_c_scope_15452: {
                                                        ib2_ep = 0 as ::core::ffi::c_int;
                                                        while ib2_ep < nb2_ep {
                                                            'port_c_scope_15456: {
                                                                'port_c_scope_15457: {
                                                                    ib3_ep =
                                                                        0 as ::core::ffi::c_int;
                                                                    while ib3_ep < nb3_ep {
                                                                        'port_c_scope_15461: {
                                                                            'port_c_scope_15462: {
                                                                                ib4_ep = 0 as ::core::ffi::c_int;
                                                                                while ib4_ep
                                                                                    < nb4_ep
                                                                                {
                                                                                    'port_c_scope_15466: {
                                                                                        EXX_Basis_Index(
                                                                                            ib1_ep,
                                                                                            ib2_ep,
                                                                                            ib3_ep,
                                                                                            ib4_ep,
                                                                                            &raw mut ib1,
                                                                                            &raw mut ib2,
                                                                                            &raw mut ib3,
                                                                                            &raw mut ib4,
                                                                                            j,
                                                                                        );
                                                                                        i = (((ib1
                                                                                            * nb2
                                                                                            + ib2)
                                                                                            * nb3
                                                                                            + ib3)
                                                                                            * nb4
                                                                                            + ib4)
                                                                                            * nrn
                                                                                            + irn;
                                                                                        eri = *eri_list.offset(i as isize);
                                                                                        'port_c_scope_15470: {
                                                                                            spin = 0 as ::core::ffi::c_int;
                                                                                            while spin <= CGlobals::SpinP_switch {
                                                                                                'port_c_scope_15474: {
                                                                                                    den1.r = (*(*(*(*exx_CDM.offset(spin as isize))
                                                                                                        .offset(iep2[j as usize] as isize))
                                                                                                        .offset(ib3_ep as isize))
                                                                                                        .offset(ib4_ep as isize))
                                                                                                        .r;
                                                                                                    den1.i = (*(*(*(*exx_CDM.offset(spin as isize))
                                                                                                        .offset(iep2[j as usize] as isize))
                                                                                                        .offset(ib3_ep as isize))
                                                                                                        .offset(ib4_ep as isize))
                                                                                                        .i;
                                                                                                    den2.r = (*(*(*(*exx_CDM.offset(spin as isize))
                                                                                                        .offset(iep1[j as usize] as isize))
                                                                                                        .offset(ib1_ep as isize))
                                                                                                        .offset(ib2_ep as isize))
                                                                                                        .r;
                                                                                                    den2.i = (*(*(*(*exx_CDM.offset(spin as isize))
                                                                                                        .offset(iep1[j as usize] as isize))
                                                                                                        .offset(ib1_ep as isize))
                                                                                                        .offset(ib2_ep as isize))
                                                                                                        .i;
                                                                                                    local_Ux[spin as usize]
                                                                                                        += -0.5f64 * w * eri * (den1.r * den1.r - den2.i * den2.i);
                                                                                                }
                                                                                                spin += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    ib4_ep += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        ib3_ep += 1;
                                                                    }
                                                                }
                                                            }
                                                            ib2_ep += 1;
                                                        }
                                                    }
                                                }
                                                ib1_ep += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                        }
                        irn += 1;
                    }
                }
                MPI_Allreduce(
                    &raw mut local_Ux as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                    &raw mut local_Ux as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                    2 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    comm,
                );
                free(eri_list as *mut ::core::ffi::c_void);
                free(iRm as *mut ::core::ffi::c_void);
            }
            ir += 1;
        }
    }
    *Ux.offset(0 as ::core::ffi::c_int as isize) = local_Ux[0 as ::core::ffi::c_int as usize];
    *Ux.offset(1 as ::core::ffi::c_int as isize) = local_Ux[1 as ::core::ffi::c_int as usize];
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Reduce_DM(mut exx: *mut EXX_t, mut exx_DM: *mut *mut *mut dcomplex) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iatm1: ::core::ffi::c_int = 0;
    let mut iatm2: ::core::ffi::c_int = 0;
    let mut iep: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut myrank: ::core::ffi::c_int = 0;
    let mut nproc: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut nb: ::core::ffi::c_int = 0;
    let mut nbmax: ::core::ffi::c_int = 0;
    let mut nbuf: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nb2: ::core::ffi::c_int = 0;
    let mut ep_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut ep_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut buffer: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut comm: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    comm = CGlobals::g_exx_mpicomm;
    nep = EXX_Number_of_EP(exx);
    ep_atom1 = EXX_Array_EP_Atom1(exx);
    ep_atom2 = EXX_Array_EP_Atom2(exx);
    MPI_Comm_rank(comm, &raw mut myrank);
    MPI_Comm_size(comm, &raw mut nproc);
    nbmax = 0 as ::core::ffi::c_int;
    'port_c_scope_16141: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16477: {
                nb = *CGlobals::Spe_Total_CNO
                    .offset(*CGlobals::WhatSpecies.offset(i as isize) as isize);
                if nb > nbmax {
                    'port_c_scope_16481: {
                        nbmax = nb;
                    }
                }
            }
            i += 1;
        }
    }
    nbuf = nbmax * nbmax * 2 as ::core::ffi::c_int;
    buffer = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nbuf as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_16144: {
        iep = 0 as ::core::ffi::c_int;
        while iep < nep {
            'port_c_scope_16156: {
                iatm1 = *ep_atom1.offset(iep as isize) + 1 as ::core::ffi::c_int;
                iatm2 = *ep_atom2.offset(iep as isize) + 1 as ::core::ffi::c_int;
                nb1 = *CGlobals::Spe_Total_CNO
                    .offset(*CGlobals::WhatSpecies.offset(iatm1 as isize) as isize);
                nb2 = *CGlobals::Spe_Total_CNO
                    .offset(*CGlobals::WhatSpecies.offset(iatm2 as isize) as isize);
                'port_c_scope_16161: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nbuf {
                        'port_c_scope_16380: {
                            *buffer.offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_16162: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nb1 {
                        'port_c_scope_16292: {
                            'port_c_scope_16293: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nb2 {
                                    'port_c_scope_16297: {
                                        ib = i * nbmax + j;
                                        *buffer.offset(
                                            (2 as ::core::ffi::c_int * ib + 0 as ::core::ffi::c_int)
                                                as isize,
                                        ) = (*(*(*exx_DM.offset(iep as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r;
                                        *buffer.offset(
                                            (2 as ::core::ffi::c_int * ib + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) = (*(*(*exx_DM.offset(iep as isize)).offset(i as isize))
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
                MPI_Allreduce(
                    buffer as *const ::core::ffi::c_void,
                    buffer as *mut ::core::ffi::c_void,
                    nbuf,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    comm,
                );
                'port_c_scope_16164: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nb1 {
                        'port_c_scope_16168: {
                            'port_c_scope_16169: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nb2 {
                                    'port_c_scope_16173: {
                                        ib = i * nbmax + j;
                                        (*(*(*exx_DM.offset(iep as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = *buffer.offset(
                                            (2 as ::core::ffi::c_int * ib + 0 as ::core::ffi::c_int)
                                                as isize,
                                        );
                                        (*(*(*exx_DM.offset(iep as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = *buffer.offset(
                                            (2 as ::core::ffi::c_int * ib + 1 as ::core::ffi::c_int)
                                                as isize,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            iep += 1;
        }
    }
    free(buffer as *mut ::core::ffi::c_void);
}

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_communicator_t, ompi_predefined_datatype_t,
        ompi_predefined_op_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_null: ompi_predefined_communicator_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_skip1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_skip2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_cachedir: [::core::ffi::c_char; super::EXX_PATHLEN as usize];
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_liberi_lmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_liberi_ngrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_liberi_ngl: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_rc_cut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_w_scr: ::core::ffi::c_double;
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
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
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
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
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
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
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
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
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
        pub(super) static mut specified_system: ::core::ffi::c_int;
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
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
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
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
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
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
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
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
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
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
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
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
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
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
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
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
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
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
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
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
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
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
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
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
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
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
    pub(super) static mut g_step: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut g_exx_mpicomm: MPI_Comm = &raw const ompi_mpi_comm_null
        as *mut ompi_predefined_communicator_t
        as *mut ::core::ffi::c_void as MPI_Comm;
    #[no_mangle]
    pub static mut g_exx_DM: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut g_exx_U: [::core::ffi::c_double; 2] = [0.; 2];
    #[no_mangle]
    pub static mut g_exx_switch: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut g_exx_switch_output_DM: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut g_exx_switch_rhox: ::core::ffi::c_int = 0;
    pub(super) static mut time_step1: ::core::ffi::c_double = 0.;
    pub(super) static mut time_step2: ::core::ffi::c_double = 0.;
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
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}

pub const EXX_PATHLEN: ::core::ffi::c_int = 256;
