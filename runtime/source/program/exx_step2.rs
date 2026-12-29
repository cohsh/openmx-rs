// Original source: source/exx_step2.c.
// /*----------------------------------------------------------------------
//   exx_step2.c
// ----------------------------------------------------------------------*/
//
// The fixed reference lacks LIBERI. Use the same external ABI as Step 1.
// Without it EXX_Step2 is a weak symbol for an explicit failing boundary.
#![allow(clippy::missing_safety_doc)]
#[cfg(feature = "liberi")]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn clock() -> clock_t;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Iprobe(
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        flag: *mut ::core::ffi::c_int,
        status: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
    fn MPI_Recv(
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        status: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
    fn MPI_Send(
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        dest: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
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
    fn EXX_CacheDir(self_0: *const EXX_t) -> *const ::core::ffi::c_char;
    fn EXX_Log_Print(fmt: *const ::core::ffi::c_char, ...);
    fn EXX_Log_Message(message: *const ::core::ffi::c_char);
    fn EXX_Log_Trace_Integer(key: *const ::core::ffi::c_char, val: ::core::ffi::c_int);
    fn EXX_Log_Trace_Double(key: *const ::core::ffi::c_char, val: ::core::ffi::c_double);
    fn EXX_File_Overlap_Read(
        ndglf: ::core::ffi::c_int,
        nbmax: ::core::ffi::c_int,
        jmax: ::core::ffi::c_int,
        iop: ::core::ffi::c_int,
        buf: *mut ::core::ffi::c_double,
        path: *const ::core::ffi::c_char,
    );
    fn EXX_File_ERI_Create(exx: *const EXX_t);
    fn EXX_File_ERI_Write(
        exx: *const EXX_t,
        eri: *const ::core::ffi::c_double,
        iop1: ::core::ffi::c_int,
        iop2: ::core::ffi::c_int,
        nb1: ::core::ffi::c_int,
        nb2: ::core::ffi::c_int,
        nb3: ::core::ffi::c_int,
        nb4: ::core::ffi::c_int,
        nrn: ::core::ffi::c_int,
        iRd: *const ::core::ffi::c_int,
    );
    fn EXX_Index_Cmp_OP(
        iatom1: ::core::ffi::c_int,
        iatom2: ::core::ffi::c_int,
        iatom3: ::core::ffi::c_int,
        iatom4: ::core::ffi::c_int,
        icell1: ::core::ffi::c_int,
        icell2: ::core::ffi::c_int,
        icell3: ::core::ffi::c_int,
        nshell_op: ::core::ffi::c_int,
        nshell_ep: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EXX_Index_Cell2Cartesian(
        icell: ::core::ffi::c_int,
        nshell: ::core::ffi::c_int,
        pvec: *const ::core::ffi::c_double,
        c: *mut ::core::ffi::c_double,
    );
    fn EXX_Vector_Distance(
        v: *const ::core::ffi::c_double,
        w: *const ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn EXX_Vector_F2C(
        v_c: *mut ::core::ffi::c_double,
        v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
    );
    fn EXX_Vector_F2C_Offsite(
        v_c: *mut ::core::ffi::c_double,
        v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
        icell: ::core::ffi::c_int,
        nshell: ::core::ffi::c_int,
    );
    fn EXX_Vector_C2S(
        v: *const ::core::ffi::c_double,
        r: *mut ::core::ffi::c_double,
        theta: *mut ::core::ffi::c_double,
        phi: *mut ::core::ffi::c_double,
    );
    fn EXX_Vector_PAO_Overlap(
        rc1: ::core::ffi::c_double,
        rc2: ::core::ffi::c_double,
        d: ::core::ffi::c_double,
        pair_rc: *mut ::core::ffi::c_double,
        pair_cx: *mut ::core::ffi::c_double,
    );
}
pub type size_t = usize;
pub type __clock_t = ::core::ffi::c_long;
pub type clock_t = __clock_t;
pub type EXX_t = EXX_Struct;
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Datatype = *mut ompi_datatype_t;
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
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const EXX_LOG_SWITCH: ::core::ffi::c_int = 1;
pub const EXX_PATHLEN: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const CLOCKS_PER_SEC: __clock_t = 1000000 as __clock_t;
pub const SUMSKIP_THRESHOLD: ::core::ffi::c_double = 1e-10f64;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const NRNMAX: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const NBMAX: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const DIVISION_SEQUENTIAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DIVISION_MASTERSLAVE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MS_TAG_SLAVE_STATUS: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const MS_TAG_COMMAND: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const MS_TAG_TASKID: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const MS_SLAVE_IS_BUSY: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
pub const MS_SLAVE_IS_IDLE: ::core::ffi::c_int = 102 as ::core::ffi::c_int;
pub const MS_COMMAND_TASK: ::core::ffi::c_int = 201 as ::core::ffi::c_int;
pub const MS_COMMAND_QUIT: ::core::ffi::c_int = 202 as ::core::ffi::c_int;
/// glibc's assert passes __PRETTY_FUNCTION__, which GCC spells in C as the name.
pub const __ASSERT_FUNCTION: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"EXX_Step2\0") };

#[cfg(feature = "liberi")]
use super::exx_log::NULL;
#[cfg(feature = "liberi")]
use super::exx_step1::Port_LIBERI::*;
#[cfg(feature = "liberi")]
use super::exx_step1::{EXX_ERROR, EXX_LOG_MESSAGE, EXX_LOG_TRACE_DOUBLE, EXX_LOG_TRACE_INTEGER};
#[cfg(feature = "liberi")]
const PORT_EXX_FILE: &[u8] = b"exx_step2.c\0";

#[cfg(feature = "liberi")]
unsafe extern "C" fn step2_core(
    mut exx: *const EXX_t,
    mut solver: *mut ERI_t,
    mut iop1: ::core::ffi::c_int,
    mut iop2: ::core::ffi::c_int,
    mut et1: *mut ::core::ffi::c_double,
    mut et2: *mut ::core::ffi::c_double,
    mut out_cnt1: *mut ::core::ffi::c_ulonglong,
    mut out_cnt2: *mut ::core::ffi::c_ulonglong,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut f: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iatom1: ::core::ffi::c_int = 0;
    let mut iatom2: ::core::ffi::c_int = 0;
    let mut iatom3: ::core::ffi::c_int = 0;
    let mut iatom4: ::core::ffi::c_int = 0;
    let mut icell1: ::core::ffi::c_int = 0;
    let mut icell2: ::core::ffi::c_int = 0;
    let mut icell3: ::core::ffi::c_int = 0;
    let mut ib1: ::core::ffi::c_int = 0;
    let mut ib2: ::core::ffi::c_int = 0;
    let mut ib3: ::core::ffi::c_int = 0;
    let mut ib4: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nb2: ::core::ffi::c_int = 0;
    let mut nb3: ::core::ffi::c_int = 0;
    let mut nb4: ::core::ffi::c_int = 0;
    let mut ncd_ep: ::core::ffi::c_int = 0;
    let mut ncell_ep: ::core::ffi::c_int = 0;
    let mut ic0_ep: ::core::ffi::c_int = 0;
    let mut rc1: ::core::ffi::c_double = 0.;
    let mut rc2: ::core::ffi::c_double = 0.;
    let mut rc3: ::core::ffi::c_double = 0.;
    let mut rc4: ::core::ffi::c_double = 0.;
    let mut rc12: ::core::ffi::c_double = 0.;
    let mut rc34: ::core::ffi::c_double = 0.;
    let mut d12: ::core::ffi::c_double = 0.;
    let mut d34: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut cx12: ::core::ffi::c_double = 0.;
    let mut cx34: ::core::ffi::c_double = 0.;
    let mut c1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c4: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c12: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34_off: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc: [::core::ffi::c_double; 3] = [0.; 3];
    let mut v_R: [::core::ffi::c_double; 3] = [0.; 3];
    let mut R: ::core::ffi::c_double = 0.;
    let mut Rtheta: ::core::ffi::c_double = 0.;
    let mut Rphi: ::core::ffi::c_double = 0.;
    let mut path_cache: [::core::ffi::c_char; EXX_PATHLEN as usize] = [0; EXX_PATHLEN as usize];
    let mut nop: ::core::ffi::c_int = 0;
    let mut natom: ::core::ffi::c_int = 0;
    let mut nshop: ::core::ffi::c_int = 0;
    let mut nshep: ::core::ffi::c_int = 0;
    let mut op_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_cell: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut atom_nb: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut atom_rc: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut atom_v: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut pvec: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut rc_cut: ::core::ffi::c_double = 0.;
    let mut w_scr: ::core::ffi::c_double = 0.;
    let mut nbmax: ::core::ffi::c_int = 0;
    let mut scr: ::core::ffi::c_double = 0.;
    let mut iscr: ::core::ffi::c_int = 0;
    let mut lmax: ::core::ffi::c_int = 0;
    let mut lmax_gl: ::core::ffi::c_int = 0;
    let mut ngrid: ::core::ffi::c_int = 0;
    let mut ngl: ::core::ffi::c_int = 0;
    let mut ndglf: ::core::ffi::c_int = 0;
    let mut nd: ::core::ffi::c_int = 0;
    let mut glf1: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut glf2: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut op1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut op2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut jmax_gl: ::core::ffi::c_int = 0;
    let mut np1: ::core::ffi::c_int = 0;
    let mut np2: ::core::ffi::c_int = 0;
    let mut ip1: ::core::ffi::c_int = 0;
    let mut ip2: ::core::ffi::c_int = 0;
    let mut glf1_max: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut glf2_max: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut clk1: clock_t = 0;
    let mut clk2: clock_t = 0;
    let mut clk3: clock_t = 0;
    let mut rmin: ::core::ffi::c_double = 0.;
    let mut thresh: ::core::ffi::c_double = 0.;
    // C leaves cnt1/cnt2 indeterminate when no Rn remains (nrn == 0) and
    // still stores them through out_cnt1/out_cnt2 (only summed for the log).
    let mut cnt1: ::core::ffi::c_ulonglong = 0;
    let mut cnt2: ::core::ffi::c_ulonglong = 0;
    let mut cnt3: ::core::ffi::c_ulonglong = 0;
    let mut prej: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut preY: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut nrn: ::core::ffi::c_int = 0;
    let mut irn: ::core::ffi::c_int = 0;
    let mut nrn0: ::core::ffi::c_int = 0;
    let mut list_R: [::core::ffi::c_double; NRNMAX as usize] = [0.; NRNMAX as usize];
    let mut list_Rt: [::core::ffi::c_double; NRNMAX as usize] = [0.; NRNMAX as usize];
    let mut list_Rp: [::core::ffi::c_double; NRNMAX as usize] = [0.; NRNMAX as usize];
    let mut list_iRd: [::core::ffi::c_int; NRNMAX as usize] = [0; NRNMAX as usize];
    let mut I4: [::core::ffi::c_double; NRNMAX as usize] = [0.; NRNMAX as usize];
    // X is only declared in the original. No read or initialization follows.
    let mut X: [::core::ffi::c_double;
        NRNMAX as usize * ERI_LMAXMAX as usize * ERI_LMAXMAX as usize];
    let mut eri_buffer: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut mm_A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut mul_gc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut glY: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut mul_j2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut mul_n: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut minimalR: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut num_minimalR: ::core::ffi::c_int = 0;
    thresh = 1e-8f64;
    nop = EXX_Number_of_OP(exx);
    natom = EXX_natom(exx);
    nshop = EXX_Number_of_OP_Shells(exx);
    nshep = EXX_Number_of_EP_Shells(exx);
    ncd_ep = 2 as ::core::ffi::c_int * nshep + 1 as ::core::ffi::c_int;
    ncell_ep = ncd_ep * ncd_ep * ncd_ep;
    ic0_ep = (ncell_ep - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    op_atom1 = EXX_Array_OP_Atom1(exx);
    op_atom2 = EXX_Array_OP_Atom2(exx);
    op_cell = EXX_Array_OP_Cell(exx);
    atom_rc = EXX_atom_rc(exx);
    atom_v = EXX_atom_v(exx);
    atom_nb = EXX_atom_nb(exx);
    pvec = EXX_pvec(exx);
    w_scr = EXX_w_scr(exx);
    rc_cut = EXX_rc_cut(exx);
    nbmax = EXX_nbmax(exx);
    ngl = ERI_ngl(solver);
    lmax_gl = ERI_lmax_gl(solver);
    ndglf = (ERI_Size_of_GLF(solver) / ::core::mem::size_of::<::core::ffi::c_double>())
        as ::core::ffi::c_int;
    jmax_gl = lmax_gl * lmax_gl;
    snprintf(
        &raw mut path_cache as *mut ::core::ffi::c_char,
        EXX_PATHLEN as size_t,
        b"%s/exxovlp.dat\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_CacheDir(exx),
    );
    /* bare/screen */
    iscr = (rc_cut > 1e-10f64) as ::core::ffi::c_int;
    /* allocation */
    nd = ndglf * nbmax * nbmax;
    op1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nd as size_t),
    ) as *mut ::core::ffi::c_double;
    op2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nd as size_t),
    ) as *mut ::core::ffi::c_double;
    mul_j2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(jmax_gl as size_t)
            .wrapping_mul(jmax_gl as size_t)
            .wrapping_mul(jmax_gl as size_t),
    ) as *mut ::core::ffi::c_int;
    mul_gc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(jmax_gl as size_t)
            .wrapping_mul(jmax_gl as size_t)
            .wrapping_mul(jmax_gl as size_t),
    ) as *mut ::core::ffi::c_double;
    mul_n = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(jmax_gl as size_t)
            .wrapping_mul(jmax_gl as size_t),
    ) as *mut ::core::ffi::c_int;
    prej = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NRNMAX as size_t)
            .wrapping_mul(ngl as size_t)
            .wrapping_mul(jmax_gl as size_t),
    ) as *mut ::core::ffi::c_double;
    preY = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NRNMAX as size_t)
            .wrapping_mul(jmax_gl as size_t),
    ) as *mut ::core::ffi::c_double;
    minimalR = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(NRNMAX as size_t),
    ) as *mut ::core::ffi::c_int;
    iatom1 = *op_atom1.offset(iop1 as isize);
    iatom2 = *op_atom2.offset(iop1 as isize);
    icell1 = *op_cell.offset(iop1 as isize);
    EXX_Vector_F2C(
        &raw mut c1 as *mut ::core::ffi::c_double,
        atom_v.offset((3 as ::core::ffi::c_int * iatom1) as isize) as *const ::core::ffi::c_double,
        pvec,
    );
    EXX_Vector_F2C_Offsite(
        &raw mut c2 as *mut ::core::ffi::c_double,
        atom_v.offset((3 as ::core::ffi::c_int * iatom2) as isize) as *const ::core::ffi::c_double,
        pvec,
        icell1,
        nshop,
    );
    rc1 = *atom_rc.offset(iatom1 as isize);
    rc2 = *atom_rc.offset(iatom2 as isize);
    d12 = EXX_Vector_Distance(
        &raw mut c1 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
        &raw mut c2 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
    );
    EXX_Vector_PAO_Overlap(rc1, rc2, d12, &raw mut rc12, &raw mut cx12);
    c12[0 as ::core::ffi::c_int as usize] = cx12 * c1[0 as ::core::ffi::c_int as usize]
        + (1.0f64 - cx12) * c2[0 as ::core::ffi::c_int as usize];
    c12[1 as ::core::ffi::c_int as usize] = cx12 * c1[1 as ::core::ffi::c_int as usize]
        + (1.0f64 - cx12) * c2[1 as ::core::ffi::c_int as usize];
    c12[2 as ::core::ffi::c_int as usize] = cx12 * c1[2 as ::core::ffi::c_int as usize]
        + (1.0f64 - cx12) * c2[2 as ::core::ffi::c_int as usize];
    iatom3 = *op_atom1.offset(iop2 as isize);
    iatom4 = *op_atom2.offset(iop2 as isize);
    icell2 = *op_cell.offset(iop2 as isize);
    EXX_Vector_F2C(
        &raw mut c3 as *mut ::core::ffi::c_double,
        atom_v.offset((3 as ::core::ffi::c_int * iatom3) as isize) as *const ::core::ffi::c_double,
        pvec,
    );
    EXX_Vector_F2C_Offsite(
        &raw mut c4 as *mut ::core::ffi::c_double,
        atom_v.offset((3 as ::core::ffi::c_int * iatom4) as isize) as *const ::core::ffi::c_double,
        pvec,
        icell2,
        nshop,
    );
    rc3 = *atom_rc.offset(iatom3 as isize);
    rc4 = *atom_rc.offset(iatom4 as isize);
    d34 = EXX_Vector_Distance(
        &raw mut c3 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
        &raw mut c4 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
    );
    EXX_Vector_PAO_Overlap(rc3, rc4, d34, &raw mut rc34, &raw mut cx34);
    c34[0 as ::core::ffi::c_int as usize] = cx34 * c3[0 as ::core::ffi::c_int as usize]
        + (1.0f64 - cx34) * c4[0 as ::core::ffi::c_int as usize];
    c34[1 as ::core::ffi::c_int as usize] = cx34 * c3[1 as ::core::ffi::c_int as usize]
        + (1.0f64 - cx34) * c4[1 as ::core::ffi::c_int as usize];
    c34[2 as ::core::ffi::c_int as usize] = cx34 * c3[2 as ::core::ffi::c_int as usize]
        + (1.0f64 - cx34) * c4[2 as ::core::ffi::c_int as usize];
    nb1 = *atom_nb.offset(iatom1 as isize);
    nb2 = *atom_nb.offset(iatom2 as isize);
    nb3 = *atom_nb.offset(iatom3 as isize);
    nb4 = *atom_nb.offset(iatom4 as isize);
    /* load data */
    EXX_File_Overlap_Read(
        ndglf,
        nbmax,
        jmax_gl,
        iop1,
        op1,
        &raw mut path_cache as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
    );
    EXX_File_Overlap_Read(
        ndglf,
        nbmax,
        jmax_gl,
        iop2,
        op2,
        &raw mut path_cache as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
    );
    /* count num of Rn */
    nrn = 0 as ::core::ffi::c_int;
    icell3 = ic0_ep;
    while icell3 < ncell_ep {
        'Port_continue: {
            f = EXX_Index_Cmp_OP(
                iatom1, iatom2, iatom3, iatom4, icell1, icell2, icell3, nshop, nshep,
            );
            if f > 0 as ::core::ffi::c_int {
                break 'Port_continue;
            }
            EXX_Index_Cell2Cartesian(
                icell3,
                nshep,
                pvec,
                &raw mut cc as *mut ::core::ffi::c_double,
            );
            c34_off[0 as ::core::ffi::c_int as usize] =
                c34[0 as ::core::ffi::c_int as usize] + cc[0 as ::core::ffi::c_int as usize];
            c34_off[1 as ::core::ffi::c_int as usize] =
                c34[1 as ::core::ffi::c_int as usize] + cc[1 as ::core::ffi::c_int as usize];
            c34_off[2 as ::core::ffi::c_int as usize] =
                c34[2 as ::core::ffi::c_int as usize] + cc[2 as ::core::ffi::c_int as usize];
            if iscr != 0 {
                d = EXX_Vector_Distance(
                    &raw mut c12 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                    &raw mut c34_off as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                );
                rmin = d - rc12 - rc34;
                if rmin > rc_cut {
                    break 'Port_continue;
                }
            }
            /* R = c34 + Rn - c12 */
            v_R[0 as ::core::ffi::c_int as usize] =
                c34_off[0 as ::core::ffi::c_int as usize] - c12[0 as ::core::ffi::c_int as usize];
            v_R[1 as ::core::ffi::c_int as usize] =
                c34_off[1 as ::core::ffi::c_int as usize] - c12[1 as ::core::ffi::c_int as usize];
            v_R[2 as ::core::ffi::c_int as usize] =
                c34_off[2 as ::core::ffi::c_int as usize] - c12[2 as ::core::ffi::c_int as usize];
            /* in spherical coord */
            EXX_Vector_C2S(
                &raw mut v_R as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                &raw mut R,
                &raw mut Rtheta,
                &raw mut Rphi,
            );
            if nrn >= NRNMAX {
                EXX_ERROR!(b"NRNMAX is too small!\0", 236);
            }
            list_R[nrn as usize] = R;
            list_Rt[nrn as usize] = Rtheta;
            list_Rp[nrn as usize] = Rphi;
            list_iRd[nrn as usize] = icell3;
            nrn += 1;
        }
        icell3 += 1;
    }
    if nrn != 0 {
        scr = ERI_NOSCREEN;
        /*scr = 0.10A*/
        if w_scr > 1e-10f64 {
            scr = w_scr;
        }
        ERI_Integral_GL_PrejY(
            solver,
            list_R.as_mut_ptr(),
            list_Rt.as_mut_ptr(),
            list_Rp.as_mut_ptr(),
            nrn,
            scr,
            prej,
            preY,
            mul_j2,
            mul_gc,
            mul_n,
            minimalR,
            &raw mut num_minimalR,
        );
        eri_buffer = malloc(
            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                .wrapping_mul(nb1 as size_t)
                .wrapping_mul(nb2 as size_t)
                .wrapping_mul(nb3 as size_t)
                .wrapping_mul(nb4 as size_t)
                .wrapping_mul(nrn as size_t),
        ) as *mut ::core::ffi::c_double;
        clk1 = clock();
        cnt1 = 0 as ::core::ffi::c_ulonglong;
        cnt2 = 0 as ::core::ffi::c_ulonglong;
        ib1 = 0 as ::core::ffi::c_int;
        while ib1 < nb1 {
            ib2 = 0 as ::core::ffi::c_int;
            while ib2 < nb2 {
                glf1 = op1.offset(((ib1 * nbmax + ib2) * ndglf) as isize)
                    as *const ::core::ffi::c_double;
                ib3 = 0 as ::core::ffi::c_int;
                while ib3 < nb3 {
                    ib4 = 0 as ::core::ffi::c_int;
                    while ib4 < nb4 {
                        glf2 = op2.offset(((ib3 * nbmax + ib4) * ndglf) as isize)
                            as *const ::core::ffi::c_double;
                        i = (((ib1 * nb2 + ib2) * nb3 + ib3) * nb4 + ib4) * nrn;
                        ERI_Integral_GL_Post(
                            solver,
                            eri_buffer.offset(i as isize),
                            glf1,
                            glf2,
                            nrn,
                            prej,
                            preY,
                            mul_j2,
                            mul_gc,
                            mul_n,
                            minimalR,
                            num_minimalR,
                        );
                        irn = 0 as ::core::ffi::c_int;
                        while irn < nrn {
                            if fabs(*eri_buffer.offset((i + irn) as isize)) > 1e-6f64 {
                                cnt2 = cnt2.wrapping_add(1);
                            }
                            cnt1 = cnt1.wrapping_add(1);
                            irn += 1;
                        }
                        ib4 += 1;
                    }
                    ib3 += 1;
                }
                ib2 += 1;
            }
            ib1 += 1;
        }
        clk2 = clock();
        EXX_File_ERI_Write(
            exx,
            eri_buffer as *const ::core::ffi::c_double,
            iop1,
            iop2,
            nb1,
            nb2,
            nb3,
            nb4,
            nrn,
            &raw mut list_iRd as *mut ::core::ffi::c_int as *const ::core::ffi::c_int,
        );
        free(eri_buffer as *mut ::core::ffi::c_void);
        clk3 = clock();
    } else {
        clk3 = clock();
        clk2 = clk3;
        clk1 = clk2;
    }
    free(op1 as *mut ::core::ffi::c_void);
    free(op2 as *mut ::core::ffi::c_void);
    free(mul_j2 as *mut ::core::ffi::c_void);
    free(mul_gc as *mut ::core::ffi::c_void);
    free(mul_n as *mut ::core::ffi::c_void);
    free(prej as *mut ::core::ffi::c_void);
    free(preY as *mut ::core::ffi::c_void);
    free(minimalR as *mut ::core::ffi::c_void);
    *et1 = (clk2 - clk1) as ::core::ffi::c_double / CLOCKS_PER_SEC as ::core::ffi::c_double;
    *et2 = (clk3 - clk2) as ::core::ffi::c_double / CLOCKS_PER_SEC as ::core::ffi::c_double;
    *out_cnt1 = cnt1;
    *out_cnt2 = cnt2;
}

