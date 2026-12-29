// Original source: source/TRAN_Band.c (not built by the original makefile).
// This translation uses the source variant identified above.
// /**********************************************************************
//   TRAN_Band_Col.c:
//
//      TRAN_Band_Col.c is a subroutine to perform band calculation
//      in the initial stage of the NEGF calculation.
//
//   Log of TRAN_Band_Col.c:
//
//      23/Nov/2019  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn k_inversion(
        i: ::core::ffi::c_int,
        j: ::core::ffi::c_int,
        k: ::core::ffi::c_int,
        mi: ::core::ffi::c_int,
        mj: ::core::ffi::c_int,
        mk: ::core::ffi::c_int,
        ii: *mut ::core::ffi::c_int,
        ij: *mut ::core::ffi::c_int,
        ik: *mut ::core::ffi::c_int,
    );
    fn Make_Comm_Worlds(
        MPI_Current_Comm_WD: MPI_Comm,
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
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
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
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;

    fn Port_Band_DFT_Col_TRAN_Band_arguments(
        Port_a0: ::core::ffi::c_int,
        Port_a1: ::core::ffi::c_int,
        Port_a2: ::core::ffi::c_int,
        Port_a3: ::core::ffi::c_int,
        Port_a4: ::core::ffi::c_int,
        Port_a5: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a6: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a7: *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a8: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a9: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a10: *mut ::core::ffi::c_double,
        Port_a11: *mut ::core::ffi::c_double,
        Port_a12: *mut ::core::ffi::c_int,
        Port_a13: *mut ::core::ffi::c_int,
        Port_a14: *mut ::core::ffi::c_double,
        Port_a15: *mut ::core::ffi::c_double,
        Port_a16: *mut *mut *mut ::core::ffi::c_double,
        Port_a17: *mut ::core::ffi::c_double,
        Port_a18: *mut ::core::ffi::c_double,
        Port_a19: *mut ::core::ffi::c_double,
        Port_a20: *mut ::core::ffi::c_double,
        Port_a21: *mut *mut dcomplex,
        Port_a22: *mut dcomplex,
        Port_a23: *mut dcomplex,
        Port_a24: *mut dcomplex,
        Port_a25: *mut *mut *mut ::core::ffi::c_int,
        Port_a26: *mut ::core::ffi::c_int,
        Port_a27: *mut *mut ::core::ffi::c_int,
        Port_a28: *mut ::core::ffi::c_double,
        Port_a29: *mut ::core::ffi::c_double,
        Port_a30: *mut ::core::ffi::c_double,
        Port_a31: ::core::ffi::c_int,
        Port_a32: *mut ::core::ffi::c_int,
        Port_a33: *mut ::core::ffi::c_int,
        Port_a34: *mut ::core::ffi::c_int,
        Port_a35: *mut ::core::ffi::c_int,
        Port_a36: *mut MPI_Comm,
        Port_a37: ::core::ffi::c_int,
        Port_a38: *mut ::core::ffi::c_int,
        Port_a39: *mut ::core::ffi::c_int,
        Port_a40: *mut ::core::ffi::c_int,
        Port_a41: *mut ::core::ffi::c_int,
        Port_a42: *mut MPI_Comm,
    ) -> ::core::ffi::c_double;
    fn Port_Band_DFT_NonCol_TRAN_Band_arguments(
        Port_a0: ::core::ffi::c_int,
        Port_a1: ::core::ffi::c_int,
        Port_a2: ::core::ffi::c_int,
        Port_a3: ::core::ffi::c_int,
        Port_a4: ::core::ffi::c_int,
        Port_a5: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a6: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a7: *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a8: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a9: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a10: *mut ::core::ffi::c_double,
        Port_a11: *mut ::core::ffi::c_double,
        Port_a12: *mut ::core::ffi::c_int,
        Port_a13: *mut ::core::ffi::c_int,
        Port_a14: *mut ::core::ffi::c_double,
        Port_a15: *mut ::core::ffi::c_double,
        Port_a16: *mut *mut *mut ::core::ffi::c_double,
        Port_a17: *mut ::core::ffi::c_double,
        Port_a18: *mut ::core::ffi::c_double,
        Port_a19: *mut dcomplex,
        Port_a20: *mut dcomplex,
        Port_a21: *mut dcomplex,
        Port_a22: *mut dcomplex,
        Port_a23: *mut dcomplex,
        Port_a24: *mut dcomplex,
        Port_a25: *mut *mut dcomplex,
        Port_a26: *mut dcomplex,
        Port_a27: *mut dcomplex,
        Port_a28: *mut dcomplex,
        Port_a29: *mut dcomplex,
        Port_a30: *mut dcomplex,
        Port_a31: *mut dcomplex,
        Port_a32: *mut *mut *mut ::core::ffi::c_int,
        Port_a33: *mut ::core::ffi::c_int,
        Port_a34: *mut *mut ::core::ffi::c_int,
        Port_a35: *mut ::core::ffi::c_double,
        Port_a36: *mut ::core::ffi::c_double,
        Port_a37: *mut ::core::ffi::c_double,
        Port_a38: ::core::ffi::c_int,
        Port_a39: *mut ::core::ffi::c_int,
        Port_a40: *mut ::core::ffi::c_int,
        Port_a41: *mut ::core::ffi::c_int,
        Port_a42: *mut ::core::ffi::c_int,
        Port_a43: *mut MPI_Comm,
        Port_a44: ::core::ffi::c_int,
        Port_a45: *mut ::core::ffi::c_int,
        Port_a46: *mut ::core::ffi::c_int,
        Port_a47: *mut ::core::ffi::c_int,
        Port_a48: *mut ::core::ffi::c_int,
        Port_a49: *mut MPI_Comm,
    ) -> ::core::ffi::c_double;
    fn Port_Get_OneD_HS_Col_TRAN_Band_arguments(
        Port_a0: ::core::ffi::c_int,
        Port_a1: *mut *mut *mut *mut ::core::ffi::c_double,
        Port_a2: *mut ::core::ffi::c_double,
        Port_a3: *mut ::core::ffi::c_double,
        Port_a4: *mut ::core::ffi::c_int,
        Port_a5: *mut ::core::ffi::c_int,
        Port_a6: *mut ::core::ffi::c_int,
        Port_a7: *mut ::core::ffi::c_int,
        Port_a8: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn numroc_(
        n: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        iproc: *mut ::core::ffi::c_int,
        isrcproc: *mut ::core::ffi::c_int,
        nprocs: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Csys2blacs_handle(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn Cblacs_gridinit(
        context: *mut ::core::ffi::c_int,
        order: *mut ::core::ffi::c_char,
        np_row: ::core::ffi::c_int,
        np_col: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn descinit_(
        desc: *mut ::core::ffi::c_int,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        mb: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        irsrc: *mut ::core::ffi::c_int,
        icsrc: *mut ::core::ffi::c_int,
        ictxt: *mut ::core::ffi::c_int,
        lld: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn Cfree_blacs_system_handle(ISysCtxt: ::core::ffi::c_int);
    fn Cblacs_gridexit(context: ::core::ffi::c_int);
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

pub unsafe extern "C" fn TRAN_Band() -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ECE: [::core::ffi::c_double; 20] = [0.; 20];
    let mut Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut pUele: ::core::ffi::c_double = 0.;
    let mut ChemP_e0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Norm1: ::core::ffi::c_double = 0.;
    let mut Norm2: ::core::ffi::c_double = 0.;
    let mut Norm3: ::core::ffi::c_double = 0.;
    let mut Norm4: ::core::ffi::c_double = 0.;
    let mut Norm5: ::core::ffi::c_double = 0.;
    let mut TotalE: ::core::ffi::c_double = 0.;
    let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut Cnt_kind: ::core::ffi::c_int = 0;
    let mut Calc_CntOrbital_ON: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut SCF_iter: ::core::ffi::c_int = 0;
    let mut SCF_iter_shift: ::core::ffi::c_int = 0;
    let mut SCF_MAX: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut fft_charge_flag: ::core::ffi::c_int = 0;
    let mut M1N: ::core::ffi::c_int = 0;
    let mut orbitalOpt_iter: ::core::ffi::c_int = 0;
    let mut LSCF_iter: ::core::ffi::c_int = 0;
    let mut OrbOpt_end: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut ETemp_controller: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time7: ::core::ffi::c_double = 0.;
    let mut time8: ::core::ffi::c_double = 0.;
    let mut time9: ::core::ffi::c_double = 0.;
    let mut time10: ::core::ffi::c_double = 0.;
    let mut time11: ::core::ffi::c_double = 0.;
    let mut time12: ::core::ffi::c_double = 0.;
    let mut time13: ::core::ffi::c_double = 0.;
    let mut time14: ::core::ffi::c_double = 0.;
    let mut time15: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut po3: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut TRAN_Poisson_flag2: ::core::ffi::c_int = 0;
    let mut SucceedReadingDMfile: ::core::ffi::c_int = 0;
    let mut My_SucceedReadingDMfile: ::core::ffi::c_int = 0;
    let mut file_DFTSCF: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".DFTSCF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file_OrbOpt: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".OrbOpt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut operate: [::core::ffi::c_char; 200] = [0; 200];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut fp_DFTSCF: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_OrbOpt: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
        Allocate_Free_Band_Col(1 as ::core::ffi::c_int);
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        Allocate_Free_Band_NonCol(1 as ::core::ffi::c_int);
    }
    if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
        'port_c_scope_19941: {
            time5 += Port_Band_DFT_Col_TRAN_Band_arguments(
                LSCF_iter,
                CGlobals::Kspace_grid1,
                CGlobals::Kspace_grid2,
                CGlobals::Kspace_grid3,
                CGlobals::SpinP_switch,
                CGlobals::H,
                CGlobals::iHNL,
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                &raw mut Eele0 as *mut ::core::ffi::c_double,
                &raw mut Eele1 as *mut ::core::ffi::c_double,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::ko,
                CGlobals::koS,
                CGlobals::EIGEN_Band,
                CGlobals::H1,
                CGlobals::S1,
                CGlobals::CDM1,
                CGlobals::EDM1,
                CGlobals::EVec1_Cx,
                CGlobals::Ss_Cx,
                CGlobals::Cs_Cx,
                CGlobals::Hs_Cx,
                CGlobals::k_op,
                CGlobals::T_k_op,
                CGlobals::T_k_ID,
                CGlobals::T_KGrids1,
                CGlobals::T_KGrids2,
                CGlobals::T_KGrids3,
                CGlobals::myworld1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
                CGlobals::MPI_CommWD1,
                CGlobals::myworld2,
                CGlobals::NPROCS_ID2,
                CGlobals::NPROCS_WD2,
                CGlobals::Comm_World2,
                CGlobals::Comm_World_StartID2,
                CGlobals::MPI_CommWD2,
            );
        }
    } else {
        'port_c_scope_19942: {
            time5 += Port_Band_DFT_NonCol_TRAN_Band_arguments(
                LSCF_iter,
                CGlobals::Kspace_grid1,
                CGlobals::Kspace_grid2,
                CGlobals::Kspace_grid3,
                CGlobals::SpinP_switch,
                CGlobals::H,
                CGlobals::iHNL,
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                &raw mut Eele0 as *mut ::core::ffi::c_double,
                &raw mut Eele1 as *mut ::core::ffi::c_double,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::ko_noncol,
                CGlobals::koS,
                CGlobals::EIGEN_Band,
                CGlobals::H1,
                CGlobals::S1,
                CGlobals::rHs11_Cx,
                CGlobals::rHs22_Cx,
                CGlobals::rHs12_Cx,
                CGlobals::iHs11_Cx,
                CGlobals::iHs22_Cx,
                CGlobals::iHs12_Cx,
                CGlobals::EVec1_Cx,
                CGlobals::Ss_Cx,
                CGlobals::Cs_Cx,
                CGlobals::Hs_Cx,
                CGlobals::Ss2_Cx,
                CGlobals::Cs2_Cx,
                CGlobals::Hs2_Cx,
                CGlobals::k_op,
                CGlobals::T_k_op,
                CGlobals::T_k_ID,
                CGlobals::T_KGrids1,
                CGlobals::T_KGrids2,
                CGlobals::T_KGrids3,
                CGlobals::myworld1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
                CGlobals::MPI_CommWD1,
                CGlobals::myworld2,
                CGlobals::NPROCS_ID2,
                CGlobals::NPROCS_WD2,
                CGlobals::Comm_World2,
                CGlobals::Comm_World_StartID2,
                CGlobals::MPI_CommWD2,
            );
        }
    }
    if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
        Allocate_Free_Band_Col(2 as ::core::ffi::c_int);
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        Allocate_Free_Band_NonCol(2 as ::core::ffi::c_int);
    }
    return 0.0f64;
}
pub unsafe extern "C" fn Allocate_Free_Band_Col(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_EVec1_Cx: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_13749: {
            spinmax = CGlobals::SpinP_switch + 1 as ::core::ffi::c_int;
            CGlobals::Num_Comm_World1 = CGlobals::SpinP_switch + 1 as ::core::ffi::c_int;
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_13753: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_15996: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = 2 as ::core::ffi::c_int * CGlobals::n;
            CGlobals::is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::order_GA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::My_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ko = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::koS = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::size_H1 = Port_Get_OneD_HS_Col_TRAN_Band_arguments(
                0 as ::core::ffi::c_int,
                *CGlobals::H.offset(0 as ::core::ffi::c_int as isize),
                &raw mut tmp,
                &raw mut tmp1,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::My_NZeros,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
            );
            CGlobals::H1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::S1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::CDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::EDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::k_op = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Kspace_grid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_13770: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_15732: {
                        let fresh0 = &raw mut *CGlobals::k_op.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::Kspace_grid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_15734: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_15738: {
                                    let fresh1 = &raw mut *(*CGlobals::k_op.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(CGlobals::Kspace_grid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_13771: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_15677: {
                        'port_c_scope_15678: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_15682: {
                                    'port_c_scope_15683: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_15687: {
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
            'port_c_scope_13772: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_15526: {
                        'port_c_scope_15527: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_15531: {
                                    'port_c_scope_15532: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_15536: {
                                                if *(*(*CGlobals::k_op.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_15539: {
                                                        k_inversion(
                                                            i,
                                                            j,
                                                            k,
                                                            CGlobals::Kspace_grid1,
                                                            CGlobals::Kspace_grid2,
                                                            CGlobals::Kspace_grid3,
                                                            &raw mut ii,
                                                            &raw mut ij,
                                                            &raw mut ik,
                                                        );
                                                        if i == ii && j == ij && k == ik {
                                                            'port_c_scope_15543: {
                                                                *(*(*CGlobals::k_op
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_15544: {
                                                                *(*(*CGlobals::k_op
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    2 as ::core::ffi::c_int;
                                                                *(*(*CGlobals::k_op
                                                                    .offset(ii as isize))
                                                                .offset(ij as isize))
                                                                .offset(ik as isize) =
                                                                    0 as ::core::ffi::c_int;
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
            'port_c_scope_13774: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_15464: {
                        'port_c_scope_15465: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_15469: {
                                    'port_c_scope_15470: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_15474: {
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*CGlobals::k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_15477: {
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
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_KGrids2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_KGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_k_op = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::T_k_ID = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_13780: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_15383: {
                        let fresh2 = &raw mut *CGlobals::T_k_ID.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::T_knum as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::EIGEN_Band = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(spinmax as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_13782: {
                i = 0 as ::core::ffi::c_int;
                while i < spinmax {
                    'port_c_scope_15277: {
                        let fresh3 = &raw mut *CGlobals::EIGEN_Band.offset(i as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::T_knum as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_15279: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::T_knum {
                                'port_c_scope_15283: {
                                    let fresh4 = &raw mut *(*CGlobals::EIGEN_Band
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh4 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_15285: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::n + 1 as ::core::ffi::c_int {
                                            *(*(*CGlobals::EIGEN_Band.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize) = 1.0e+5f64;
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
            if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                'port_c_scope_15221: {
                    CGlobals::H_Band_Col = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_15223: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_15227: {
                                let fresh5 = &raw mut *CGlobals::H_Band_Col.offset(j as isize);
                                *fresh5 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            j += 1;
                        }
                    }
                }
            }
            CGlobals::NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD1 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid0,
                numprocs0,
                CGlobals::Num_Comm_World1,
                &raw mut CGlobals::myworld1,
                CGlobals::MPI_CommWD1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut myid1,
            );
            if CGlobals::T_knum <= numprocs1 {
                CGlobals::Num_Comm_World2 = CGlobals::T_knum;
            } else {
                CGlobals::Num_Comm_World2 = numprocs1;
            }
            CGlobals::NPROCS_ID2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD2 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                myid1,
                numprocs1,
                CGlobals::Num_Comm_World2,
                &raw mut CGlobals::myworld2,
                CGlobals::MPI_CommWD2,
                CGlobals::NPROCS_ID2,
                CGlobals::Comm_World2,
                CGlobals::NPROCS_WD2,
                CGlobals::Comm_World_StartID2,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                &raw mut numprocs2,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                &raw mut myid2,
            );
            let mut av_num: ::core::ffi::c_double = 0.;
            let mut ke: ::core::ffi::c_int = 0;
            let mut ks: ::core::ffi::c_int = 0;
            let mut n3: ::core::ffi::c_int = 0;
            n3 = CGlobals::n;
            av_num = n3 as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
            ke = (av_num * (myid2 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            ks = (av_num * myid2 as ::core::ffi::c_double) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            if myid1 == 0 as ::core::ffi::c_int {
                ks = 1 as ::core::ffi::c_int;
            }
            if myid1 == numprocs2 - 1 as ::core::ffi::c_int {
                ke = n3;
            }
            k = ke - ks + 2 as ::core::ffi::c_int;
            CGlobals::EVec1_Cx = malloc(
                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(spinmax as size_t),
            ) as *mut *mut dcomplex;
            'port_c_scope_13811: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_14887: {
                        let fresh6 = &raw mut *CGlobals::EVec1_Cx.offset(spin as isize);
                        *fresh6 = malloc(
                            (::core::mem::size_of::<dcomplex>() as size_t)
                                .wrapping_mul(k as size_t)
                                .wrapping_mul(n3 as size_t),
                        ) as *mut dcomplex;
                    }
                    spin += 1;
                }
            }
            size_EVec1_Cx = spinmax * k * n3;
            CGlobals::np_cols = sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols -= 1;
                if !(CGlobals::np_cols >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows = numprocs2 / CGlobals::np_cols;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows > CGlobals::n
                || nblk_m * CGlobals::np_cols > CGlobals::n)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_14802: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow = myid2 / CGlobals::np_cols;
            CGlobals::my_pcol = myid2 % CGlobals::np_cols;
            CGlobals::na_rows = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_prow,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows,
            );
            CGlobals::na_cols = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_pcol,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols,
            );
            CGlobals::bhandle2 =
                Csys2blacs_handle(*CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize));
            CGlobals::ictxt2 = CGlobals::bhandle2;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt2,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows,
                CGlobals::np_cols,
            );
            CGlobals::Ss_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::Hs_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            CGlobals::Cs_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max as size_t)
                    .wrapping_mul(CGlobals::na_cols_max as size_t),
            ) as *mut dcomplex;
            descinit_(
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_13843: {
                    PrintMemory(
                        b"Allocate_Free_Band_Col: is2\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: ie2\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: MP\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: order_GA\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int) as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: My_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: SP_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: SP_Atoms\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: ko\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: koS\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: H1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: S1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: CDM1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: EDM1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: ko_op\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::Kspace_grid1 as usize)
                            .wrapping_mul(CGlobals::Kspace_grid2 as usize)
                            .wrapping_mul(CGlobals::Kspace_grid3 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: T_KGrids1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: T_KGrids2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: T_KGrids3\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: T_k_ID\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(2 as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: EIGEN_Band\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: NPROCS_ID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Comm_World1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: NPROCS_WD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Comm_World_StartID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: MPI_CommWD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: NPROCS_ID2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Comm_World2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: NPROCS_WD2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Comm_World_StartID2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: MPI_CommWD2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: EVec1_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(size_EVec1_Cx as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Ss_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Hs_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Cs_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max as usize)
                            .wrapping_mul(CGlobals::na_cols_max as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                        'port_c_scope_13879: {
                            PrintMemory(
                                b"Allocate_Free_Band_Col: H_Band_Col\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<dcomplex>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                        }
                    }
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_13199: {
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_13201: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_13714: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = 2 as ::core::ffi::c_int * CGlobals::n;
            spinmax = CGlobals::SpinP_switch + 1 as ::core::ffi::c_int;
            free(CGlobals::is2 as *mut ::core::ffi::c_void);
            free(CGlobals::ie2 as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            free(CGlobals::order_GA as *mut ::core::ffi::c_void);
            free(CGlobals::My_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_Atoms as *mut ::core::ffi::c_void);
            free(CGlobals::ko as *mut ::core::ffi::c_void);
            free(CGlobals::koS as *mut ::core::ffi::c_void);
            free(CGlobals::H1 as *mut ::core::ffi::c_void);
            free(CGlobals::S1 as *mut ::core::ffi::c_void);
            free(CGlobals::CDM1 as *mut ::core::ffi::c_void);
            free(CGlobals::EDM1 as *mut ::core::ffi::c_void);
            'port_c_scope_13217: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_13573: {
                        'port_c_scope_13574: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_13589: {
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
            free(CGlobals::T_KGrids1 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids2 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids3 as *mut ::core::ffi::c_void);
            free(CGlobals::T_k_op as *mut ::core::ffi::c_void);
            'port_c_scope_13223: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_13521: {
                        free(*CGlobals::T_k_ID.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::T_k_ID as *mut ::core::ffi::c_void);
            'port_c_scope_13225: {
                i = 0 as ::core::ffi::c_int;
                while i < spinmax {
                    'port_c_scope_13463: {
                        'port_c_scope_13464: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::T_knum {
                                'port_c_scope_13480: {
                                    free(
                                        *(*CGlobals::EIGEN_Band.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::EIGEN_Band.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::EIGEN_Band as *mut ::core::ffi::c_void);
            if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                'port_c_scope_13415: {
                    'port_c_scope_13416: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_13427: {
                                free(*CGlobals::H_Band_Col.offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(CGlobals::H_Band_Col as *mut ::core::ffi::c_void);
                }
            }
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            if CGlobals::Num_Comm_World2 <= numprocs1 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::NPROCS_ID2 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World2 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD2 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID2 as *mut ::core::ffi::c_void);
            free(CGlobals::MPI_CommWD2 as *mut ::core::ffi::c_void);
            'port_c_scope_13235: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_13334: {
                        free(*CGlobals::EVec1_Cx.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::EVec1_Cx as *mut ::core::ffi::c_void);
            if CGlobals::Num_Comm_World1 <= numprocs0 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::NPROCS_ID1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(CGlobals::MPI_CommWD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Ss_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Hs_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Cs_Cx as *mut ::core::ffi::c_void);
            Cfree_blacs_system_handle(CGlobals::bhandle2);
            Cblacs_gridexit(CGlobals::ictxt2);
        }
    }
}
pub unsafe extern "C" fn Allocate_Free_Band_NonCol(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_EVec1_Cx: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_16767: {
            spinmax = 1 as ::core::ffi::c_int;
            CGlobals::Num_Comm_World1 = 1 as ::core::ffi::c_int;
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_16771: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_19822: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = 2 as ::core::ffi::c_int * CGlobals::n;
            CGlobals::is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::order_GA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::My_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ko = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::koS = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::ko_noncol = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n2 + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::size_H1 = Port_Get_OneD_HS_Col_TRAN_Band_arguments(
                0 as ::core::ffi::c_int,
                *CGlobals::H.offset(0 as ::core::ffi::c_int as isize),
                &raw mut tmp,
                &raw mut tmp1,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::My_NZeros,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
            );
            CGlobals::H1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::S1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::k_op = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Kspace_grid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_16787: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_19567: {
                        let fresh7 = &raw mut *CGlobals::k_op.offset(i as isize);
                        *fresh7 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::Kspace_grid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_19569: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_19573: {
                                    let fresh8 = &raw mut *(*CGlobals::k_op.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh8 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(CGlobals::Kspace_grid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_16788: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_19512: {
                        'port_c_scope_19513: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_19517: {
                                    'port_c_scope_19518: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_19522: {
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
            'port_c_scope_16789: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_19362: {
                        'port_c_scope_19363: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_19367: {
                                    'port_c_scope_19368: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_19372: {
                                                if *(*(*CGlobals::k_op.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_19375: {
                                                        k_inversion(
                                                            i,
                                                            j,
                                                            k,
                                                            CGlobals::Kspace_grid1,
                                                            CGlobals::Kspace_grid2,
                                                            CGlobals::Kspace_grid3,
                                                            &raw mut ii,
                                                            &raw mut ij,
                                                            &raw mut ik,
                                                        );
                                                        if i == ii && j == ij && k == ik {
                                                            'port_c_scope_19379: {
                                                                *(*(*CGlobals::k_op
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_19380: {
                                                                *(*(*CGlobals::k_op
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                                *(*(*CGlobals::k_op
                                                                    .offset(ii as isize))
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
            'port_c_scope_16791: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_19300: {
                        'port_c_scope_19301: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_19305: {
                                    'port_c_scope_19306: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_19310: {
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*CGlobals::k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_19313: {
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
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_KGrids2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_KGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_k_op = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::T_k_ID = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_16797: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_19219: {
                        let fresh9 = &raw mut *CGlobals::T_k_ID.offset(i as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::T_knum as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::EIGEN_Band = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(spinmax as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_16799: {
                i = 0 as ::core::ffi::c_int;
                while i < spinmax {
                    'port_c_scope_19113: {
                        let fresh10 = &raw mut *CGlobals::EIGEN_Band.offset(i as isize);
                        *fresh10 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::T_knum as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_19115: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::T_knum {
                                'port_c_scope_19119: {
                                    let fresh11 = &raw mut *(*CGlobals::EIGEN_Band
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh11 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::n2 + 1 as ::core::ffi::c_int) as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_19121: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::n + 1 as ::core::ffi::c_int {
                                            *(*(*CGlobals::EIGEN_Band.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize) = 1.0e+5f64;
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
            if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                'port_c_scope_19057: {
                    CGlobals::S_Band = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_19059: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_19063: {
                                let fresh12 = &raw mut *CGlobals::S_Band.offset(i as isize);
                                *fresh12 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            i += 1;
                        }
                    }
                }
            }
            CGlobals::NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD1 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid0,
                numprocs0,
                CGlobals::Num_Comm_World1,
                &raw mut CGlobals::myworld1,
                CGlobals::MPI_CommWD1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut myid1,
            );
            if CGlobals::T_knum <= numprocs1 {
                CGlobals::Num_Comm_World2 = CGlobals::T_knum;
            } else {
                CGlobals::Num_Comm_World2 = numprocs1;
            }
            CGlobals::NPROCS_ID2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD2 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                myid1,
                numprocs1,
                CGlobals::Num_Comm_World2,
                &raw mut CGlobals::myworld2,
                CGlobals::MPI_CommWD2,
                CGlobals::NPROCS_ID2,
                CGlobals::Comm_World2,
                CGlobals::NPROCS_WD2,
                CGlobals::Comm_World_StartID2,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                &raw mut numprocs2,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                &raw mut myid2,
            );
            let mut av_num: ::core::ffi::c_double = 0.;
            let mut ke: ::core::ffi::c_int = 0;
            let mut ks: ::core::ffi::c_int = 0;
            let mut n3: ::core::ffi::c_int = 0;
            n3 = CGlobals::n2;
            av_num = n3 as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
            ke = (av_num * (myid2 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            ks = (av_num * myid2 as ::core::ffi::c_double) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            if myid1 == 0 as ::core::ffi::c_int {
                ks = 1 as ::core::ffi::c_int;
            }
            if myid1 == numprocs2 - 1 as ::core::ffi::c_int {
                ke = n3;
            }
            k = ke - ks + 2 as ::core::ffi::c_int;
            CGlobals::EVec1_Cx = malloc(
                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(spinmax as size_t),
            ) as *mut *mut dcomplex;
            'port_c_scope_16828: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_18724: {
                        let fresh13 = &raw mut *CGlobals::EVec1_Cx.offset(spin as isize);
                        *fresh13 = malloc(
                            (::core::mem::size_of::<dcomplex>() as size_t)
                                .wrapping_mul(k as size_t)
                                .wrapping_mul(n3 as size_t),
                        ) as *mut dcomplex;
                    }
                    spin += 1;
                }
            }
            size_EVec1_Cx = spinmax * k * n3;
            CGlobals::np_cols = sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols -= 1;
                if !(CGlobals::np_cols >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows = numprocs2 / CGlobals::np_cols;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows > CGlobals::n
                || nblk_m * CGlobals::np_cols > CGlobals::n)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_18641: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow = myid2 / CGlobals::np_cols;
            CGlobals::my_pcol = myid2 % CGlobals::np_cols;
            CGlobals::na_rows = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_prow,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows,
            );
            CGlobals::na_cols = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_pcol,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols,
            );
            CGlobals::bhandle2 =
                Csys2blacs_handle(*CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize));
            CGlobals::ictxt2 = CGlobals::bhandle2;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt2,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows,
                CGlobals::np_cols,
            );
            CGlobals::Ss_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::Hs_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            CGlobals::Cs_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max as size_t)
                    .wrapping_mul(CGlobals::na_cols_max as size_t),
            ) as *mut dcomplex;
            CGlobals::rHs11_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::rHs12_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::rHs22_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::iHs11_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::iHs12_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::iHs22_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            descinit_(
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            let mut nblk_m2: ::core::ffi::c_int = 0;
            CGlobals::np_cols2 = sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols2 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols2 -= 1;
                if !(CGlobals::np_cols2 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows2 = numprocs2 / CGlobals::np_cols2;
            nblk_m2 = CGlobals::NBLK;
            while (nblk_m2 * CGlobals::np_rows2 > CGlobals::n2
                || nblk_m2 * CGlobals::np_cols2 > CGlobals::n2)
                && nblk_m2 > 1 as ::core::ffi::c_int
            {
                'port_c_scope_18201: {
                    nblk_m2 /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m2 < 1 as ::core::ffi::c_int {
                nblk_m2 = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow2 = myid2 / CGlobals::np_cols2;
            CGlobals::my_pcol2 = myid2 % CGlobals::np_cols2;
            CGlobals::na_rows2 = numroc_(
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::my_prow2,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows2,
            );
            CGlobals::na_cols2 = numroc_(
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::my_pcol2,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols2,
            );
            CGlobals::bhandle1_2 =
                Csys2blacs_handle(*CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize));
            CGlobals::ictxt1_2 = CGlobals::bhandle1_2;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_2,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows2,
                CGlobals::np_cols2,
            );
            CGlobals::Hs2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                    .wrapping_mul(CGlobals::na_cols2 as size_t),
            ) as *mut dcomplex;
            CGlobals::Ss2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                    .wrapping_mul(CGlobals::na_cols2 as size_t),
            ) as *mut dcomplex;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            CGlobals::Cs2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max2 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max2 as size_t),
            ) as *mut dcomplex;
            descinit_(
                &raw mut CGlobals::descH2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descS2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            if CGlobals::GB_switch != 0 {
                'port_c_scope_17786: {
                    CGlobals::koSU = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::koSL = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::SU_Band = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_17790: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_17843: {
                                let fresh14 = &raw mut *CGlobals::SU_Band.offset(i as isize);
                                *fresh14 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            i += 1;
                        }
                    }
                    CGlobals::SL_Band = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_17792: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_17796: {
                                let fresh15 = &raw mut *CGlobals::SL_Band.offset(i as isize);
                                *fresh15 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            i += 1;
                        }
                    }
                }
            }
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_16890: {
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: is2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: ie2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: MP\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: order_GA\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int) as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: My_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: SP_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: SP_Atoms\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: ko\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: koS\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: ko_noncol\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n2 + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: H1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: S1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: ko_op\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::Kspace_grid1 as usize)
                            .wrapping_mul(CGlobals::Kspace_grid2 as usize)
                            .wrapping_mul(CGlobals::Kspace_grid3 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: T_KGrids1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: T_KGrids2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: T_KGrids3\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: T_k_ID\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(2 as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: EIGEN_Band\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            .wrapping_mul((CGlobals::n2 + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: NPROCS_ID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Comm_World1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: NPROCS_WD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Comm_World_StartID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: MPI_CommWD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: NPROCS_ID2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Comm_World2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: NPROCS_WD2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Comm_World_StartID2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: MPI_CommWD2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: EVec1_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(size_EVec1_Cx as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Ss_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Hs_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Cs_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max as usize)
                            .wrapping_mul(CGlobals::na_cols_max as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: rHs11_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: rHs12_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: rHs22_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: iHs11_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: iHs12_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: iHs22_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Hs2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows2 as usize)
                            .wrapping_mul(CGlobals::na_cols2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Ss2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows2 as usize)
                            .wrapping_mul(CGlobals::na_cols2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Cs2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max2 as usize)
                            .wrapping_mul(CGlobals::na_cols_max2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    if CGlobals::GB_switch != 0 {
                        'port_c_scope_16934: {
                            PrintMemory(
                                b"Allocate_Free_Band_NonCol: koSU\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                            PrintMemory(
                                b"Allocate_Free_Band_NonCol: koSL\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                            PrintMemory(
                                b"Allocate_Free_Band_NonCol: SU_Band\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                            PrintMemory(
                                b"Allocate_Free_Band_NonCol: SL_Band\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                        }
                    }
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_16077: {
            spinmax = 1 as ::core::ffi::c_int;
            CGlobals::Num_Comm_World1 = 1 as ::core::ffi::c_int;
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_16081: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_16726: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            free(CGlobals::is2 as *mut ::core::ffi::c_void);
            free(CGlobals::ie2 as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            free(CGlobals::order_GA as *mut ::core::ffi::c_void);
            free(CGlobals::My_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_Atoms as *mut ::core::ffi::c_void);
            free(CGlobals::ko as *mut ::core::ffi::c_void);
            free(CGlobals::koS as *mut ::core::ffi::c_void);
            free(CGlobals::ko_noncol as *mut ::core::ffi::c_void);
            free(CGlobals::H1 as *mut ::core::ffi::c_void);
            free(CGlobals::S1 as *mut ::core::ffi::c_void);
            'port_c_scope_16094: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_16603: {
                        'port_c_scope_16604: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_16619: {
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
            free(CGlobals::T_KGrids1 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids2 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids3 as *mut ::core::ffi::c_void);
            free(CGlobals::T_k_op as *mut ::core::ffi::c_void);
            'port_c_scope_16100: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_16551: {
                        free(*CGlobals::T_k_ID.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::T_k_ID as *mut ::core::ffi::c_void);
            'port_c_scope_16102: {
                i = 0 as ::core::ffi::c_int;
                while i < spinmax {
                    'port_c_scope_16493: {
                        'port_c_scope_16494: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::T_knum {
                                'port_c_scope_16509: {
                                    free(
                                        *(*CGlobals::EIGEN_Band.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::EIGEN_Band.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::EIGEN_Band as *mut ::core::ffi::c_void);
            if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                'port_c_scope_16447: {
                    'port_c_scope_16448: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_16459: {
                                free(*CGlobals::S_Band.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::S_Band as *mut ::core::ffi::c_void);
                }
            }
            free(CGlobals::Ss_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Hs_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Cs_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::rHs11_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::rHs12_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::rHs22_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::iHs11_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::iHs12_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::iHs22_Cx as *mut ::core::ffi::c_void);
            Cfree_blacs_system_handle(CGlobals::bhandle2);
            Cblacs_gridexit(CGlobals::ictxt2);
            free(CGlobals::Hs2_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Ss2_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Cs2_Cx as *mut ::core::ffi::c_void);
            Cfree_blacs_system_handle(CGlobals::bhandle1_2);
            Cblacs_gridexit(CGlobals::ictxt1_2);
            'port_c_scope_16121: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_16332: {
                        free(*CGlobals::EVec1_Cx.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::EVec1_Cx as *mut ::core::ffi::c_void);
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            if CGlobals::Num_Comm_World2 <= numprocs1 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::MPI_CommWD2 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID2 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD2 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World2 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_ID2 as *mut ::core::ffi::c_void);
            if CGlobals::Num_Comm_World2 <= numprocs1 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::MPI_CommWD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_ID1 as *mut ::core::ffi::c_void);
            if CGlobals::GB_switch != 0 {
                'port_c_scope_16138: {
                    free(CGlobals::koSU as *mut ::core::ffi::c_void);
                    free(CGlobals::koSL as *mut ::core::ffi::c_void);
                    'port_c_scope_16141: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_16186: {
                                free(*CGlobals::SU_Band.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::SU_Band as *mut ::core::ffi::c_void);
                    'port_c_scope_16143: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_16154: {
                                free(*CGlobals::SL_Band.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::SL_Band as *mut ::core::ffi::c_void);
                }
            }
        }
    }
}
pub unsafe extern "C" fn Allocate_Free_GridData(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_20544: {
            CGlobals::ReVk = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_20546: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::My_Max_NumGridB {
                    *CGlobals::ReVk.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            CGlobals::ImVk = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_20548: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::My_Max_NumGridB {
                    *CGlobals::ImVk.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            if CGlobals::Mixing_switch == 3 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 4 as ::core::ffi::c_int
            {
                'port_c_scope_20745: {
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                        spinmax = 1 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                        spinmax = 2 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        spinmax = 3 as ::core::ffi::c_int;
                    }
                    CGlobals::ReRhoAtomk = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_20748: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::My_Max_NumGridB {
                            *CGlobals::ReRhoAtomk.offset(i as isize) = 0.0f64;
                            i += 1;
                        }
                    }
                    CGlobals::ImRhoAtomk = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_20750: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::My_Max_NumGridB {
                            *CGlobals::ImRhoAtomk.offset(i as isize) = 0.0f64;
                            i += 1;
                        }
                    }
                    CGlobals::ReRhok = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_20752: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_21021: {
                                let fresh16 = &raw mut *CGlobals::ReRhok.offset(m as isize);
                                *fresh16 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(spinmax as size_t),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_21023: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_21027: {
                                            let fresh17 = &raw mut *(*CGlobals::ReRhok
                                                .offset(m as isize))
                                            .offset(spin as isize);
                                            *fresh17 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::My_Max_NumGridB as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            'port_c_scope_21029: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::My_Max_NumGridB {
                                                    *(*(*CGlobals::ReRhok.offset(m as isize))
                                                        .offset(spin as isize))
                                                    .offset(i as isize) = 0.0f64;
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                            m += 1;
                        }
                    }
                    CGlobals::ImRhok = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_20754: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_20915: {
                                let fresh18 = &raw mut *CGlobals::ImRhok.offset(m as isize);
                                *fresh18 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(spinmax as size_t),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_20917: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_20921: {
                                            let fresh19 = &raw mut *(*CGlobals::ImRhok
                                                .offset(m as isize))
                                            .offset(spin as isize);
                                            *fresh19 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::My_Max_NumGridB as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            'port_c_scope_20923: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::My_Max_NumGridB {
                                                    *(*(*CGlobals::ImRhok.offset(m as isize))
                                                        .offset(spin as isize))
                                                    .offset(i as isize) = 0.0f64;
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                            m += 1;
                        }
                    }
                    CGlobals::Residual_ReRhok = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(spinmax as size_t),
                    )
                        as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_20756: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_20839: {
                                let fresh20 =
                                    &raw mut *CGlobals::Residual_ReRhok.offset(spin as isize);
                                *fresh20 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(CGlobals::My_NumGridB_CB as size_t)
                                        .wrapping_mul(
                                            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_20841: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::My_NumGridB_CB
                                        * CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                    {
                                        *(*CGlobals::Residual_ReRhok.offset(spin as isize))
                                            .offset(i as isize) = 0.0f64;
                                        i += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    CGlobals::Residual_ImRhok = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(spinmax as size_t),
                    )
                        as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_20758: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_20762: {
                                let fresh21 =
                                    &raw mut *CGlobals::Residual_ImRhok.offset(spin as isize);
                                *fresh21 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(CGlobals::My_NumGridB_CB as size_t)
                                        .wrapping_mul(
                                            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_20764: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::My_NumGridB_CB
                                        * CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                    {
                                        *(*CGlobals::Residual_ImRhok.offset(spin as isize))
                                            .offset(i as isize) = 0.0f64;
                                        i += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                }
            }
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_20558: {
                    PrintMemory(
                        b"Allocate_Free_GridData: ReVk\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ImVk\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ReRhoAtomk\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ImRhoAtomk\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ReRhok\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ImRhok\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: Residual_ReRhok\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::My_NumGridB_CB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: Residual_ImRhok\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::My_NumGridB_CB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_20284: {
            free(CGlobals::ReVk as *mut ::core::ffi::c_void);
            free(CGlobals::ImVk as *mut ::core::ffi::c_void);
            if CGlobals::Mixing_switch == 3 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 4 as ::core::ffi::c_int
            {
                'port_c_scope_20289: {
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                        spinmax = 1 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                        spinmax = 2 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        spinmax = 3 as ::core::ffi::c_int;
                    }
                    free(CGlobals::ReRhoAtomk as *mut ::core::ffi::c_void);
                    free(CGlobals::ImRhoAtomk as *mut ::core::ffi::c_void);
                    'port_c_scope_20293: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_20431: {
                                'port_c_scope_20432: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_20447: {
                                            free(
                                                *(*CGlobals::ReRhok.offset(m as isize))
                                                    .offset(spin as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        spin += 1;
                                    }
                                }
                                free(*CGlobals::ReRhok.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::ReRhok as *mut ::core::ffi::c_void);
                    'port_c_scope_20295: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_20370: {
                                'port_c_scope_20371: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_20387: {
                                            free(
                                                *(*CGlobals::ImRhok.offset(m as isize))
                                                    .offset(spin as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        spin += 1;
                                    }
                                }
                                free(*CGlobals::ImRhok.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::ImRhok as *mut ::core::ffi::c_void);
                    'port_c_scope_20297: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_20341: {
                                free(*CGlobals::Residual_ReRhok.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::Residual_ReRhok as *mut ::core::ffi::c_void);
                    'port_c_scope_20299: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_20310: {
                                free(*CGlobals::Residual_ImRhok.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::Residual_ImRhok as *mut ::core::ffi::c_void);
                }
            }
        }
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_min: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_max: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut H_Band_Col: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut S_Band: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut koSU: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut koSL: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SU_Band: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SL_Band: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ReVk: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ImVk: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ReRhoAtomk: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ImRhoAtomk: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ReRhok: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ImRhok: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ReRhok: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ImRhok: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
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
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut init_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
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
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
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
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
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
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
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
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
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
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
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
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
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
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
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
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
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
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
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
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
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
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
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
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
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
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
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
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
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
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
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
        pub(super) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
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
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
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
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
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
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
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
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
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
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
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
    pub(super) static mut NBLK: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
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
        pub(super) static mut nblk2: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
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
        pub(super) static mut Cs_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ss_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hs_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rHs22_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHs11_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHs12_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHs22_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rHs11_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rHs12_Re: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDM1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EDM1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PDM1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Work1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EVec1_NonCol: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EVec1_Re: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut S1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EIGEN_Band: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SP_NZeros: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut is2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ie2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MP: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut order_GA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NZeros: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut size_H1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD1: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD2: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_k_op: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_k_ID: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k_op: *mut *mut *mut ::core::ffi::c_int;
    }
    pub static mut rHs11_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut rHs22_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut rHs12_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut iHs11_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut iHs22_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut iHs12_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    unsafe extern "C" {
        pub(super) static mut Hs2_Cx: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Cs2_Cx: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ss2_Cx: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Hs_Cx: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ss_Cx: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Cs_Cx: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EVec1_Cx: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut T_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ko_noncol: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut koS: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ko: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ko_col: *mut *mut ::core::ffi::c_double;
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
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}

/// Rust-only explicit failing boundary: TRAN_Band.c calls Band_DFT_Col with 43 arguments (line 107); the reference declares 44.
/// It reports the original defect and never returns a value. Port_Band_DFT_Col_TRAN_Band_arguments
/// is its weak alias; a strong definition (test double) takes precedence.
#[no_mangle]
unsafe extern "C" fn Port_Band_DFT_Col_TRAN_Band_arguments_boundary(
    Port_a0: ::core::ffi::c_int,
    Port_a1: ::core::ffi::c_int,
    Port_a2: ::core::ffi::c_int,
    Port_a3: ::core::ffi::c_int,
    Port_a4: ::core::ffi::c_int,
    Port_a5: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a6: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a7: *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a8: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a9: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a10: *mut ::core::ffi::c_double,
    Port_a11: *mut ::core::ffi::c_double,
    Port_a12: *mut ::core::ffi::c_int,
    Port_a13: *mut ::core::ffi::c_int,
    Port_a14: *mut ::core::ffi::c_double,
    Port_a15: *mut ::core::ffi::c_double,
    Port_a16: *mut *mut *mut ::core::ffi::c_double,
    Port_a17: *mut ::core::ffi::c_double,
    Port_a18: *mut ::core::ffi::c_double,
    Port_a19: *mut ::core::ffi::c_double,
    Port_a20: *mut ::core::ffi::c_double,
    Port_a21: *mut *mut dcomplex,
    Port_a22: *mut dcomplex,
    Port_a23: *mut dcomplex,
    Port_a24: *mut dcomplex,
    Port_a25: *mut *mut *mut ::core::ffi::c_int,
    Port_a26: *mut ::core::ffi::c_int,
    Port_a27: *mut *mut ::core::ffi::c_int,
    Port_a28: *mut ::core::ffi::c_double,
    Port_a29: *mut ::core::ffi::c_double,
    Port_a30: *mut ::core::ffi::c_double,
    Port_a31: ::core::ffi::c_int,
    Port_a32: *mut ::core::ffi::c_int,
    Port_a33: *mut ::core::ffi::c_int,
    Port_a34: *mut ::core::ffi::c_int,
    Port_a35: *mut ::core::ffi::c_int,
    Port_a36: *mut MPI_Comm,
    Port_a37: ::core::ffi::c_int,
    Port_a38: *mut ::core::ffi::c_int,
    Port_a39: *mut ::core::ffi::c_int,
    Port_a40: *mut ::core::ffi::c_int,
    Port_a41: *mut ::core::ffi::c_int,
    Port_a42: *mut MPI_Comm,
) -> ::core::ffi::c_double {
    crate::port_boundary::Port_unported(
        "TRAN_Band.c calls Band_DFT_Col with 43 arguments (line 107); the reference declares 44",
    )
}
::core::arch::global_asm!(
    ".weak Port_Band_DFT_Col_TRAN_Band_arguments",
    ".type Port_Band_DFT_Col_TRAN_Band_arguments, @function",
    ".set Port_Band_DFT_Col_TRAN_Band_arguments, {0}",
    sym Port_Band_DFT_Col_TRAN_Band_arguments_boundary,
);

/// Rust-only explicit failing boundary: TRAN_Band.c calls Band_DFT_NonCol with 50 arguments (line 134); the reference declares 47.
/// It reports the original defect and never returns a value. Port_Band_DFT_NonCol_TRAN_Band_arguments
/// is its weak alias; a strong definition (test double) takes precedence.
#[no_mangle]
unsafe extern "C" fn Port_Band_DFT_NonCol_TRAN_Band_arguments_boundary(
    Port_a0: ::core::ffi::c_int,
    Port_a1: ::core::ffi::c_int,
    Port_a2: ::core::ffi::c_int,
    Port_a3: ::core::ffi::c_int,
    Port_a4: ::core::ffi::c_int,
    Port_a5: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a6: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a7: *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a8: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a9: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a10: *mut ::core::ffi::c_double,
    Port_a11: *mut ::core::ffi::c_double,
    Port_a12: *mut ::core::ffi::c_int,
    Port_a13: *mut ::core::ffi::c_int,
    Port_a14: *mut ::core::ffi::c_double,
    Port_a15: *mut ::core::ffi::c_double,
    Port_a16: *mut *mut *mut ::core::ffi::c_double,
    Port_a17: *mut ::core::ffi::c_double,
    Port_a18: *mut ::core::ffi::c_double,
    Port_a19: *mut dcomplex,
    Port_a20: *mut dcomplex,
    Port_a21: *mut dcomplex,
    Port_a22: *mut dcomplex,
    Port_a23: *mut dcomplex,
    Port_a24: *mut dcomplex,
    Port_a25: *mut *mut dcomplex,
    Port_a26: *mut dcomplex,
    Port_a27: *mut dcomplex,
    Port_a28: *mut dcomplex,
    Port_a29: *mut dcomplex,
    Port_a30: *mut dcomplex,
    Port_a31: *mut dcomplex,
    Port_a32: *mut *mut *mut ::core::ffi::c_int,
    Port_a33: *mut ::core::ffi::c_int,
    Port_a34: *mut *mut ::core::ffi::c_int,
    Port_a35: *mut ::core::ffi::c_double,
    Port_a36: *mut ::core::ffi::c_double,
    Port_a37: *mut ::core::ffi::c_double,
    Port_a38: ::core::ffi::c_int,
    Port_a39: *mut ::core::ffi::c_int,
    Port_a40: *mut ::core::ffi::c_int,
    Port_a41: *mut ::core::ffi::c_int,
    Port_a42: *mut ::core::ffi::c_int,
    Port_a43: *mut MPI_Comm,
    Port_a44: ::core::ffi::c_int,
    Port_a45: *mut ::core::ffi::c_int,
    Port_a46: *mut ::core::ffi::c_int,
    Port_a47: *mut ::core::ffi::c_int,
    Port_a48: *mut ::core::ffi::c_int,
    Port_a49: *mut MPI_Comm,
) -> ::core::ffi::c_double {
    crate::port_boundary::Port_unported(
        "TRAN_Band.c calls Band_DFT_NonCol with 50 arguments (line 134); the reference declares 47",
    )
}
::core::arch::global_asm!(
    ".weak Port_Band_DFT_NonCol_TRAN_Band_arguments",
    ".type Port_Band_DFT_NonCol_TRAN_Band_arguments, @function",
    ".set Port_Band_DFT_NonCol_TRAN_Band_arguments, {0}",
    sym Port_Band_DFT_NonCol_TRAN_Band_arguments_boundary,
);

/// Rust-only explicit failing boundary: TRAN_Band.c calls Get_OneD_HS_Col with 9 arguments (lines 214, 598); the reference declares 8.
/// It reports the original defect and never returns a value. Port_Get_OneD_HS_Col_TRAN_Band_arguments
/// is its weak alias; a strong definition (test double) takes precedence.
#[no_mangle]
unsafe extern "C" fn Port_Get_OneD_HS_Col_TRAN_Band_arguments_boundary(
    Port_a0: ::core::ffi::c_int,
    Port_a1: *mut *mut *mut *mut ::core::ffi::c_double,
    Port_a2: *mut ::core::ffi::c_double,
    Port_a3: *mut ::core::ffi::c_double,
    Port_a4: *mut ::core::ffi::c_int,
    Port_a5: *mut ::core::ffi::c_int,
    Port_a6: *mut ::core::ffi::c_int,
    Port_a7: *mut ::core::ffi::c_int,
    Port_a8: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    crate::port_boundary::Port_unported("TRAN_Band.c calls Get_OneD_HS_Col with 9 arguments (lines 214, 598); the reference declares 8")
}
::core::arch::global_asm!(
    ".weak Port_Get_OneD_HS_Col_TRAN_Band_arguments",
    ".type Port_Get_OneD_HS_Col_TRAN_Band_arguments, @function",
    ".set Port_Get_OneD_HS_Col_TRAN_Band_arguments, {0}",
    sym Port_Get_OneD_HS_Col_TRAN_Band_arguments_boundary,
);

// Rust-only optional test access (feature port-test-probes): a C symbol
// Port_<module>_<function> for each original external function, which keeps
// Rust module linkage above.
#[cfg(feature = "port-test-probes")]
pub mod Port_test_probe {
    use super::*;
    #[no_mangle]
    pub unsafe extern "C" fn Port_TRAN_Band_TRAN_Band() -> ::core::ffi::c_double {
        super::TRAN_Band()
    }
    #[no_mangle]
    pub unsafe extern "C" fn Port_TRAN_Band_Allocate_Free_Band_Col(todo_flag: ::core::ffi::c_int) {
        super::Allocate_Free_Band_Col(todo_flag)
    }
    #[no_mangle]
    pub unsafe extern "C" fn Port_TRAN_Band_Allocate_Free_Band_NonCol(
        todo_flag: ::core::ffi::c_int,
    ) {
        super::Allocate_Free_Band_NonCol(todo_flag)
    }
    #[no_mangle]
    pub unsafe extern "C" fn Port_TRAN_Band_Allocate_Free_GridData(todo_flag: ::core::ffi::c_int) {
        super::Allocate_Free_GridData(todo_flag)
    }
}