#[cfg(feature = "liberi")]
#[no_mangle]
pub unsafe extern "C" fn EXX_Step2(mut exx: *const EXX_t) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut f: ::core::ffi::c_int = 0;
    let mut iop1: ::core::ffi::c_int = 0;
    let mut iop2: ::core::ffi::c_int = 0;
    let mut nop: ::core::ffi::c_int = 0;
    let mut nproc: ::core::ffi::c_int = 0;
    let mut rank: ::core::ffi::c_int = 0;
    let mut srank: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut msg: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0;
    let mut nrun: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut comm: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    /* OPOP */
    let mut nopop: ::core::ffi::c_int = 0;
    let mut nopop_local: ::core::ffi::c_int = 0;
    let mut iopop0: ::core::ffi::c_int = 0;
    let mut iopop: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut g_iop1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut g_iop2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    /* ERI info */
    let mut lmax: ::core::ffi::c_int = 0;
    let mut lmax_gl: ::core::ffi::c_int = 0;
    let mut ngrid: ::core::ffi::c_int = 0;
    let mut ngl: ::core::ffi::c_int = 0;
    let mut ndglf: ::core::ffi::c_int = 0;
    let mut nd: ::core::ffi::c_int = 0;
    // C leaves the members other than sbttype and rmax indeterminate.
    let mut info: ERI_Init_Misc = ::core::mem::zeroed();
    let mut solver: *mut ERI_t = ::core::ptr::null_mut::<ERI_t>();
    /* timing */
    let mut clk1: clock_t = 0;
    let mut clk2: clock_t = 0;
    let mut et: ::core::ffi::c_double = 0.;
    let mut et1_core: ::core::ffi::c_double = 0.;
    let mut et1_core_sum: ::core::ffi::c_double = 0.;
    let mut et2_core: ::core::ffi::c_double = 0.;
    let mut et2_core_sum: ::core::ffi::c_double = 0.;
    let mut cnt1: ::core::ffi::c_ulonglong = 0;
    let mut cnt2: ::core::ffi::c_ulonglong = 0;
    let mut cnt1_sum: ::core::ffi::c_ulonglong = 0;
    let mut cnt2_sum: ::core::ffi::c_ulonglong = 0;
    let mut division: ::core::ffi::c_int = 0;
    comm = CGlobals::g_exx_mpicomm;
    MPI_Comm_rank(comm, &raw mut rank);
    MPI_Comm_size(comm, &raw mut nproc);
    nop = EXX_Number_of_OP(exx);
    /*----- initialize LIBERI -----*/
    /*lmax    = 16;*/
    /*lmax_gl = 8;*/
    lmax = CGlobals::g_exx_liberi_lmax;
    lmax_gl = (CGlobals::g_exx_liberi_lmax + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    ngrid = CGlobals::g_exx_liberi_ngrid;
    ngl = CGlobals::g_exx_liberi_ngl;
    info.sbttype = ERI_SBT_LINEAR;
    info.rmax = 80.0;
    solver = ERI_Init(lmax, lmax_gl, ngrid, ngl, ERI_SH_REAL, &raw const info);
    if NULL.cast::<ERI_t>() == solver {
        EXX_ERROR!(b"failed to initialize LIBERI\0", 391);
    }
    /* allocation */
    nopop = nop * nop;
    g_iop1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nopop as size_t),
    ) as *mut ::core::ffi::c_int;
    g_iop2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nopop as size_t),
    ) as *mut ::core::ffi::c_int;
    /* OPOP */
    i = 0 as ::core::ffi::c_int;
    iop1 = 0 as ::core::ffi::c_int;
    while iop1 < nop {
        iop2 = 0 as ::core::ffi::c_int;
        while iop2 < nop {
            *g_iop1.offset(i as isize) = iop1;
            *g_iop2.offset(i as isize) = iop2;
            i += 1;
            iop2 += 1;
        }
        iop1 += 1;
    }
    if nproc < 4 as ::core::ffi::c_int {
        division = DIVISION_SEQUENTIAL;
    } else {
        division = DIVISION_MASTERSLAVE;
    }
    EXX_File_ERI_Create(exx);
    clk1 = clock();
    et1_core_sum = 0.0f64;
    et2_core_sum = 0.0f64;
    cnt1_sum = 0 as ::core::ffi::c_ulonglong;
    cnt2_sum = 0 as ::core::ffi::c_ulonglong;
    match division {
        DIVISION_SEQUENTIAL => {
            n = nopop / nproc;
            if nopop % nproc != 0 {
                n += 1;
            }
            m = nopop - nproc * (n - 1 as ::core::ffi::c_int);
            if nopop == (n - 1 as ::core::ffi::c_int) * nproc + m {
            } else {
                __assert_fail(
                    b"nopop == (n-1)*nproc + m\0" as *const u8 as *const ::core::ffi::c_char,
                    PORT_EXX_FILE.as_ptr().cast(),
                    432 as ::core::ffi::c_uint,
                    __ASSERT_FUNCTION.as_ptr(),
                );
            }
            nopop_local = if rank < m {
                n
            } else {
                n - 1 as ::core::ffi::c_int
            };
            EXX_LOG_TRACE_INTEGER!(
                b"NOPOP_LOCAL\0" as *const u8 as *const ::core::ffi::c_char,
                nopop_local
            );
            iopop0 = rank;
            i = 0 as ::core::ffi::c_int;
            while i < nopop_local {
                iopop = iopop0 + i * nproc;
                iop1 = *g_iop1.offset(iopop as isize);
                iop2 = *g_iop2.offset(iopop as isize);
                step2_core(
                    exx,
                    solver,
                    iop1,
                    iop2,
                    &raw mut et1_core,
                    &raw mut et2_core,
                    &raw mut cnt1,
                    &raw mut cnt2,
                );
                et1_core_sum += et1_core;
                et2_core_sum += et2_core;
                cnt1_sum = cnt1_sum.wrapping_add(cnt1);
                cnt2_sum = cnt2_sum.wrapping_add(cnt2);
                i += 1;
            }
        }
        DIVISION_MASTERSLAVE => {
            nopop_local = 0 as ::core::ffi::c_int;
            if 0 as ::core::ffi::c_int == rank {
                /* master */
                EXX_LOG_MESSAGE!(
                    b"M/S Master: started\0" as *const u8 as *const ::core::ffi::c_char
                );
                EXX_LOG_TRACE_INTEGER!(
                    b"nproc\0" as *const u8 as *const ::core::ffi::c_char,
                    nproc
                );
                EXX_LOG_TRACE_INTEGER!(
                    b"ntask\0" as *const u8 as *const ::core::ffi::c_char,
                    nopop
                );
                /* wait loop */
                nrun = nproc - 1 as ::core::ffi::c_int;
                iopop = 0 as ::core::ffi::c_int;
                while nrun != 0 {
                    srank = 1 as ::core::ffi::c_int;
                    while srank < nproc {
                        'Port_continue: {
                            /* check message from slave */
                            tag = MS_TAG_SLAVE_STATUS;
                            MPI_Iprobe(srank, tag, comm, &raw mut flag, &raw mut stat);
                            /* skip hereafter if no message */
                            if 0 as ::core::ffi::c_int == flag {
                                break 'Port_continue;
                            }
                            /* revieve the message */
                            MPI_Recv(
                                &raw mut msg as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                MPI_INT,
                                srank,
                                tag,
                                comm,
                                &raw mut stat,
                            );
                            match msg {
                                MS_SLAVE_IS_IDLE => {
                                    if iopop < nopop {
                                        /* allocate slave another task */
                                        msg = MS_COMMAND_TASK;
                                        tag = MS_TAG_COMMAND;
                                        MPI_Send(
                                            &raw mut msg as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            srank,
                                            tag,
                                            comm,
                                        );
                                        msg = iopop;
                                        tag = MS_TAG_TASKID;
                                        MPI_Send(
                                            &raw mut msg as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            srank,
                                            tag,
                                            comm,
                                        );
                                        iopop += 1;
                                    } else {
                                        /* no more task and tell slave to quit */
                                        msg = MS_COMMAND_QUIT;
                                        tag = MS_TAG_COMMAND;
                                        MPI_Send(
                                            &raw mut msg as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            srank,
                                            tag,
                                            comm,
                                        );
                                        nrun -= 1;
                                    }
                                }
                                _ => {
                                    /* program should never come here !! */
                                    EXX_ERROR!(b"\0", 510);
                                }
                            }
                        }
                        srank += 1;
                    }
                }
                EXX_LOG_MESSAGE!(b"M/S Master: end\0" as *const u8 as *const ::core::ffi::c_char);
            } else {
                /* slaves */
                EXX_LOG_MESSAGE!(
                    b"M/S Slave: started\0" as *const u8 as *const ::core::ffi::c_char
                );
                flag = 1 as ::core::ffi::c_int;
                while flag != 0 {
                    /* request next command */
                    tag = MS_TAG_SLAVE_STATUS;
                    msg = MS_SLAVE_IS_IDLE;
                    MPI_Send(
                        &raw mut msg as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_INT,
                        0 as ::core::ffi::c_int,
                        tag,
                        comm,
                    );
                    /* recieve command */
                    tag = MS_TAG_COMMAND;
                    MPI_Recv(
                        &raw mut msg as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_INT,
                        0 as ::core::ffi::c_int,
                        tag,
                        comm,
                        &raw mut stat,
                    );
                    match msg {
                        MS_COMMAND_TASK => {
                            /* new task */
                            tag = MS_TAG_TASKID;
                            MPI_Recv(
                                &raw mut msg as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                MPI_INT,
                                0 as ::core::ffi::c_int,
                                tag,
                                comm,
                                &raw mut stat,
                            );
                            iopop = msg;
                            nopop_local += 1;
                            iop1 = *g_iop1.offset(iopop as isize);
                            iop2 = *g_iop2.offset(iopop as isize);
                            step2_core(
                                exx,
                                solver,
                                iop1,
                                iop2,
                                &raw mut et1_core,
                                &raw mut et2_core,
                                &raw mut cnt1,
                                &raw mut cnt2,
                            );
                            et1_core_sum += et1_core;
                            et2_core_sum += et2_core;
                            cnt1_sum = cnt1_sum.wrapping_add(cnt1);
                            cnt2_sum = cnt2_sum.wrapping_add(cnt2);
                        }
                        MS_COMMAND_QUIT => {
                            flag = 0 as ::core::ffi::c_int;
                        }
                        _ => {
                            /* program should never come here !! */
                            EXX_ERROR!(b"program should never come here!!\0", 563);
                        }
                    }
                }
                EXX_LOG_MESSAGE!(b"M/S Slave: end\0" as *const u8 as *const ::core::ffi::c_char);
            }
        }
        _ => {
            /* program should never come here !! */
            EXX_ERROR!(b"program should never come here!!\0", 575);
        }
    }
    clk2 = clock();
    free(g_iop1 as *mut ::core::ffi::c_void);
    free(g_iop2 as *mut ::core::ffi::c_void);
    et = (clk2 - clk1) as ::core::ffi::c_double / CLOCKS_PER_SEC as ::core::ffi::c_double;
    EXX_LOG_MESSAGE!(b"STEP2 SUMMARY:\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_LOG_TRACE_INTEGER!(
        b"NOPOP_LOCAL\0" as *const u8 as *const ::core::ffi::c_char,
        nopop_local
    );
    if EXX_LOG_SWITCH != 0 {
        EXX_Log_Print(
            b"TRACE: %15s= %.2e\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"NQ_ALL\0" as *const u8 as *const ::core::ffi::c_char,
            cnt1_sum as ::core::ffi::c_double,
        );
        EXX_Log_Print(
            b"TRACE: %15s= %.2e\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"NQ_SIG\0" as *const u8 as *const ::core::ffi::c_char,
            cnt2_sum as ::core::ffi::c_double,
        );
    }
    EXX_LOG_TRACE_DOUBLE!(
        b"TOTAL_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        et
    );
    EXX_LOG_TRACE_DOUBLE!(
        b"CORE_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        et1_core_sum
    );
    EXX_LOG_TRACE_DOUBLE!(
        b"AVG_CORE_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        et1_core_sum / cnt1_sum as ::core::ffi::c_double
    );
    EXX_LOG_TRACE_DOUBLE!(
        b"CORE_TIME(2)\0" as *const u8 as *const ::core::ffi::c_char,
        et2_core_sum
    );
    EXX_LOG_TRACE_DOUBLE!(
        b"AVG_CORE_TIME(2)\0" as *const u8 as *const ::core::ffi::c_char,
        et2_core_sum / cnt1_sum as ::core::ffi::c_double
    );
    EXX_LOG_MESSAGE!(b"\0" as *const u8 as *const ::core::ffi::c_char);
    ERI_Free(solver);
    return 0 as ::core::ffi::c_int;
}

/// Rust-only explicit boundary when no LIBERI is linked: the reference cannot
/// build exx_step2.c, so no computation or success is reported. EXX_Step2 is
/// its weak alias; a strong definition (test double) takes precedence.
#[cfg(not(feature = "liberi"))]
unsafe extern "C" fn Port_EXX_Step2_without_LIBERI() -> ::core::ffi::c_int {
    crate::port_boundary::Port_unported(
        "EXX_Step2 needs LIBERI (eri.h), which the reference version does not contain",
    )
}
#[cfg(not(feature = "liberi"))]
::core::arch::global_asm!(
    ".weak EXX_Step2",
    ".type EXX_Step2, @function",
    ".set EXX_Step2, {0}",
    sym Port_EXX_Step2_without_LIBERI,
);

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{ompi_predefined_datatype_t, MPI_Comm};
    unsafe extern "C" {
        pub(super) static mut g_exx_mpicomm: MPI_Comm;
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
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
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
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}
