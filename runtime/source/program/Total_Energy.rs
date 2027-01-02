// Original source: source/Total_Energy.c.
// /**********************************************************************
//   Total_Energy.c:
//
//      Total_Energy.c is a subrutine to calculate the total energy
//
//   Log of Total_Energy.c:
//
//      22/Nov/2001  Released by T. Ozaki
//      19/Feb/2006  The subroutine name 'Correction_Energy' was changed
//                   to 'Total_Energy'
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
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn log(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn VH_AtomF(
        spe: ::core::ffi::c_int,
        N: ::core::ffi::c_int,
        x: ::core::ffi::c_double,
        r: ::core::ffi::c_double,
        xv: *mut ::core::ffi::c_double,
        rv: *mut ::core::ffi::c_double,
        yv: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Dr_VH_AtomF(
        spe: ::core::ffi::c_int,
        N: ::core::ffi::c_int,
        x: ::core::ffi::c_double,
        r: ::core::ffi::c_double,
        xv: *mut ::core::ffi::c_double,
        rv: *mut ::core::ffi::c_double,
        yv: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn KumoF(
        N: ::core::ffi::c_int,
        x: ::core::ffi::c_double,
        xv: *mut ::core::ffi::c_double,
        rv: *mut ::core::ffi::c_double,
        yv: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Dr_KumoF(
        N: ::core::ffi::c_int,
        x: ::core::ffi::c_double,
        r: ::core::ffi::c_double,
        xv: *mut ::core::ffi::c_double,
        rv: *mut ::core::ffi::c_double,
        yv: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Cont_Matrix0(
        Mat: *mut *mut *mut *mut ::core::ffi::c_double,
        CMat: *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Set_XC_Grid(
        SCF_iter: ::core::ffi::c_int,
        XC_P_switch: ::core::ffi::c_int,
        XC_switch: ::core::ffi::c_int,
        Den0: *mut ::core::ffi::c_double,
        Den1: *mut ::core::ffi::c_double,
        Den2: *mut ::core::ffi::c_double,
        Den3: *mut ::core::ffi::c_double,
        Vxc0: *mut ::core::ffi::c_double,
        Vxc1: *mut ::core::ffi::c_double,
        Vxc2: *mut ::core::ffi::c_double,
        Vxc3: *mut ::core::ffi::c_double,
        dEXC_dGD: *mut *mut *mut ::core::ffi::c_double,
        dDen_Grid: *mut *mut *mut ::core::ffi::c_double,
    );
    fn XC_Ceperly_Alder(
        den: ::core::ffi::c_double,
        P_switch: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn Allocate_Arrays(wherefrom: ::core::ffi::c_int);
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    fn Csub(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Cmul(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Set_Lebedev_Grid(Np: ::core::ffi::c_int, Leb_Grid_XYZW: *mut *mut ::core::ffi::c_double);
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
    #[link_name = "port_MPI_Bcast"]
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn omp_get_num_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_get_num_procs() -> ::core::ffi::c_int;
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
pub type MPI_Request = *mut ompi_request_t;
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
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const AU2Debye: ::core::ffi::c_double = 2.54174776f64;
pub const CoarseGL_Mesh: ::core::ffi::c_int = 150 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const MPI_IN_PLACE: *mut ::core::ffi::c_void =
    1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

use std::sync::atomic::{AtomicI32 as Port_AtomicI32, Ordering as Port_Ordering};
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const MPI_SUM: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_sum).cast();
#[no_mangle]
pub unsafe extern "C" fn Total_Energy(
    mut MD_iter: ::core::ffi::c_int,
    mut ECE: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut time0: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut TStime);
    CGlobals::OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_10138: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_40200: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_40202: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_40206: {
                            CGlobals::OneD_Nloop += 1;
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    CGlobals::OneD2Mc_AN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::OneD_Nloop + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::OneD2h_AN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::OneD_Nloop + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_10142: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_40107: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_40109: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_40113: {
                            *CGlobals::OneD2Mc_AN.offset(CGlobals::OneD_Nloop as isize) = Mc_AN;
                            *CGlobals::OneD2h_AN.offset(CGlobals::OneD_Nloop as isize) = h_AN;
                            CGlobals::OneD_Nloop += 1;
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    dtime(&raw mut stime);
    *ECE.offset(0 as ::core::ffi::c_int as isize) = Calc_Ecore();
    dtime(&raw mut etime);
    if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_39391: {
            printf(
                b"Time for Ecore=%18.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut stime);
    *ECE.offset(1 as ::core::ffi::c_int as isize) = Calc_EH0(MD_iter);
    dtime(&raw mut etime);
    if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_36591: {
            printf(
                b"Time for EH0=%18.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut stime);
    if CGlobals::F_Kin_flag == 1 as ::core::ffi::c_int {
        *ECE.offset(2 as ::core::ffi::c_int as isize) = Calc_Ekin();
    }
    dtime(&raw mut etime);
    if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_35784: {
            printf(
                b"Time for Ekin=%18.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut stime);
    if CGlobals::F_VNA_flag == 1 as ::core::ffi::c_int
        && CGlobals::ProExpn_VNA == 1 as ::core::ffi::c_int
    {
        *ECE.offset(3 as ::core::ffi::c_int as isize) = Calc_Ena();
    }
    dtime(&raw mut etime);
    if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_34961: {
            printf(
                b"Time for Ena=%18.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut stime);
    if CGlobals::F_NL_flag == 1 as ::core::ffi::c_int {
        *ECE.offset(4 as ::core::ffi::c_int as isize) = Calc_Enl();
    }
    dtime(&raw mut etime);
    if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_33918: {
            printf(
                b"Time for Enl=%18.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut stime);
    if CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int
        && CGlobals::F_CH_flag == 1 as ::core::ffi::c_int
    {
        'port_c_scope_33013: {
            *ECE.offset(14 as ::core::ffi::c_int as isize) = Calc_ECH();
        }
    }
    dtime(&raw mut etime);
    if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_32984: {
            printf(
                b"Time for ECH=%18.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut stime);
    Calc_EXC_EH1(ECE);
    if CGlobals::Solver == 12 as ::core::ffi::c_int {
        Calc_Edc(ECE);
    }
    dtime(&raw mut etime);
    if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_27359: {
            printf(
                b"Time for EXC_EH1=%18.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    if CGlobals::F_U_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_21086: {
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int {
                *ECE.offset(8 as ::core::ffi::c_int as isize) = Calc_Ehub();
            } else {
                *ECE.offset(8 as ::core::ffi::c_int as isize) = 0.0f64;
            }
        }
    }
    if CGlobals::F_dftD_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_15696: {
            if CGlobals::dftD_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_15699: {
                    if CGlobals::version_dftD == 2 as ::core::ffi::c_int {
                        *ECE.offset(13 as ::core::ffi::c_int as isize) = Calc_EdftD();
                    }
                    if CGlobals::version_dftD == 3 as ::core::ffi::c_int {
                        *ECE.offset(13 as ::core::ffi::c_int as isize) = Calc_EdftD3();
                    }
                }
            } else {
                *ECE.offset(13 as ::core::ffi::c_int as isize) = 0.0f64;
            }
        }
    }
    if CGlobals::scf_stress_flag != 0 {
        'port_c_scope_15390: {
            if CGlobals::ProExpn_VNA == 0 as ::core::ffi::c_int {
                'port_c_scope_15591: {
                    let mut s3: ::core::ffi::c_double = 0.;
                    let mut s5: ::core::ffi::c_double = 0.;
                    s3 = CGlobals::F_VNA_flag as ::core::ffi::c_double
                        * *ECE.offset(3 as ::core::ffi::c_int as isize);
                    s5 = CGlobals::F_dVHart_flag as ::core::ffi::c_double
                        * *ECE.offset(5 as ::core::ffi::c_int as isize);
                    CGlobals::Stress_Tensor[0 as ::core::ffi::c_int as usize] += s3 + s5;
                    CGlobals::Stress_Tensor[4 as ::core::ffi::c_int as usize] += s3 + s5;
                    CGlobals::Stress_Tensor[8 as ::core::ffi::c_int as usize] += s3 + s5;
                }
            } else {
                'port_c_scope_15592: {
                    let mut s5: ::core::ffi::c_double = 0.;
                    s5 = CGlobals::F_dVHart_flag as ::core::ffi::c_double
                        * *ECE.offset(5 as ::core::ffi::c_int as isize);
                    CGlobals::Stress_Tensor[0 as ::core::ffi::c_int as usize] += s5;
                    CGlobals::Stress_Tensor[4 as ::core::ffi::c_int as usize] += s5;
                    CGlobals::Stress_Tensor[8 as ::core::ffi::c_int as usize] += s5;
                }
            }
            'port_c_scope_15392: {
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut tmp: ::core::ffi::c_double = 0.;
                'port_c_scope_15395: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_15508: {
                            'port_c_scope_15509: {
                                j = i + 1 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_15513: {
                                        tmp = 0.5f64
                                            * (CGlobals::Stress_Tensor
                                                [(3 as ::core::ffi::c_int * i + j) as usize]
                                                + CGlobals::Stress_Tensor
                                                    [(3 as ::core::ffi::c_int * j + i) as usize]);
                                        CGlobals::Stress_Tensor
                                            [(3 as ::core::ffi::c_int * i + j) as usize] = tmp;
                                        CGlobals::Stress_Tensor
                                            [(3 as ::core::ffi::c_int * j + i) as usize] = tmp;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                    && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                {
                    'port_c_scope_15398: {
                        printf(
                            b"\n*******************************************************\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fflush(CGlobals::stdout);
                        printf(
                            b"               Stress tensor (Hartree/bohr^3)            \n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fflush(CGlobals::stdout);
                        printf(
                            b"*******************************************************\n\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fflush(CGlobals::stdout);
                        'port_c_scope_15405: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 3 as ::core::ffi::c_int {
                                'port_c_scope_15409: {
                                    'port_c_scope_15410: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < 3 as ::core::ffi::c_int {
                                            'port_c_scope_15427: {
                                                printf(
                                                    b"%17.8f \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    CGlobals::Stress_Tensor[(3
                                                        as ::core::ffi::c_int
                                                        * i
                                                        + j)
                                                        as usize]
                                                        / CGlobals::Cell_Volume,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    fflush(CGlobals::stdout);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_13850: {
            Energy_Decomposition(ECE);
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Energy_Decomposition == 1 as ::core::ffi::c_int
    {
        'port_c_scope_10220: {
            Energy_Decomposition_CWF(ECE);
        }
    }
    free(CGlobals::OneD2Mc_AN as *mut ::core::ffi::c_void);
    free(CGlobals::OneD2h_AN as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Calc_Ekin() -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut My_Ekin: ::core::ffi::c_double = 0.;
    let mut Ekin: ::core::ffi::c_double = 0.;
    let mut Zc: ::core::ffi::c_double = 0.;
    let mut Zh: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut dum2: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut My_Ekin_threads: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let Nthrds0 = Port_AtomicI32::new(0);
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.

        'port_c_scope_35830: {
            Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);
        }
    });
    My_Ekin_threads = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_35832: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            *My_Ekin_threads.offset(Nloop as isize) = 0.0f64;
            Nloop += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_35903: {
            'port_c_scope_36166: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_36170: {
                        crate::port_openmp::parallel(&|| {
                            // Original private bindings and original compound; join precedes the continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut Nloop: ::core::ffi::c_int = 0;
                            let mut Stime_atom: ::core::ffi::c_double = 0.;
                            let mut Mc_AN: ::core::ffi::c_int = 0;
                            let mut h_AN: ::core::ffi::c_int = 0;
                            let mut Gc_AN: ::core::ffi::c_int = 0;
                            let mut Cwan: ::core::ffi::c_int = 0;
                            let mut Gh_AN: ::core::ffi::c_int = 0;
                            let mut Hwan: ::core::ffi::c_int = 0;
                            let mut i: ::core::ffi::c_int = 0;
                            let mut j: ::core::ffi::c_int = 0;
                            let mut Etime_atom: ::core::ffi::c_double = 0.;
                            'port_c_scope_36171: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_36175: {
                                    Nloop = OMPID * CGlobals::OneD_Nloop / Nthrds;
                                    while Nloop
                                        < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::OneD_Nloop
                                            / Nthrds
                                    {
                                        'port_c_scope_36199: {
                                            dtime(&raw mut Stime_atom);
                                            Mc_AN = *CGlobals::OneD2Mc_AN.offset(Nloop as isize);
                                            h_AN = *CGlobals::OneD2h_AN.offset(Nloop as isize);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                                                'port_c_scope_36227: {
                                                    'port_c_scope_36318: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize)
                                                        {
                                                            'port_c_scope_36322: {
                                                                'port_c_scope_36323: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(Hwan as isize)
                                                                    {
                                                                        'port_c_scope_36327: {
                                                                            *My_Ekin_threads.offset(OMPID as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::H0.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_36228: {
                                                    'port_c_scope_36229: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize)
                                                        {
                                                            'port_c_scope_36233: {
                                                                'port_c_scope_36234: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(Hwan as isize)
                                                                    {
                                                                        'port_c_scope_36238: {
                                                                            *My_Ekin_threads.offset(OMPID as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::CntH0.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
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
                                            dtime(&raw mut Etime_atom);
                                            crate::port_openmp::port_critical(|| {
                                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                                    Etime_atom - Stime_atom;
                                            });
                                        }
                                        Nloop += 1;
                                    }
                                }
                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                    *My_Ekin_threads.offset(OMPID as isize) =
                                        2.0f64 * *My_Ekin_threads.offset(OMPID as isize);
                                }
                            }
                        });
                    }
                    spin += 1;
                }
            }
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_35906: {
            crate::port_openmp::parallel(&|| {
                // Original private bindings and original compound; join precedes the continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Nloop: ::core::ffi::c_int = 0;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut Cwan: ::core::ffi::c_int = 0;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut Hwan: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                'port_c_scope_35907: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_35911: {
                        Nloop = OMPID * CGlobals::OneD_Nloop / Nthrds;
                        while Nloop
                            < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::OneD_Nloop / Nthrds
                        {
                            'port_c_scope_35915: {
                                dtime(&raw mut Stime_atom);
                                Mc_AN = *CGlobals::OneD2Mc_AN.offset(Nloop as isize);
                                h_AN = *CGlobals::OneD2h_AN.offset(Nloop as isize);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                Gh_AN =
                                    *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                                Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                'port_c_scope_35923: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                                        'port_c_scope_35948: {
                                            'port_c_scope_35949: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < *CGlobals::Spe_Total_CNO
                                                    .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_35953: {
                                                        *My_Ekin_threads.offset(OMPID as isize) +=
                                                            (*(*(*(*(*(*CGlobals::DM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                + *(*(*(*(*(*CGlobals::DM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                * *(*(*(*(*CGlobals::H0.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                crate::port_openmp::port_critical(|| {
                                    *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                        Etime_atom - Stime_atom;
                                });
                            }
                            Nloop += 1;
                        }
                    }
                }
            });
        }
    }
    My_Ekin = 0.0f64;
    'port_c_scope_35835: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            'port_c_scope_35879: {
                My_Ekin += *My_Ekin_threads.offset(Nloop as isize);
            }
            Nloop += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_Ekin as *const ::core::ffi::c_void,
        &raw mut Ekin as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    free(My_Ekin_threads as *mut ::core::ffi::c_void);
    return Ekin;
}
unsafe extern "C" fn Calc_Ena() -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut My_Ena: ::core::ffi::c_double = 0.;
    let mut Ena: ::core::ffi::c_double = 0.;
    let mut Zc: ::core::ffi::c_double = 0.;
    let mut Zh: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut dum2: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut My_Ena_threads: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let Nthrds0 = Port_AtomicI32::new(0);
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.

        'port_c_scope_35007: {
            Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);
        }
    });
    My_Ena_threads = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_35009: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            *My_Ena_threads.offset(Nloop as isize) = 0.0f64;
            Nloop += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_35080: {
            if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_35686: {
                    Cont_Matrix0(
                        CGlobals::HVNA,
                        *CGlobals::CntH0.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            }
            'port_c_scope_35341: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_35345: {
                        crate::port_openmp::parallel(&|| {
                            // Original private bindings and original compound; join precedes the continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut Nloop: ::core::ffi::c_int = 0;
                            let mut Stime_atom: ::core::ffi::c_double = 0.;
                            let mut Mc_AN: ::core::ffi::c_int = 0;
                            let mut h_AN: ::core::ffi::c_int = 0;
                            let mut Gc_AN: ::core::ffi::c_int = 0;
                            let mut Cwan: ::core::ffi::c_int = 0;
                            let mut Gh_AN: ::core::ffi::c_int = 0;
                            let mut Hwan: ::core::ffi::c_int = 0;
                            let mut i: ::core::ffi::c_int = 0;
                            let mut j: ::core::ffi::c_int = 0;
                            let mut Etime_atom: ::core::ffi::c_double = 0.;
                            'port_c_scope_35346: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_35350: {
                                    Nloop = OMPID * CGlobals::OneD_Nloop / Nthrds;
                                    while Nloop
                                        < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::OneD_Nloop
                                            / Nthrds
                                    {
                                        'port_c_scope_35374: {
                                            dtime(&raw mut Stime_atom);
                                            Mc_AN = *CGlobals::OneD2Mc_AN.offset(Nloop as isize);
                                            h_AN = *CGlobals::OneD2h_AN.offset(Nloop as isize);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                                                'port_c_scope_35402: {
                                                    'port_c_scope_35493: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize)
                                                        {
                                                            'port_c_scope_35497: {
                                                                'port_c_scope_35498: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(Hwan as isize)
                                                                    {
                                                                        'port_c_scope_35502: {
                                                                            *My_Ena_threads.offset(OMPID as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*CGlobals::HVNA.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_35403: {
                                                    'port_c_scope_35404: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize)
                                                        {
                                                            'port_c_scope_35408: {
                                                                'port_c_scope_35409: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(Hwan as isize)
                                                                    {
                                                                        'port_c_scope_35413: {
                                                                            *My_Ena_threads.offset(OMPID as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::CntH0.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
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
                                            dtime(&raw mut Etime_atom);
                                            crate::port_openmp::port_critical(|| {
                                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                                    Etime_atom - Stime_atom;
                                            });
                                        }
                                        Nloop += 1;
                                    }
                                }
                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                    *My_Ena_threads.offset(OMPID as isize) =
                                        2.0f64 * *My_Ena_threads.offset(OMPID as isize);
                                }
                            }
                        });
                    }
                    spin += 1;
                }
            }
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_35083: {
            crate::port_openmp::parallel(&|| {
                // Original private bindings and original compound; join precedes the continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Nloop: ::core::ffi::c_int = 0;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Cwan: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut Hwan: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                'port_c_scope_35084: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_35088: {
                        Nloop = OMPID * CGlobals::OneD_Nloop / Nthrds;
                        while Nloop
                            < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::OneD_Nloop / Nthrds
                        {
                            'port_c_scope_35092: {
                                dtime(&raw mut Stime_atom);
                                Mc_AN = *CGlobals::OneD2Mc_AN.offset(Nloop as isize);
                                h_AN = *CGlobals::OneD2h_AN.offset(Nloop as isize);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                Gh_AN =
                                    *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                                Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                'port_c_scope_35100: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                                        'port_c_scope_35125: {
                                            'port_c_scope_35126: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < *CGlobals::Spe_Total_CNO
                                                    .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_35130: {
                                                        *My_Ena_threads.offset(OMPID as isize) +=
                                                            (*(*(*(*(*(*CGlobals::DM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                + *(*(*(*(*(*CGlobals::DM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                * *(*(*(*CGlobals::HVNA
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                crate::port_openmp::port_critical(|| {
                                    *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                        Etime_atom - Stime_atom;
                                });
                            }
                            Nloop += 1;
                        }
                    }
                }
            });
        }
    }
    My_Ena = 0.0f64;
    'port_c_scope_35012: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            'port_c_scope_35056: {
                My_Ena += *My_Ena_threads.offset(Nloop as isize);
            }
            Nloop += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_Ena as *const ::core::ffi::c_void,
        &raw mut Ena as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    free(My_Ena_threads as *mut ::core::ffi::c_void);
    return Ena;
}
unsafe extern "C" fn Calc_Enl() -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut My_Enl: ::core::ffi::c_double = 0.;
    let mut Enl: ::core::ffi::c_double = 0.;
    let mut Zc: ::core::ffi::c_double = 0.;
    let mut Zh: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut dum2: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut My_Enl_threads: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let Nthrds0 = Port_AtomicI32::new(0);
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.

        'port_c_scope_33964: {
            Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);
        }
    });
    My_Enl_threads = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_33966: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            *My_Enl_threads.offset(Nloop as isize) = 0.0f64;
            Nloop += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_34037: {
            'port_c_scope_34513: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_34517: {
                        if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                            'port_c_scope_34855: {
                                Cont_Matrix0(
                                    *CGlobals::HNL.offset(spin as isize),
                                    *CGlobals::CntH0.offset(0 as ::core::ffi::c_int as isize),
                                );
                            }
                        }
                        crate::port_openmp::parallel(&|| {
                            // Original private bindings and original compound; join precedes the continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut Nloop: ::core::ffi::c_int = 0;
                            let mut Stime_atom: ::core::ffi::c_double = 0.;
                            let mut Mc_AN: ::core::ffi::c_int = 0;
                            let mut h_AN: ::core::ffi::c_int = 0;
                            let mut Gc_AN: ::core::ffi::c_int = 0;
                            let mut Cwan: ::core::ffi::c_int = 0;
                            let mut Gh_AN: ::core::ffi::c_int = 0;
                            let mut Hwan: ::core::ffi::c_int = 0;
                            let mut Etime_atom: ::core::ffi::c_double = 0.;
                            let mut i: ::core::ffi::c_int = 0;
                            let mut j: ::core::ffi::c_int = 0;
                            'port_c_scope_34519: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_34523: {
                                    Nloop = OMPID * CGlobals::OneD_Nloop / Nthrds;
                                    while Nloop
                                        < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::OneD_Nloop
                                            / Nthrds
                                    {
                                        'port_c_scope_34547: {
                                            dtime(&raw mut Stime_atom);
                                            Mc_AN = *CGlobals::OneD2Mc_AN.offset(Nloop as isize);
                                            h_AN = *CGlobals::OneD2h_AN.offset(Nloop as isize);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                                                'port_c_scope_34575: {
                                                    'port_c_scope_34666: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize)
                                                        {
                                                            'port_c_scope_34670: {
                                                                'port_c_scope_34671: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(Hwan as isize)
                                                                    {
                                                                        'port_c_scope_34675: {
                                                                            *My_Enl_threads.offset(OMPID as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::HNL.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_34576: {
                                                    'port_c_scope_34577: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize)
                                                        {
                                                            'port_c_scope_34581: {
                                                                'port_c_scope_34582: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(Hwan as isize)
                                                                    {
                                                                        'port_c_scope_34586: {
                                                                            *My_Enl_threads.offset(OMPID as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::CntH0.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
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
                                            dtime(&raw mut Etime_atom);
                                            crate::port_openmp::port_critical(|| {
                                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                                    Etime_atom - Stime_atom;
                                            });
                                        }
                                        Nloop += 1;
                                    }
                                }
                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                    *My_Enl_threads.offset(OMPID as isize) =
                                        2.0f64 * *My_Enl_threads.offset(OMPID as isize);
                                }
                            }
                        });
                    }
                    spin += 1;
                }
            }
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_34040: {
            crate::port_openmp::parallel(&|| {
                // Original private bindings and original compound; join precedes the continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Nloop: ::core::ffi::c_int = 0;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut Cwan: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut Hwan: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                'port_c_scope_34041: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_34045: {
                        Nloop = OMPID * CGlobals::OneD_Nloop / Nthrds;
                        while Nloop
                            < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::OneD_Nloop / Nthrds
                        {
                            'port_c_scope_34049: {
                                dtime(&raw mut Stime_atom);
                                Mc_AN = *CGlobals::OneD2Mc_AN.offset(Nloop as isize);
                                h_AN = *CGlobals::OneD2h_AN.offset(Nloop as isize);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                Gh_AN =
                                    *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                                Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                'port_c_scope_34057: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                                        'port_c_scope_34082: {
                                            'port_c_scope_34083: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < *CGlobals::Spe_Total_CNO
                                                    .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_34087: {
                                                        *My_Enl_threads.offset(OMPID as isize) +=
                                                            *(*(*(*(*(*CGlobals::DM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * *(*(*(*(*CGlobals::HNL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                - *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::iHNL0
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                + *(*(*(*(*(*CGlobals::DM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::HNL
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                - *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::iHNL0
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                + 2.0f64
                                                                    * *(*(*(*(*(*CGlobals::DM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::HNL
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                - 2.0f64
                                                                    * *(*(*(*(*(*CGlobals::DM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::iHNL0
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                crate::port_openmp::port_critical(|| {
                                    *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                        Etime_atom - Stime_atom;
                                });
                            }
                            Nloop += 1;
                        }
                    }
                }
            });
        }
    }
    My_Enl = 0.0f64;
    'port_c_scope_33969: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            'port_c_scope_34013: {
                My_Enl += *My_Enl_threads.offset(Nloop as isize);
            }
            Nloop += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_Enl as *const ::core::ffi::c_void,
        &raw mut Enl as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    free(My_Enl_threads as *mut ::core::ffi::c_void);
    return Enl;
}
unsafe extern "C" fn Calc_ECH() -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut My_ECH: ::core::ffi::c_double = 0.;
    let mut ECH: ::core::ffi::c_double = 0.;
    let mut Zc: ::core::ffi::c_double = 0.;
    let mut Zh: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut dum2: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut My_ECH_threads: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let Nthrds0 = Port_AtomicI32::new(0);
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.

        'port_c_scope_33031: {
            Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);
        }
    });
    My_ECH_threads = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_33033: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            *My_ECH_threads.offset(Nloop as isize) = 0.0f64;
            Nloop += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_33104: {
            'port_c_scope_33582: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_33586: {
                        crate::port_openmp::parallel(&|| {
                            // Original private bindings and original compound; join precedes the continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut Nloop: ::core::ffi::c_int = 0;
                            let mut Stime_atom: ::core::ffi::c_double = 0.;
                            let mut Mc_AN: ::core::ffi::c_int = 0;
                            let mut h_AN: ::core::ffi::c_int = 0;
                            let mut Gc_AN: ::core::ffi::c_int = 0;
                            let mut Cwan: ::core::ffi::c_int = 0;
                            let mut Gh_AN: ::core::ffi::c_int = 0;
                            let mut Hwan: ::core::ffi::c_int = 0;
                            let mut Etime_atom: ::core::ffi::c_double = 0.;
                            let mut i: ::core::ffi::c_int = 0;
                            let mut j: ::core::ffi::c_int = 0;
                            'port_c_scope_33587: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_33591: {
                                    Nloop = OMPID * CGlobals::OneD_Nloop / Nthrds;
                                    while Nloop
                                        < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::OneD_Nloop
                                            / Nthrds
                                    {
                                        'port_c_scope_33615: {
                                            dtime(&raw mut Stime_atom);
                                            Mc_AN = *CGlobals::OneD2Mc_AN.offset(Nloop as isize);
                                            h_AN = *CGlobals::OneD2h_AN.offset(Nloop as isize);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            'port_c_scope_33623: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_CNO
                                                    .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_33645: {
                                                        'port_c_scope_33646: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize)
                                                            {
                                                                'port_c_scope_33650: {
                                                                    *My_ECH_threads
                                                                    .offset(OMPID as isize) +=
                                                                    *(*(*(*(*(*CGlobals::DM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        * *(*(*(*(*CGlobals::HCH.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            dtime(&raw mut Etime_atom);
                                            crate::port_openmp::port_critical(|| {
                                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                                    Etime_atom - Stime_atom;
                                            });
                                        }
                                        Nloop += 1;
                                    }
                                }
                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                    *My_ECH_threads.offset(OMPID as isize) =
                                        2.0f64 * *My_ECH_threads.offset(OMPID as isize);
                                }
                            }
                        });
                    }
                    spin += 1;
                }
            }
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_33107: {
            crate::port_openmp::parallel(&|| {
                // Original private bindings and original compound; join precedes the continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Nloop: ::core::ffi::c_int = 0;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut Cwan: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut Hwan: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                'port_c_scope_33108: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_33112: {
                        Nloop = OMPID * CGlobals::OneD_Nloop / Nthrds;
                        while Nloop
                            < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::OneD_Nloop / Nthrds
                        {
                            'port_c_scope_33116: {
                                dtime(&raw mut Stime_atom);
                                Mc_AN = *CGlobals::OneD2Mc_AN.offset(Nloop as isize);
                                h_AN = *CGlobals::OneD2h_AN.offset(Nloop as isize);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                Gh_AN =
                                    *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                                Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                'port_c_scope_33124: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                                        'port_c_scope_33150: {
                                            'port_c_scope_33151: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < *CGlobals::Spe_Total_CNO
                                                    .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_33155: {
                                                        *My_ECH_threads.offset(OMPID as isize) +=
                                                            *(*(*(*(*(*CGlobals::DM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * *(*(*(*(*CGlobals::HCH
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                - *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::iHCH
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                + *(*(*(*(*(*CGlobals::DM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::HCH
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                - *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::iHCH
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                + 2.0f64
                                                                    * *(*(*(*(*(*CGlobals::DM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::HCH
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                - 2.0f64
                                                                    * *(*(*(*(*(*CGlobals::DM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::iHCH
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                crate::port_openmp::port_critical(|| {
                                    *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                        Etime_atom - Stime_atom;
                                });
                            }
                            Nloop += 1;
                        }
                    }
                }
            });
        }
    }
    My_ECH = 0.0f64;
    'port_c_scope_33036: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            'port_c_scope_33080: {
                My_ECH += *My_ECH_threads.offset(Nloop as isize);
            }
            Nloop += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_ECH as *const ::core::ffi::c_void,
        &raw mut ECH as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    free(My_ECH_threads as *mut ::core::ffi::c_void);
    return ECH;
}
unsafe extern "C" fn Calc_Ecore() -> ::core::ffi::c_double {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut My_Ecore: ::core::ffi::c_double = 0.;
    let mut Ecore: ::core::ffi::c_double = 0.;
    let mut Zc: ::core::ffi::c_double = 0.;
    let mut Zh: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut dum2: ::core::ffi::c_double = 0.;
    let mut My_Ecore_threads: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TmpEcore: ::core::ffi::c_double = 0.;
    let mut dEx: ::core::ffi::c_double = 0.;
    let mut dEy: ::core::ffi::c_double = 0.;
    let mut dEz: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut lx: ::core::ffi::c_double = 0.;
    let mut ly: ::core::ffi::c_double = 0.;
    let mut lz: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let Nthrds0 = Port_AtomicI32::new(0);
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_40057: {
            printf(b"  Force calculation #6\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.

        'port_c_scope_39438: {
            Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);
        }
    });
    My_Ecore_threads = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_39440: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            *My_Ecore_threads.offset(Nloop as isize) = 0.0f64;
            Nloop += 1;
        }
    }
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut Cwan: ::core::ffi::c_int = 0;
        let mut Zc: ::core::ffi::c_double = 0.;
        let mut dEx: ::core::ffi::c_double = 0.;
        let mut dEy: ::core::ffi::c_double = 0.;
        let mut dEz: ::core::ffi::c_double = 0.;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut Rn: ::core::ffi::c_int = 0;
        let mut Hwan: ::core::ffi::c_int = 0;
        let mut Zh: ::core::ffi::c_double = 0.;
        let mut r: ::core::ffi::c_double = 0.;
        let mut lx: ::core::ffi::c_double = 0.;
        let mut ly: ::core::ffi::c_double = 0.;
        let mut lz: ::core::ffi::c_double = 0.;
        let mut dum: ::core::ffi::c_double = 0.;
        let mut dum2: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut TmpEcore: ::core::ffi::c_double = 0.;
        'port_c_scope_39441: {
            OMPID = omp_get_thread_num();
            Nthrds = omp_get_num_threads();
            Nprocs = omp_get_num_procs();
            'port_c_scope_39513: {
                Mc_AN = OMPID * CGlobals::Matomnum / Nthrds + 1 as ::core::ffi::c_int;
                while Mc_AN
                    < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::Matomnum / Nthrds
                        + 1 as ::core::ffi::c_int
                {
                    'port_c_scope_39517: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        Zc = *CGlobals::Spe_Core_Charge.offset(Cwan as isize);
                        dEx = 0.0f64;
                        dEy = 0.0f64;
                        dEz = 0.0f64;
                        TmpEcore = 0.0f64;
                        'port_c_scope_39526: {
                            h_AN = 1 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_39675: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    Zh = *CGlobals::Spe_Core_Charge.offset(Hwan as isize);
                                    r = *(*CGlobals::Dis.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    if r < 1.0e-10f64 {
                                        r = 1.0e-10f64;
                                    }
                                    lx = (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::atv.offset(Rn as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        / r;
                                    ly = (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::atv.offset(Rn as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        / r;
                                    lz = (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::atv.offset(Rn as isize))
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        / r;
                                    dum = Zc * Zh / r;
                                    dum2 = dum / r;
                                    TmpEcore += dum;
                                    dEx = dEx - lx * dum2;
                                    dEy = dEy - ly * dum2;
                                    dEz = dEz - lz * dum2;
                                }
                                h_AN += 1;
                            }
                        }
                        *My_Ecore_threads.offset(OMPID as isize) += 0.50f64 * TmpEcore;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(17 as ::core::ffi::c_int as isize) += dEx;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(18 as ::core::ffi::c_int as isize) += dEy;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(19 as ::core::ffi::c_int as isize) += dEz;
                        if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
                            'port_c_scope_39589: {
                                *(*(*CGlobals::DecEscc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize) = 0.25f64 * TmpEcore;
                                *(*(*CGlobals::DecEscc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize) = 0.25f64 * TmpEcore;
                            }
                        }
                        if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                            'port_c_scope_39555: {
                                printf(
                                b"<Total_Ene>  force(6) myid=%2d  Mc_AN=%2d Gc_AN=%2d  %15.12f %15.12f %15.12f\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                myid,
                                Mc_AN,
                                Gc_AN,
                                dEx,
                                dEy,
                                dEz,
                            );
                                fflush(CGlobals::stdout);
                            }
                        }
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += 1;
                }
            }
        }
    });
    My_Ecore = 0.0f64;
    'port_c_scope_39443: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            'port_c_scope_39487: {
                My_Ecore += *My_Ecore_threads.offset(Nloop as isize);
            }
            Nloop += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_Ecore as *const ::core::ffi::c_void,
        &raw mut Ecore as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    free(My_Ecore_threads as *mut ::core::ffi::c_void);
    return Ecore;
}
unsafe extern "C" fn Calc_EH0(mut MD_iter: ::core::ffi::c_int) -> ::core::ffi::c_double {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut gnum: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut Nd: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut bc: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut r1: ::core::ffi::c_double = 0.;
    let mut r2: ::core::ffi::c_double = 0.;
    let mut rho0: ::core::ffi::c_double = 0.;
    let mut xx: ::core::ffi::c_double = 0.;
    let mut Scale_Grid_Ecut: ::core::ffi::c_double = 0.;
    let mut TmpEH0: ::core::ffi::c_double = 0.;
    let mut EH0ij: [::core::ffi::c_double; 4] = [0.; 4];
    let mut My_EH0: ::core::ffi::c_double = 0.;
    let mut EH0: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut Fx: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Fy: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Fz: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut g0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut dEx: ::core::ffi::c_double = 0.;
    let mut dEy: ::core::ffi::c_double = 0.;
    let mut dEz: ::core::ffi::c_double = 0.;
    let mut Dx: ::core::ffi::c_double = 0.;
    let mut Sx: ::core::ffi::c_double = 0.;
    let mut Z1: ::core::ffi::c_double = 0.;
    let mut Z2: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut My_dEx: ::core::ffi::c_double = 0.;
    let mut My_dEy: ::core::ffi::c_double = 0.;
    let mut My_dEz: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let Nthrds0 = Port_AtomicI32::new(0);
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    let mut My_EH0_threads: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Fx = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    Fy = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    Fz = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    if MD_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_38638: {
            dtime(&raw mut stime);
            Scale_Grid_Ecut = 16.0f64 * 600.0f64;
            CGlobals::Max_Nd = 0 as ::core::ffi::c_int;
            'port_c_scope_38642: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_39236: {
                        *CGlobals::Spe_Spe2Ban.offset(wan as isize) = wan;
                        bc = *CGlobals::Spe_Atom_Cut1.offset(wan as isize);
                        dx = PI / sqrt(Scale_Grid_Ecut);
                        Nd = 2 as ::core::ffi::c_int * (bc / dx) as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        if CGlobals::Max_Nd < Nd {
                            CGlobals::Max_Nd = Nd;
                        }
                    }
                    wan += 1;
                }
            }
            CGlobals::Max_TGN_EH0 = 0 as ::core::ffi::c_int;
            'port_c_scope_38644: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_39123: {
                        *CGlobals::Spe_Spe2Ban.offset(wan as isize) = wan;
                        bc = *CGlobals::Spe_Atom_Cut1.offset(wan as isize);
                        dx = PI / sqrt(Scale_Grid_Ecut);
                        Nd = 2 as ::core::ffi::c_int * (bc / dx) as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        dx = 2.0f64 * bc / (Nd - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
                        gnum = Nd * CoarseGL_Mesh;
                        if CGlobals::Max_TGN_EH0 < gnum {
                            CGlobals::Max_TGN_EH0 = gnum;
                        }
                        if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                            'port_c_scope_39133: {
                                printf(
                                    b"<Calc_EH0> A spe=%2d 1D-grids=%2d 3D-grids=%2d\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    wan,
                                    Nd,
                                    gnum,
                                );
                                fflush(CGlobals::stdout);
                            }
                        }
                    }
                    wan += 1;
                }
            }
            CGlobals::Max_TGN_EH0 += 10 as ::core::ffi::c_int;
            Allocate_Arrays(4 as ::core::ffi::c_int);
            crate::port_openmp::parallel(&|| {
                // Original private bindings and original compound; join precedes the continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut wan: ::core::ffi::c_int = 0;
                let mut bc: ::core::ffi::c_double = 0.;
                let mut dx: ::core::ffi::c_double = 0.;
                let mut Nd: ::core::ffi::c_int = 0;
                let mut gnum: ::core::ffi::c_int = 0;
                let mut n1: ::core::ffi::c_int = 0;
                let mut n2: ::core::ffi::c_int = 0;
                let mut n3: ::core::ffi::c_int = 0;
                let mut x: ::core::ffi::c_double = 0.;
                let mut y: ::core::ffi::c_double = 0.;
                let mut z: ::core::ffi::c_double = 0.;
                let mut tmp0: ::core::ffi::c_double = 0.;
                let mut r1: ::core::ffi::c_double = 0.;
                let mut rho0: ::core::ffi::c_double = 0.;
                let mut g0: *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<::core::ffi::c_double>();
                let mut Sx: ::core::ffi::c_double = 0.;
                let mut Dx: ::core::ffi::c_double = 0.;
                let mut xx: ::core::ffi::c_double = 0.;
                'port_c_scope_38647: {
                    let mut l: ::core::ffi::c_int = 0;
                    let mut p: ::core::ffi::c_int = 0;
                    g0 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::Max_Nd as size_t),
                    ) as *mut ::core::ffi::c_double;
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_38684: {
                        wan = OMPID * CGlobals::SpeciesNum / Nthrds;
                        while wan
                            < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::SpeciesNum / Nthrds
                        {
                            'port_c_scope_38696: {
                                *CGlobals::Spe_Spe2Ban.offset(wan as isize) = wan;
                                bc = *CGlobals::Spe_Atom_Cut1.offset(wan as isize);
                                dx = PI / sqrt(Scale_Grid_Ecut);
                                Nd = 2 as ::core::ffi::c_int * (bc / dx) as ::core::ffi::c_int
                                    + 1 as ::core::ffi::c_int;
                                dx = 2.0f64 * bc
                                    / (Nd - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
                                *CGlobals::dv_EH0.offset(wan as isize) = dx;
                                'port_c_scope_38703: {
                                    n1 = 0 as ::core::ffi::c_int;
                                    while n1 < Nd {
                                        'port_c_scope_38971: {
                                            *g0.offset(n1 as isize) =
                                                dx * n1 as ::core::ffi::c_double - bc;
                                        }
                                        n1 += 1;
                                    }
                                }
                                gnum = 0 as ::core::ffi::c_int;
                                y = 0.0f64;
                                Sx = *CGlobals::Spe_Atom_Cut1.offset(wan as isize) + 0.0f64;
                                Dx = *CGlobals::Spe_Atom_Cut1.offset(wan as isize) - 0.0f64;
                                'port_c_scope_38708: {
                                    n3 = 0 as ::core::ffi::c_int;
                                    while n3 < Nd {
                                        'port_c_scope_38749: {
                                            z = *g0.offset(n3 as isize);
                                            tmp0 = z * z;
                                            'port_c_scope_38752: {
                                                n1 = 0 as ::core::ffi::c_int;
                                                while n1 < CoarseGL_Mesh {
                                                    'port_c_scope_38756: {
                                                        x = 0.50f64
                                                            * (Dx
                                                                * CGlobals::CoarseGL_Abscissae
                                                                    [n1 as usize]
                                                                + Sx);
                                                        xx = 0.5f64 * log(x * x + tmp0);
                                                        *(*CGlobals::GridX_EH0
                                                            .offset(wan as isize))
                                                        .offset(gnum as isize) = x;
                                                        *(*CGlobals::GridY_EH0
                                                            .offset(wan as isize))
                                                        .offset(gnum as isize) = y;
                                                        *(*CGlobals::GridZ_EH0
                                                            .offset(wan as isize))
                                                        .offset(gnum as isize) = z;
                                                        rho0 = KumoF(
                                                            *CGlobals::Spe_Num_Mesh_PAO
                                                                .offset(wan as isize),
                                                            xx,
                                                            *CGlobals::Spe_PAO_XV
                                                                .offset(wan as isize),
                                                            *CGlobals::Spe_PAO_RV
                                                                .offset(wan as isize),
                                                            *CGlobals::Spe_Atomic_Den
                                                                .offset(wan as isize),
                                                        );
                                                        *(*CGlobals::Arho_EH0
                                                            .offset(wan as isize))
                                                        .offset(gnum as isize) = rho0;
                                                        *(*CGlobals::Wt_EH0.offset(wan as isize))
                                                            .offset(gnum as isize) = PI
                                                            * x
                                                            * CGlobals::CoarseGL_Weight
                                                                [n1 as usize]
                                                            * Dx;
                                                        gnum += 1;
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                        }
                                        n3 += 1;
                                    }
                                }
                                *CGlobals::TGN_EH0.offset(wan as isize) = gnum;
                                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                    'port_c_scope_38712: {
                                        printf(
                                            b"<Calc_EH0> B spe=%2d 1D-grids=%2d 3D-grids=%2d\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            wan,
                                            Nd,
                                            gnum,
                                        );
                                        fflush(CGlobals::stdout);
                                    }
                                }
                            }
                            wan += 1;
                        }
                    }
                    free(g0 as *mut ::core::ffi::c_void);
                }
            });
            dtime(&raw mut etime);
            if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
                'port_c_scope_38651: {
                    printf(
                        b"Time for part1 of EH0=%18.5f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        etime - stime,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    if MD_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_38082: {
            'port_c_scope_38083: {
                wan1 = 0 as ::core::ffi::c_int;
                while wan1 < CGlobals::SpeciesNum {
                    'port_c_scope_38087: {
                        r1 = *CGlobals::Spe_Atom_Cut1.offset(wan1 as isize);
                        Z1 = *CGlobals::Spe_Core_Charge.offset(wan1 as isize);
                        'port_c_scope_38090: {
                            wan2 = 0 as ::core::ffi::c_int;
                            while wan2 < CGlobals::SpeciesNum {
                                'port_c_scope_38094: {
                                    EH0_TwoCenter_at_Cutoff(
                                        wan1,
                                        wan2,
                                        &raw mut EH0ij as *mut ::core::ffi::c_double,
                                    );
                                    r2 = *CGlobals::Spe_Atom_Cut1.offset(wan2 as isize);
                                    Z2 = *CGlobals::Spe_Core_Charge.offset(wan2 as isize);
                                    tmp0 = Z1 * Z2 / (r1 + r2);
                                    if 1.0e-20f64 < fabs(EH0ij[0 as ::core::ffi::c_int as usize]) {
                                        'port_c_scope_38101: {
                                            *(*CGlobals::EH0_scaling.offset(wan1 as isize))
                                                .offset(wan2 as isize) =
                                                tmp0 / EH0ij[0 as ::core::ffi::c_int as usize];
                                        }
                                    } else {
                                        'port_c_scope_38102: {
                                            *(*CGlobals::EH0_scaling.offset(wan1 as isize))
                                                .offset(wan2 as isize) = 0.0f64;
                                        }
                                    }
                                }
                                wan2 += 1;
                            }
                        }
                    }
                    wan1 += 1;
                }
            }
        }
    }
    dtime(&raw mut stime);
    'port_c_scope_36652: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_38043: {
                *Fx.offset(Mc_AN as isize) = 0.0f64;
                *Fy.offset(Mc_AN as isize) = 0.0f64;
                *Fz.offset(Mc_AN as isize) = 0.0f64;
            }
            Mc_AN += 1;
        }
    }
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.

        'port_c_scope_36653: {
            Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);
        }
    });
    My_EH0_threads = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_36655: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            *My_EH0_threads.offset(Nloop as isize) = 0.0f64;
            Nloop += 1;
        }
    }
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut wan1: ::core::ffi::c_int = 0;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut wan2: ::core::ffi::c_int = 0;
        let mut factor: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut TmpEH0: ::core::ffi::c_double = 0.;
        'port_c_scope_36656: {
            let mut l: ::core::ffi::c_int = 0;
            let mut p: ::core::ffi::c_int = 0;
            let mut EH0ij: [::core::ffi::c_double; 4] = [0.; 4];
            OMPID = omp_get_thread_num();
            Nthrds = omp_get_num_threads();
            Nprocs = omp_get_num_procs();
            'port_c_scope_36977: {
                Mc_AN = OMPID * CGlobals::Matomnum / Nthrds + 1 as ::core::ffi::c_int;
                while Mc_AN
                    < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::Matomnum / Nthrds
                        + 1 as ::core::ffi::c_int
                {
                    'port_c_scope_36981: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        TmpEH0 = 0.0f64;
                        'port_c_scope_36986: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_37061: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    if h_AN == 0 as ::core::ffi::c_int {
                                        factor = 1.0f64;
                                    } else {
                                        factor = *(*CGlobals::EH0_scaling.offset(wan1 as isize))
                                            .offset(wan2 as isize);
                                    }
                                    EH0_TwoCenter(
                                        Gc_AN,
                                        h_AN,
                                        &raw mut EH0ij as *mut ::core::ffi::c_double,
                                    );
                                    TmpEH0 -=
                                        0.250f64 * factor * EH0ij[0 as ::core::ffi::c_int as usize];
                                    *Fx.offset(Mc_AN as isize) = *Fx.offset(Mc_AN as isize)
                                        - 0.5f64 * factor * EH0ij[1 as ::core::ffi::c_int as usize];
                                    *Fy.offset(Mc_AN as isize) = *Fy.offset(Mc_AN as isize)
                                        - 0.5f64 * factor * EH0ij[2 as ::core::ffi::c_int as usize];
                                    *Fz.offset(Mc_AN as isize) = *Fz.offset(Mc_AN as isize)
                                        - 0.5f64 * factor * EH0ij[3 as ::core::ffi::c_int as usize];
                                    if h_AN == 0 as ::core::ffi::c_int {
                                        factor = 1.0f64;
                                    } else {
                                        factor = *(*CGlobals::EH0_scaling.offset(wan2 as isize))
                                            .offset(wan1 as isize);
                                    }
                                    EH0_TwoCenter(
                                        Gh_AN,
                                        *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                        &raw mut EH0ij as *mut ::core::ffi::c_double,
                                    );
                                    TmpEH0 -=
                                        0.250f64 * factor * EH0ij[0 as ::core::ffi::c_int as usize];
                                    *Fx.offset(Mc_AN as isize) = *Fx.offset(Mc_AN as isize)
                                        + 0.5f64 * factor * EH0ij[1 as ::core::ffi::c_int as usize];
                                    *Fy.offset(Mc_AN as isize) = *Fy.offset(Mc_AN as isize)
                                        + 0.5f64 * factor * EH0ij[2 as ::core::ffi::c_int as usize];
                                    *Fz.offset(Mc_AN as isize) = *Fz.offset(Mc_AN as isize)
                                        + 0.5f64 * factor * EH0ij[3 as ::core::ffi::c_int as usize];
                                }
                                h_AN += 1;
                            }
                        }
                        *My_EH0_threads.offset(OMPID as isize) += TmpEH0;
                        if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
                            'port_c_scope_37010: {
                                *(*(*CGlobals::DecEscc
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(Mc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize) += 0.5f64 * TmpEH0;
                                *(*(*CGlobals::DecEscc
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(Mc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize) += 0.5f64 * TmpEH0;
                            }
                        }
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += 1;
                }
            }
        }
    });
    My_EH0 = 0.0f64;
    'port_c_scope_36658: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            'port_c_scope_36949: {
                My_EH0 += *My_EH0_threads.offset(Nloop as isize);
            }
            Nloop += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_EH0 as *const ::core::ffi::c_void,
        &raw mut EH0 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    free(My_EH0_threads as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    if myid == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_36881: {
            printf(
                b"Time for part2 of EH0=%18.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_36858: {
            printf(b"  Force calculation #7\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    'port_c_scope_36664: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_36746: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                    'port_c_scope_36799: {
                        printf(
                            b"<Total_Ene>  force(7) myid=%2d  Mc_AN=%2d Gc_AN=%2d  %15.12f %15.12f %15.12f\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            myid,
                            Mc_AN,
                            Gc_AN,
                            *Fx.offset(Mc_AN as isize),
                            *Fy.offset(Mc_AN as isize),
                            *Fz.offset(Mc_AN as isize),
                        );
                        fflush(CGlobals::stdout);
                    }
                }
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(17 as ::core::ffi::c_int as isize) += *Fx.offset(Mc_AN as isize);
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(18 as ::core::ffi::c_int as isize) += *Fy.offset(Mc_AN as isize);
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(19 as ::core::ffi::c_int as isize) += *Fz.offset(Mc_AN as isize);
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_36665: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_36697: {
                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                MPI_Bcast(
                    (*CGlobals::Gxyz.offset(Gc_AN as isize))
                        .offset(17 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    3 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            Gc_AN += 1;
        }
    }
    free(Fx as *mut ::core::ffi::c_void);
    free(Fy as *mut ::core::ffi::c_void);
    free(Fz as *mut ::core::ffi::c_void);
    return EH0;
}
unsafe extern "C" fn Calc_Edc(mut ECE: *mut ::core::ffi::c_double) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut numS: ::core::ffi::c_int = 0;
    let mut numR: ::core::ffi::c_int = 0;
    let mut My_GNum: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut Ng1: ::core::ffi::c_int = 0;
    let mut Ng2: ::core::ffi::c_int = 0;
    let mut Ng3: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut MNc: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut DN: ::core::ffi::c_int = 0;
    let mut LN: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut n2D: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut EXC: [::core::ffi::c_double; 2] = [0.; 2];
    let mut EH1: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tot_den: ::core::ffi::c_double = 0.;
    let mut My_EXC: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_EH1: ::core::ffi::c_double = 0.;
    let mut My_EXC_VolumeTerm: [::core::ffi::c_double; 2] = [0.; 2];
    let mut EXC_VolumeTerm: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_Eef: ::core::ffi::c_double = 0.;
    let mut Eef: ::core::ffi::c_double = 0.;
    let mut sum_charge: ::core::ffi::c_double = 0.;
    let mut My_charge: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gradxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut sden: [::core::ffi::c_double; 2] = [0.; 2];
    let mut tden: ::core::ffi::c_double = 0.;
    let mut aden: ::core::ffi::c_double = 0.;
    let mut pden: [::core::ffi::c_double; 2] = [0.; 2];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    spinmax = super::Set_XC_Grid::Port_xc_grid::spin_limit(CGlobals::SpinP_switch);
    XC_P_switch = 1 as ::core::ffi::c_int;
    super::Set_XC_Grid::Port_xc_grid::potential(2 as ::core::ffi::c_int, XC_P_switch, myid);
    My_EH1 = 0.0f64;
    My_EXC[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_EXC[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_27431: {
        BN = 0 as ::core::ffi::c_int;
        while BN < CGlobals::My_NumGridB_AB {
            'port_c_scope_27595: {
                sden[0 as ::core::ffi::c_int as usize] = *(*CGlobals::Density_Grid_B
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(BN as isize);
                sden[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Density_Grid_B
                    .offset(1 as ::core::ffi::c_int as isize))
                .offset(BN as isize);
                tden =
                    sden[0 as ::core::ffi::c_int as usize] + sden[1 as ::core::ffi::c_int as usize];
                My_EH1 -= tden * *CGlobals::dVHart_Grid_B.offset(BN as isize);
                'port_c_scope_27600: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= spinmax {
                        'port_c_scope_27604: {
                            My_EXC[spin as usize] -= sden[spin as usize]
                                * *(*CGlobals::Vxc_Grid_B.offset(spin as isize))
                                    .offset(BN as isize);
                        }
                        spin += 1;
                    }
                }
            }
            BN += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    My_EH1 *= CGlobals::GridVol;
    My_EXC[0 as ::core::ffi::c_int as usize] *= CGlobals::GridVol;
    My_EXC[1 as ::core::ffi::c_int as usize] *= CGlobals::GridVol;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Allreduce(
        &raw mut My_EH1 as *const ::core::ffi::c_void,
        &raw mut EH1 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    'port_c_scope_27438: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= spinmax {
            'port_c_scope_27490: {
                MPI_Allreduce(
                    (&raw mut My_EXC as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    (&raw mut EXC as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        EXC[1 as ::core::ffi::c_int as usize] = EXC[0 as ::core::ffi::c_int as usize];
    }
    *ECE.offset(15 as ::core::ffi::c_int as isize) = EH1;
    *ECE.offset(16 as ::core::ffi::c_int as isize) = EXC[0 as ::core::ffi::c_int as usize];
    *ECE.offset(17 as ::core::ffi::c_int as isize) = EXC[1 as ::core::ffi::c_int as usize];
}
unsafe extern "C" fn Calc_EXC_EH1(mut ECE: *mut ::core::ffi::c_double) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut numS: ::core::ffi::c_int = 0;
    let mut numR: ::core::ffi::c_int = 0;
    let mut My_GNum: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut Ng1: ::core::ffi::c_int = 0;
    let mut Ng2: ::core::ffi::c_int = 0;
    let mut Ng3: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut MNc: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut DN: ::core::ffi::c_int = 0;
    let mut LN: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut n2D: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut EXC: [::core::ffi::c_double; 2] = [0.; 2];
    let mut EH1: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tot_den: ::core::ffi::c_double = 0.;
    let mut My_EXC: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_EH1: ::core::ffi::c_double = 0.;
    let mut My_EXC_VolumeTerm: [::core::ffi::c_double; 2] = [0.; 2];
    let mut EXC_VolumeTerm: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_Eef: ::core::ffi::c_double = 0.;
    let mut Eef: ::core::ffi::c_double = 0.;
    let mut My_Ena: ::core::ffi::c_double = 0.;
    let mut Ena: ::core::ffi::c_double = 0.;
    let mut sum_charge: ::core::ffi::c_double = 0.;
    let mut My_charge: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gradxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut sden: [::core::ffi::c_double; 2] = [0.; 2];
    let mut tden: ::core::ffi::c_double = 0.;
    let mut aden: ::core::ffi::c_double = 0.;
    let mut pden: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut den: ::core::ffi::c_double = 0.;
    let mut charge: ::core::ffi::c_double = 0.;
    let mut cden_BG: ::core::ffi::c_double = 0.;
    let mut E_dpx: ::core::ffi::c_double = 0.;
    let mut E_dpy: ::core::ffi::c_double = 0.;
    let mut E_dpz: ::core::ffi::c_double = 0.;
    let mut E_dpx_BG: ::core::ffi::c_double = 0.;
    let mut E_dpy_BG: ::core::ffi::c_double = 0.;
    let mut E_dpz_BG: ::core::ffi::c_double = 0.;
    let mut C_dpx: ::core::ffi::c_double = 0.;
    let mut C_dpy: ::core::ffi::c_double = 0.;
    let mut C_dpz: ::core::ffi::c_double = 0.;
    let mut My_E_dpx_BG: ::core::ffi::c_double = 0.;
    let mut My_E_dpy_BG: ::core::ffi::c_double = 0.;
    let mut My_E_dpz_BG: ::core::ffi::c_double = 0.;
    let mut My_E_dpx: ::core::ffi::c_double = 0.;
    let mut My_E_dpy: ::core::ffi::c_double = 0.;
    let mut My_E_dpz: ::core::ffi::c_double = 0.;
    let mut My_C_dpx: ::core::ffi::c_double = 0.;
    let mut My_C_dpy: ::core::ffi::c_double = 0.;
    let mut My_C_dpz: ::core::ffi::c_double = 0.;
    let mut AbsD: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut y0: ::core::ffi::c_double = 0.;
    let mut z0: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut rs: ::core::ffi::c_double = 0.;
    let mut re: ::core::ffi::c_double = 0.;
    let mut ts: ::core::ffi::c_double = 0.;
    let mut te: ::core::ffi::c_double = 0.;
    let mut ps: ::core::ffi::c_double = 0.;
    let mut pe: ::core::ffi::c_double = 0.;
    let mut Sp: ::core::ffi::c_double = 0.;
    let mut Dp: ::core::ffi::c_double = 0.;
    let mut St: ::core::ffi::c_double = 0.;
    let mut Dt: ::core::ffi::c_double = 0.;
    let mut Sr: ::core::ffi::c_double = 0.;
    let mut Dr: ::core::ffi::c_double = 0.;
    let mut r1: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut dx1: ::core::ffi::c_double = 0.;
    let mut dy1: ::core::ffi::c_double = 0.;
    let mut dz1: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut z1: ::core::ffi::c_double = 0.;
    let mut den0: ::core::ffi::c_double = 0.;
    let mut exc0: ::core::ffi::c_double = 0.;
    let mut w: ::core::ffi::c_double = 0.;
    let mut sumr: ::core::ffi::c_double = 0.;
    let mut sumt: ::core::ffi::c_double = 0.;
    let mut sumrx: ::core::ffi::c_double = 0.;
    let mut sumtx: ::core::ffi::c_double = 0.;
    let mut sumry: ::core::ffi::c_double = 0.;
    let mut sumty: ::core::ffi::c_double = 0.;
    let mut sumrz: ::core::ffi::c_double = 0.;
    let mut sumtz: ::core::ffi::c_double = 0.;
    let mut gden0: ::core::ffi::c_double = 0.;
    let mut vxc0: ::core::ffi::c_double = 0.;
    let mut My_sumr: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut My_sumrx: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut My_sumry: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut My_sumrz: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ir: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut file_DPM: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".dpm\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp_DPM: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();

    let Nthrds0 = Port_AtomicI32::new(0);

    let mut Nloop: ::core::ffi::c_int = 0;
    (numprocs, myid) = crate::native::port_comm_info(CGlobals::mpi_comm_level1.cast());
    spinmax = super::Set_XC_Grid::Port_xc_grid::spin_limit(CGlobals::SpinP_switch);
    XC_P_switch = 0 as ::core::ffi::c_int;
    super::Set_XC_Grid::Port_xc_grid::potential(2 as ::core::ffi::c_int, XC_P_switch, myid);
    XC_P_switch = 0 as ::core::ffi::c_int;
    'port_c_scope_28146: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_32540: {
                tot_den = *CGlobals::ADensity_Grid_B.offset(BN_AB as isize)
                    + *CGlobals::ADensity_Grid_B.offset(BN_AB as isize);
                if CGlobals::PCC_switch == 1 as ::core::ffi::c_int {
                    'port_c_scope_32561: {
                        tot_den += *(*CGlobals::PCCDensity_Grid_B
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(BN_AB as isize)
                            + *(*CGlobals::PCCDensity_Grid_B
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(BN_AB as isize);
                    }
                }
                *CGlobals::RefVxc_Grid_B.offset(BN_AB as isize) =
                    XC_Ceperly_Alder(tot_den, XC_P_switch);
            }
            BN_AB += 1;
        }
    }
    My_Ena = 0.0f64;
    My_Eef = 0.0f64;
    My_EH1 = 0.0f64;
    My_EXC[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_EXC[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_28152: {
        BN = 0 as ::core::ffi::c_int;
        while BN < CGlobals::My_NumGridB_AB {
            'port_c_scope_32253: {
                sden[0 as ::core::ffi::c_int as usize] = *(*CGlobals::Density_Grid_B
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(BN as isize);
                sden[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Density_Grid_B
                    .offset(1 as ::core::ffi::c_int as isize))
                .offset(BN as isize);
                tden =
                    sden[0 as ::core::ffi::c_int as usize] + sden[1 as ::core::ffi::c_int as usize];
                aden = *CGlobals::ADensity_Grid_B.offset(BN as isize);
                pden[0 as ::core::ffi::c_int as usize] = *(*CGlobals::PCCDensity_Grid_B
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(BN as isize);
                pden[1 as ::core::ffi::c_int as usize] = *(*CGlobals::PCCDensity_Grid_B
                    .offset(1 as ::core::ffi::c_int as isize))
                .offset(BN as isize);
                if CGlobals::ProExpn_VNA == 0 as ::core::ffi::c_int {
                    My_Ena += tden * *CGlobals::VNA_Grid_B.offset(BN as isize);
                }
                if CGlobals::E_Field_switch == 1 as ::core::ffi::c_int {
                    My_Eef += tden * *CGlobals::VEF_Grid_B.offset(BN as isize);
                }
                My_EH1 += (tden - 2.0f64 * aden) * *CGlobals::dVHart_Grid_B.offset(BN as isize);
                if CGlobals::Exc0_correction_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_32265: {
                        'port_c_scope_32314: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= spinmax {
                                'port_c_scope_32318: {
                                    My_EXC[spin as usize] += (sden[spin as usize]
                                        + pden[spin as usize])
                                        * *(*CGlobals::Vxc_Grid_B.offset(spin as isize))
                                            .offset(BN as isize)
                                        - (aden + pden[spin as usize])
                                            * *CGlobals::RefVxc_Grid_B.offset(BN as isize);
                                }
                                spin += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_32266: {
                        'port_c_scope_32267: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= spinmax {
                                'port_c_scope_32271: {
                                    My_EXC[spin as usize] += (sden[spin as usize]
                                        + pden[spin as usize])
                                        * *(*CGlobals::Vxc_Grid_B.offset(spin as isize))
                                            .offset(BN as isize);
                                }
                                spin += 1;
                            }
                        }
                    }
                }
            }
            BN += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if CGlobals::ProExpn_VNA == 0 as ::core::ffi::c_int {
        'port_c_scope_32185: {
            if CGlobals::F_VNA_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_32188: {
                    My_Ena *= CGlobals::GridVol;
                    MPI_Allreduce(
                        &raw mut My_Ena as *const ::core::ffi::c_void,
                        &raw mut Ena as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_DOUBLE,
                        MPI_SUM,
                        CGlobals::mpi_comm_level1,
                    );
                    *ECE.offset(3 as ::core::ffi::c_int as isize) = Ena;
                }
            } else {
                'port_c_scope_32189: {
                    *ECE.offset(3 as ::core::ffi::c_int as isize) = 0.0f64;
                }
            }
        }
    }
    if CGlobals::E_Field_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_32130: {
            My_Eef *= CGlobals::GridVol;
            MPI_Allreduce(
                &raw mut My_Eef as *const ::core::ffi::c_void,
                &raw mut Eef as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            *ECE.offset(12 as ::core::ffi::c_int as isize) = Eef;
        }
    } else {
        'port_c_scope_32131: {
            *ECE.offset(12 as ::core::ffi::c_int as isize) = 0.0f64;
        }
    }
    if CGlobals::F_VEF_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_32118: {
            *ECE.offset(12 as ::core::ffi::c_int as isize) = 0.0f64;
        }
    }
    My_EH1 *= 0.5f64 * CGlobals::GridVol;
    My_EXC[0 as ::core::ffi::c_int as usize] *= CGlobals::GridVol;
    My_EXC[1 as ::core::ffi::c_int as usize] *= CGlobals::GridVol;
    My_EXC_VolumeTerm[0 as ::core::ffi::c_int as usize] = My_EXC[0 as ::core::ffi::c_int as usize];
    My_EXC_VolumeTerm[1 as ::core::ffi::c_int as usize] = My_EXC[1 as ::core::ffi::c_int as usize];
    if CGlobals::Exc0_correction_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_30068: {
            let mut Leb_Grid_XYZW: *mut *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
            Leb_Grid_XYZW = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Num_Leb_Grid as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_30071: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Num_Leb_Grid {
                    'port_c_scope_32038: {
                        let fresh8 = &raw mut *Leb_Grid_XYZW.offset(i as isize);
                        *fresh8 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            Set_Lebedev_Grid(CGlobals::Num_Leb_Grid, Leb_Grid_XYZW);
            crate::port_openmp::parallel(&|| {
                // Original private bindings and original compound; join precedes the continuation.

                'port_c_scope_30073: {
                    Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);
                }
            });
            'port_c_scope_30074: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_31974: {
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(41 as ::core::ffi::c_int as isize) = 0.0f64;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(42 as ::core::ffi::c_int as isize) = 0.0f64;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(43 as ::core::ffi::c_int as isize) = 0.0f64;
                    }
                    Gc_AN += 1;
                }
            }
            rs = 0.0f64;
            sum = 0.0f64;
            'port_c_scope_30077: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_30262: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        re = *CGlobals::Spe_Atom_Cut1.offset(Cwan as isize);
                        Sr = re + rs;
                        Dr = re - rs;
                        let mut My_sumr: *mut ::core::ffi::c_double =
                            ::core::ptr::null_mut::<::core::ffi::c_double>();
                        let mut My_sumrx: *mut *mut ::core::ffi::c_double =
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                        let mut My_sumry: *mut *mut ::core::ffi::c_double =
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                        let mut My_sumrz: *mut *mut ::core::ffi::c_double =
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                        My_sumr = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_30270: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Nthrds0.load(Port_Ordering::Relaxed) {
                                *My_sumr.offset(i as isize) = 0.0f64;
                                i += 1;
                            }
                        }
                        My_sumrx = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_30272: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Nthrds0.load(Port_Ordering::Relaxed) {
                                'port_c_scope_31811: {
                                    let fresh9 = &raw mut *My_sumrx.offset(i as isize);
                                    *fresh9 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_31813: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_31817: {
                                                *(*My_sumrx.offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        My_sumry = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_30274: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Nthrds0.load(Port_Ordering::Relaxed) {
                                'port_c_scope_31733: {
                                    let fresh10 = &raw mut *My_sumry.offset(i as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_31735: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_31739: {
                                                *(*My_sumry.offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        My_sumrz = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_30276: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Nthrds0.load(Port_Ordering::Relaxed) {
                                'port_c_scope_31654: {
                                    let fresh11 = &raw mut *My_sumrz.offset(i as isize);
                                    *fresh11 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_31656: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_31660: {
                                                *(*My_sumrz.offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        {
                            let i = &raw mut i;
                            crate::port_openmp::parallel(&|| {
                                // Original private bindings and original compound; join precedes the continuation.
                                let mut OMPID: ::core::ffi::c_int = 0;
                                let mut Nthrds: ::core::ffi::c_int = 0;
                                let mut Nprocs: ::core::ffi::c_int = 0;
                                let mut ir: ::core::ffi::c_int = 0;
                                let mut ia: ::core::ffi::c_int = 0;
                                let mut r: ::core::ffi::c_double = 0.;
                                let mut w: ::core::ffi::c_double = 0.;
                                let mut sumt: ::core::ffi::c_double = 0.;
                                let mut sumtx: ::core::ffi::c_double = 0.;
                                let mut sumty: ::core::ffi::c_double = 0.;
                                let mut sumtz: ::core::ffi::c_double = 0.;
                                let mut x: ::core::ffi::c_double = 0.;
                                let mut x0: ::core::ffi::c_double = 0.;
                                let mut y0: ::core::ffi::c_double = 0.;
                                let mut z0: ::core::ffi::c_double = 0.;
                                let mut h_AN: ::core::ffi::c_int = 0;
                                let mut Gh_AN: ::core::ffi::c_int = 0;
                                let mut Rn: ::core::ffi::c_int = 0;
                                let mut Hwan: ::core::ffi::c_int = 0;
                                let mut x1: ::core::ffi::c_double = 0.;
                                let mut y1: ::core::ffi::c_double = 0.;
                                let mut z1: ::core::ffi::c_double = 0.;
                                let mut dx: ::core::ffi::c_double = 0.;
                                let mut dy: ::core::ffi::c_double = 0.;
                                let mut dz: ::core::ffi::c_double = 0.;
                                let mut r1: ::core::ffi::c_double = 0.;
                                let mut den: ::core::ffi::c_double = 0.;
                                let mut den0: ::core::ffi::c_double = 0.;
                                let mut gden0: ::core::ffi::c_double = 0.;
                                let mut dx1: ::core::ffi::c_double = 0.;
                                let mut dy1: ::core::ffi::c_double = 0.;
                                let mut dz1: ::core::ffi::c_double = 0.;
                                let mut exc0: ::core::ffi::c_double = 0.;
                                let mut vxc0: ::core::ffi::c_double = 0.;
                                'port_c_scope_30277: {
                                    let mut gx: *mut ::core::ffi::c_double =
                                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                                    let mut gy: *mut ::core::ffi::c_double =
                                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                                    let mut gz: *mut ::core::ffi::c_double =
                                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                                    let mut dexc0: ::core::ffi::c_double = 0.;
                                    let mut sum_gx: *mut ::core::ffi::c_double =
                                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                                    let mut sum_gy: *mut ::core::ffi::c_double =
                                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                                    let mut sum_gz: *mut ::core::ffi::c_double =
                                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                                    let mut r2: ::core::ffi::c_double = 0.;
                                    let mut rcutH2: ::core::ffi::c_double = 0.;
                                    gx = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    gy = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    gz = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    sum_gx = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    sum_gy = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    sum_gz = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    OMPID = omp_get_thread_num();
                                    Nthrds = omp_get_num_threads();
                                    Nprocs = omp_get_num_procs();
                                    'port_c_scope_30650: {
                                        ir = OMPID * CoarseGL_Mesh / Nthrds;
                                        while ir
                                            < (OMPID + 1 as ::core::ffi::c_int) * CoarseGL_Mesh
                                                / Nthrds
                                        {
                                            'port_c_scope_30702: {
                                                r = 0.50f64
                                                    * (Dr
                                                        * CGlobals::CoarseGL_Abscissae
                                                            [ir as usize]
                                                        + Sr);
                                                sumt = 0.0f64;
                                                crate::port_openmp::port_critical(
                                                    || 'port_c_scope_30705: {
                                                        (*i) = 0 as ::core::ffi::c_int;
                                                        while (*i)
                                                            < *CGlobals::FNAN.offset(Gc_AN as isize)
                                                                + 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_31436: {
                                                                *sum_gx.offset((*i) as isize) =
                                                                    0.0f64;
                                                                *sum_gy.offset((*i) as isize) =
                                                                    0.0f64;
                                                                *sum_gz.offset((*i) as isize) =
                                                                    0.0f64;
                                                            }
                                                            (*i) += 1;
                                                        }
                                                    },
                                                );
                                                'port_c_scope_30706: {
                                                    ia = 0 as ::core::ffi::c_int;
                                                    while ia < CGlobals::Num_Leb_Grid {
                                                        'port_c_scope_30819: {
                                                            x0 = r * *(*Leb_Grid_XYZW
                                                                .offset(ia as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ) + *(*CGlobals::Gxyz
                                                                .offset(Gc_AN as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                            y0 = r * *(*Leb_Grid_XYZW
                                                                .offset(ia as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ) + *(*CGlobals::Gxyz
                                                                .offset(Gc_AN as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                            z0 = r * *(*Leb_Grid_XYZW
                                                                .offset(ia as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ) + *(*CGlobals::Gxyz
                                                                .offset(Gc_AN as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            );
                                                            den = 0.0f64;
                                                            'port_c_scope_30824: {
                                                                h_AN = 0 as ::core::ffi::c_int;
                                                                while h_AN
                                                                    <= *CGlobals::FNAN
                                                                        .offset(Gc_AN as isize)
                                                                {
                                                                    'port_c_scope_30960: {
                                                                        Gh_AN = *(*CGlobals::natn
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize);
                                                                        Rn = *(*CGlobals::ncn
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize);
                                                                        Hwan =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                        rcutH2 = *CGlobals::Spe_Atom_Cut1
                                                                    .offset(Hwan as isize)
                                                                    * *CGlobals::Spe_Atom_Cut1
                                                                        .offset(Hwan as isize);
                                                                        x1 = *(*CGlobals::Gxyz
                                                                            .offset(
                                                                                Gh_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + *(*CGlobals::atv
                                                                            .offset(Rn as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        y1 = *(*CGlobals::Gxyz
                                                                            .offset(
                                                                                Gh_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + *(*CGlobals::atv
                                                                            .offset(Rn as isize))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        z1 = *(*CGlobals::Gxyz
                                                                            .offset(
                                                                                Gh_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + *(*CGlobals::atv
                                                                            .offset(Rn as isize))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        dx = x1 - x0;
                                                                        dy = y1 - y0;
                                                                        dz = z1 - z0;
                                                                        r2 = dx * dx
                                                                            + dy * dy
                                                                            + dz * dz;
                                                                        *gx.offset(h_AN as isize) =
                                                                            0.0f64;
                                                                        *gy.offset(h_AN as isize) =
                                                                            0.0f64;
                                                                        *gz.offset(h_AN as isize) =
                                                                            0.0f64;
                                                                        if r2 < rcutH2 {
                                                                            'port_c_scope_30977: {
                                                                                x = 0.5f64
                                                                                    * log(r2);
                                                                                den
                                                                            += KumoF(
                                                                                *CGlobals::Spe_Num_Mesh_PAO.offset(Hwan as isize),
                                                                                x,
                                                                                *CGlobals::Spe_PAO_XV.offset(Hwan as isize),
                                                                                *CGlobals::Spe_PAO_RV.offset(Hwan as isize),
                                                                                *CGlobals::Spe_Atomic_Den2.offset(Hwan as isize),
                                                                            ) * CGlobals::F_Vxc_flag as ::core::ffi::c_double;
                                                                                if h_AN == 0
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            den0 = den;
                                                                        }
                                                                                if h_AN != 0
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_30983: {
                                                                                r1 = sqrt(
                                                                                    dx * dx
                                                                                        + dy * dy
                                                                                        + dz * dz,
                                                                                );
                                                                                gden0 = Dr_KumoF(
                                                                                    *CGlobals::Spe_Num_Mesh_PAO.offset(Hwan as isize),
                                                                                    x,
                                                                                    r1,
                                                                                    *CGlobals::Spe_PAO_XV.offset(Hwan as isize),
                                                                                    *CGlobals::Spe_PAO_RV.offset(Hwan as isize),
                                                                                    *CGlobals::Spe_Atomic_Den2.offset(Hwan as isize),
                                                                                ) * CGlobals::F_Vxc_flag as ::core::ffi::c_double;
                                                                                *gx.offset(
                                                                                    h_AN as isize,
                                                                                ) = gden0 / r1 * dx;
                                                                                *gy.offset(
                                                                                    h_AN as isize,
                                                                                ) = gden0 / r1 * dy;
                                                                                *gz.offset(
                                                                                    h_AN as isize,
                                                                                ) = gden0 / r1 * dz;
                                                                            }
                                                                        }
                                                                            }
                                                                        }
                                                                    }
                                                                    h_AN += 1;
                                                                }
                                                            }
                                                            exc0 = XC_Ceperly_Alder(
                                                                den,
                                                                0 as ::core::ffi::c_int,
                                                            );
                                                            dexc0 = XC_Ceperly_Alder(
                                                                den,
                                                                3 as ::core::ffi::c_int,
                                                            );
                                                            w = *(*Leb_Grid_XYZW
                                                                .offset(ia as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            );
                                                            sumt += w * den0 * exc0;
                                                            'port_c_scope_30829: {
                                                                h_AN = 1 as ::core::ffi::c_int;
                                                                while h_AN
                                                                    <= *CGlobals::FNAN
                                                                        .offset(Gc_AN as isize)
                                                                {
                                                                    'port_c_scope_30833: {
                                                                        *sum_gx.offset(
                                                                            h_AN as isize,
                                                                        ) += w
                                                                            * den0
                                                                            * dexc0
                                                                            * *gx.offset(
                                                                                h_AN as isize,
                                                                            );
                                                                        *sum_gy.offset(
                                                                            h_AN as isize,
                                                                        ) += w
                                                                            * den0
                                                                            * dexc0
                                                                            * *gy.offset(
                                                                                h_AN as isize,
                                                                            );
                                                                        *sum_gz.offset(
                                                                            h_AN as isize,
                                                                        ) += w
                                                                            * den0
                                                                            * dexc0
                                                                            * *gz.offset(
                                                                                h_AN as isize,
                                                                            );
                                                                    }
                                                                    h_AN += 1;
                                                                }
                                                            }
                                                        }
                                                        ia += 1;
                                                    }
                                                }
                                                w = r * r * CGlobals::CoarseGL_Weight[ir as usize];
                                                *My_sumr.offset(OMPID as isize) += w * sumt;
                                                'port_c_scope_30709: {
                                                    h_AN = 1 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_30713: {
                                                            *(*My_sumrx.offset(OMPID as isize))
                                                                .offset(h_AN as isize) +=
                                                                w * *sum_gx.offset(h_AN as isize);
                                                            *(*My_sumry.offset(OMPID as isize))
                                                                .offset(h_AN as isize) +=
                                                                w * *sum_gy.offset(h_AN as isize);
                                                            *(*My_sumrz.offset(OMPID as isize))
                                                                .offset(h_AN as isize) +=
                                                                w * *sum_gz.offset(h_AN as isize);
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                            }
                                            ir += 1;
                                        }
                                    }
                                    free(gx as *mut ::core::ffi::c_void);
                                    free(gy as *mut ::core::ffi::c_void);
                                    free(gz as *mut ::core::ffi::c_void);
                                    free(sum_gx as *mut ::core::ffi::c_void);
                                    free(sum_gy as *mut ::core::ffi::c_void);
                                    free(sum_gz as *mut ::core::ffi::c_void);
                                }
                            });
                        }
                        sumr = 0.0f64;
                        'port_c_scope_30279: {
                            Nloop = 0 as ::core::ffi::c_int;
                            while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
                                'port_c_scope_30617: {
                                    sumr += *My_sumr.offset(Nloop as isize);
                                }
                                Nloop += 1;
                            }
                        }
                        sum += 2.0f64 * PI * Dr * sumr;
                        'port_c_scope_30281: {
                            h_AN = 1 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_30390: {
                                    sumrx = 0.0f64;
                                    sumry = 0.0f64;
                                    sumrz = 0.0f64;
                                    'port_c_scope_30394: {
                                        Nloop = 0 as ::core::ffi::c_int;
                                        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
                                            'port_c_scope_30532: {
                                                sumrx += *(*My_sumrx.offset(Nloop as isize))
                                                    .offset(h_AN as isize);
                                                sumry += *(*My_sumry.offset(Nloop as isize))
                                                    .offset(h_AN as isize);
                                                sumrz += *(*My_sumrz.offset(Nloop as isize))
                                                    .offset(h_AN as isize);
                                            }
                                            Nloop += 1;
                                        }
                                    }
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                        .offset(41 as ::core::ffi::c_int as isize) +=
                                        2.0f64 * PI * Dr * sumrx;
                                    *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                        .offset(42 as ::core::ffi::c_int as isize) +=
                                        2.0f64 * PI * Dr * sumry;
                                    *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                        .offset(43 as ::core::ffi::c_int as isize) +=
                                        2.0f64 * PI * Dr * sumrz;
                                    *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(41 as ::core::ffi::c_int as isize) -=
                                        2.0f64 * PI * Dr * sumrx;
                                    *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(42 as ::core::ffi::c_int as isize) -=
                                        2.0f64 * PI * Dr * sumry;
                                    *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(43 as ::core::ffi::c_int as isize) -=
                                        2.0f64 * PI * Dr * sumrz;
                                }
                                h_AN += 1;
                            }
                        }
                        free(My_sumr as *mut ::core::ffi::c_void);
                        'port_c_scope_30283: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Nthrds0.load(Port_Ordering::Relaxed) {
                                'port_c_scope_30360: {
                                    free(*My_sumrx.offset(i as isize) as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(My_sumrx as *mut ::core::ffi::c_void);
                        'port_c_scope_30285: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Nthrds0.load(Port_Ordering::Relaxed) {
                                'port_c_scope_30330: {
                                    free(*My_sumry.offset(i as isize) as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(My_sumry as *mut ::core::ffi::c_void);
                        'port_c_scope_30287: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Nthrds0.load(Port_Ordering::Relaxed) {
                                'port_c_scope_30299: {
                                    free(*My_sumrz.offset(i as isize) as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(My_sumrz as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            My_EXC[0 as ::core::ffi::c_int as usize] += 0.5f64 * sum;
            My_EXC[1 as ::core::ffi::c_int as usize] += 0.5f64 * sum;
            'port_c_scope_30080: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Num_Leb_Grid {
                    'port_c_scope_30219: {
                        free(*Leb_Grid_XYZW.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(Leb_Grid_XYZW as *mut ::core::ffi::c_void);
            'port_c_scope_30082: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_30086: {
                        MPI_Allreduce(
                            (*CGlobals::Gxyz.offset(Gc_AN as isize))
                                .offset(41 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            (&raw mut gradxyz as *mut ::core::ffi::c_double)
                                .offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            3 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            MPI_SUM,
                            CGlobals::mpi_comm_level1,
                        );
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(17 as ::core::ffi::c_int as isize) +=
                            gradxyz[0 as ::core::ffi::c_int as usize];
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(18 as ::core::ffi::c_int as isize) +=
                            gradxyz[1 as ::core::ffi::c_int as usize];
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(19 as ::core::ffi::c_int as isize) +=
                            gradxyz[2 as ::core::ffi::c_int as usize];
                        if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                            'port_c_scope_30093: {
                                printf(
                                    b"<Total_Ene>  force(8) myid=%2d Gc_AN=%2d  %15.12f %15.12f %15.12f\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    myid,
                                    Gc_AN,
                                    gradxyz[0 as ::core::ffi::c_int as usize],
                                    gradxyz[1 as ::core::ffi::c_int as usize],
                                    gradxyz[2 as ::core::ffi::c_int as usize],
                                );
                            }
                        }
                    }
                    Gc_AN += 1;
                }
            }
        }
    }
    'port_c_scope_28163: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_29967: {
                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                MPI_Bcast(
                    (*CGlobals::Gxyz.offset(Gc_AN as isize))
                        .offset(17 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    3 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                    && CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                {
                    'port_c_scope_29972: {
                        printf(
                            b"<Total_Ene>  force(t) myid=%2d Gc_AN=%2d  %15.12f %15.12f %15.12f\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            myid,
                            Gc_AN,
                            *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                .offset(17 as ::core::ffi::c_int as isize),
                            *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                .offset(18 as ::core::ffi::c_int as isize),
                            *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                .offset(19 as ::core::ffi::c_int as isize),
                        );
                        fflush(CGlobals::stdout);
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Allreduce(
        &raw mut My_EH1 as *const ::core::ffi::c_void,
        &raw mut EH1 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    'port_c_scope_28166: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= spinmax {
            'port_c_scope_29849: {
                MPI_Allreduce(
                    (&raw mut My_EXC as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    (&raw mut EXC as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    (&raw mut My_EXC_VolumeTerm as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    (&raw mut EXC_VolumeTerm as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_29758: {
            *ECE.offset(5 as ::core::ffi::c_int as isize) = EH1;
            *ECE.offset(6 as ::core::ffi::c_int as isize) = EXC[0 as ::core::ffi::c_int as usize];
            *ECE.offset(7 as ::core::ffi::c_int as isize) = EXC[0 as ::core::ffi::c_int as usize];
            EXC_VolumeTerm[1 as ::core::ffi::c_int as usize] =
                EXC_VolumeTerm[0 as ::core::ffi::c_int as usize];
        }
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        'port_c_scope_29761: {
            *ECE.offset(5 as ::core::ffi::c_int as isize) = EH1;
            *ECE.offset(6 as ::core::ffi::c_int as isize) = EXC[0 as ::core::ffi::c_int as usize];
            *ECE.offset(7 as ::core::ffi::c_int as isize) = EXC[1 as ::core::ffi::c_int as usize];
        }
    }
    if CGlobals::F_dVHart_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_29746: {
            *ECE.offset(5 as ::core::ffi::c_int as isize) = 0.0f64;
        }
    }
    if CGlobals::F_Vxc_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_29727: {
            *ECE.offset(6 as ::core::ffi::c_int as isize) = 0.0f64;
            *ECE.offset(7 as ::core::ffi::c_int as isize) = 0.0f64;
        }
    }
    if CGlobals::F_Vxc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_29670: {
            CGlobals::Stress_Tensor[0 as ::core::ffi::c_int as usize] += EXC_VolumeTerm
                [0 as ::core::ffi::c_int as usize]
                + EXC_VolumeTerm[1 as ::core::ffi::c_int as usize];
            CGlobals::Stress_Tensor[4 as ::core::ffi::c_int as usize] += EXC_VolumeTerm
                [0 as ::core::ffi::c_int as usize]
                + EXC_VolumeTerm[1 as ::core::ffi::c_int as usize];
            CGlobals::Stress_Tensor[8 as ::core::ffi::c_int as usize] += EXC_VolumeTerm
                [0 as ::core::ffi::c_int as usize]
                + EXC_VolumeTerm[1 as ::core::ffi::c_int as usize];
        }
    }
    if CGlobals::Polarization_ABC_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_28173: {
            N2D = CGlobals::Ngrid1 * CGlobals::Ngrid2;
            GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid3;
            My_E_dpx = 0.0f64;
            My_E_dpy = 0.0f64;
            My_E_dpz = 0.0f64;
            My_E_dpx_BG = 0.0f64;
            My_E_dpy_BG = 0.0f64;
            My_E_dpz_BG = 0.0f64;
            'port_c_scope_28182: {
                BN = 0 as ::core::ffi::c_int;
                while BN < CGlobals::My_NumGridB_AB {
                    'port_c_scope_29342: {
                        GN = BN + GNs;
                        n1 = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid3);
                        n2 = (GN - n1 * CGlobals::Ngrid2 * CGlobals::Ngrid3) / CGlobals::Ngrid3;
                        n3 = GN - n1 * CGlobals::Ngrid2 * CGlobals::Ngrid3 - n2 * CGlobals::Ngrid3;
                        x = n1 as ::core::ffi::c_double
                            * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + n2 as ::core::ffi::c_double
                                * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + n3 as ::core::ffi::c_double
                                * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + CGlobals::Grid_Origin[1 as ::core::ffi::c_int as usize];
                        y = n1 as ::core::ffi::c_double
                            * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + n2 as ::core::ffi::c_double
                                * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + n3 as ::core::ffi::c_double
                                * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + CGlobals::Grid_Origin[2 as ::core::ffi::c_int as usize];
                        z = n1 as ::core::ffi::c_double
                            * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + n2 as ::core::ffi::c_double
                                * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + n3 as ::core::ffi::c_double
                                * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + CGlobals::Grid_Origin[3 as ::core::ffi::c_int as usize];
                        den = *(*CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize))
                            .offset(BN as isize)
                            + *(*CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize))
                                .offset(BN as isize);
                        My_E_dpx += den * x;
                        My_E_dpy += den * y;
                        My_E_dpz += den * z;
                        My_E_dpx_BG += x;
                        My_E_dpy_BG += y;
                        My_E_dpz_BG += z;
                    }
                    BN += 1;
                }
            }
            MPI_Allreduce(
                &raw mut My_E_dpx as *const ::core::ffi::c_void,
                &raw mut E_dpx as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut My_E_dpy as *const ::core::ffi::c_void,
                &raw mut E_dpy as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut My_E_dpz as *const ::core::ffi::c_void,
                &raw mut E_dpz as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut My_E_dpx_BG as *const ::core::ffi::c_void,
                &raw mut E_dpx_BG as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut My_E_dpy_BG as *const ::core::ffi::c_void,
                &raw mut E_dpy_BG as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut My_E_dpz_BG as *const ::core::ffi::c_void,
                &raw mut E_dpz_BG as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            E_dpx = E_dpx * CGlobals::GridVol;
            E_dpy = E_dpy * CGlobals::GridVol;
            E_dpz = E_dpz * CGlobals::GridVol;
            cden_BG = CGlobals::system_charge / CGlobals::Cell_Volume;
            E_dpx_BG = E_dpx_BG * CGlobals::GridVol * cden_BG;
            E_dpy_BG = E_dpy_BG * CGlobals::GridVol * cden_BG;
            E_dpz_BG = E_dpz_BG * CGlobals::GridVol * cden_BG;
            My_C_dpx = 0.0f64;
            My_C_dpy = 0.0f64;
            My_C_dpz = 0.0f64;
            'port_c_scope_28199: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_29006: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        x = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        y = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        z = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                        spe = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        charge = *CGlobals::Spe_Core_Charge.offset(spe as isize);
                        My_C_dpx += charge * x;
                        My_C_dpy += charge * y;
                        My_C_dpz += charge * z;
                    }
                    Mc_AN += 1;
                }
            }
            MPI_Allreduce(
                &raw mut My_C_dpx as *const ::core::ffi::c_void,
                &raw mut C_dpx as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut My_C_dpy as *const ::core::ffi::c_void,
                &raw mut C_dpy as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut My_C_dpz as *const ::core::ffi::c_void,
                &raw mut C_dpz as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = AU2Debye * (C_dpx - E_dpx - E_dpx_BG);
            CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = AU2Debye * (C_dpy - E_dpy - E_dpy_BG);
            CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = AU2Debye * (C_dpz - E_dpz - E_dpz_BG);
            CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = AU2Debye * C_dpx;
            CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = AU2Debye * C_dpy;
            CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = AU2Debye * C_dpz;
            CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = -AU2Debye * E_dpx;
            CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = -AU2Debye * E_dpy;
            CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = -AU2Debye * E_dpz;
            CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = -AU2Debye * E_dpx_BG;
            CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = -AU2Debye * E_dpy_BG;
            CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = -AU2Debye * E_dpz_BG;
            AbsD = sqrt(
                CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                        * CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                        * CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
            );
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID {
                'port_c_scope_28218: {
                    if (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                        'port_c_scope_28476: {
                            printf(
                                b"\n*******************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b"                  Dipole moment (Debye)                 \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b"*******************************************************\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b" Absolute D %17.8f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AbsD,
                            );
                            printf(
                                b"                      Dx                Dy                Dz\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b" Total       %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize],
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b" Core        %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize],
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b" Electron    %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize],
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b" Back ground %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize],
                            );
                            fflush(CGlobals::stdout);
                        }
                    }
                    fnjoint(
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file_DPM as *mut ::core::ffi::c_char,
                    );
                    fp_DPM = fopen(
                        &raw mut file_DPM as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if fp_DPM != NULL.cast() {
                        'port_c_scope_28223: {
                            fprintf(fp_DPM, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_DPM,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_DPM,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_DPM,
                                b"                    Dipole moment (Debye)                  \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_DPM,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_DPM,
                                b"***********************************************************\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_DPM,
                                b" Absolute D %17.8f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AbsD,
                            );
                            fprintf(
                                fp_DPM,
                                b"                      Dx                Dy                Dz\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_DPM,
                                b" Total       %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_DPM,
                                b" Core        %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_DPM,
                                b" Electron    %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_DPM,
                                b" Back ground %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize],
                                CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize],
                            );
                            fclose(fp_DPM);
                        }
                    } else {
                        'port_c_scope_28224: {
                            printf(
                                b"Failure of saving the DPM file.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                        }
                    }
                }
            }
        }
    }
}
pub(super) unsafe extern "C" fn EH0_TwoCenter(Gc_AN: i32, h_AN: i32, VH0ij: *mut f64) {
    let mut n1: ::core::ffi::c_int = 0;
    let mut ban: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut dv: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut r2: ::core::ffi::c_double = 0.;
    let mut xx: ::core::ffi::c_double = 0.;
    let mut va0: ::core::ffi::c_double = 0.;
    let mut rho0: ::core::ffi::c_double = 0.;
    let mut dr_va0: ::core::ffi::c_double = 0.;
    let mut z2: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumr: ::core::ffi::c_double = 0.;
    let mut sumx: ::core::ffi::c_double = 0.;
    let mut sumy: ::core::ffi::c_double = 0.;
    let mut sumz: ::core::ffi::c_double = 0.;
    let mut wt: ::core::ffi::c_double = 0.;
    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
    Rn = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
    ban = *CGlobals::Spe_Spe2Ban.offset(wan1 as isize);
    wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
    dv = *CGlobals::dv_EH0.offset(ban as isize);
    sum = 0.0f64;
    sumr = 0.0f64;
    'port_c_scope_37202: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < *CGlobals::TGN_EH0.offset(ban as isize) {
            'port_c_scope_37439: {
                x = *(*CGlobals::GridX_EH0.offset(ban as isize)).offset(n1 as isize);
                y = *(*CGlobals::GridY_EH0.offset(ban as isize)).offset(n1 as isize);
                z = *(*CGlobals::GridZ_EH0.offset(ban as isize)).offset(n1 as isize);
                rho0 = *(*CGlobals::Arho_EH0.offset(ban as isize)).offset(n1 as isize);
                wt = *(*CGlobals::Wt_EH0.offset(ban as isize)).offset(n1 as isize);
                z2 = z - *(*CGlobals::Dis.offset(Gc_AN as isize)).offset(h_AN as isize);
                r2 = x * x + y * y + z2 * z2;
                r = sqrt(r2);
                xx = 0.5f64 * log(r2);
                if r < 1.0e-10f64 {
                    r = 1.0e-10f64;
                }
                va0 = VH_AtomF(
                    wan2,
                    *CGlobals::Spe_Num_Mesh_VPS.offset(wan2 as isize),
                    xx,
                    r,
                    *CGlobals::Spe_VPS_XV.offset(wan2 as isize),
                    *CGlobals::Spe_VPS_RV.offset(wan2 as isize),
                    *CGlobals::Spe_VH_Atom.offset(wan2 as isize),
                );
                sum += wt * va0 * rho0;
                if h_AN != 0 as ::core::ffi::c_int && 1.0e-14f64 < r {
                    'port_c_scope_37454: {
                        dr_va0 = Dr_VH_AtomF(
                            wan2,
                            *CGlobals::Spe_Num_Mesh_VPS.offset(wan2 as isize),
                            xx,
                            r,
                            *CGlobals::Spe_VPS_XV.offset(wan2 as isize),
                            *CGlobals::Spe_VPS_RV.offset(wan2 as isize),
                            *CGlobals::Spe_VH_Atom.offset(wan2 as isize),
                        );
                        sumr -= wt * rho0 * dr_va0 * z2 / r;
                    }
                }
            }
            n1 += 1;
        }
    }
    sum = sum * dv;
    if h_AN != 0 as ::core::ffi::c_int {
        'port_c_scope_37242: {
            r = *(*CGlobals::Dis.offset(Gc_AN as isize)).offset(h_AN as isize);
            if r < 1.0e-10f64 {
                r = 1.0e-10f64;
            }
            x = *(*CGlobals::Gxyz.offset(Gc_AN as isize)).offset(1 as ::core::ffi::c_int as isize)
                - (*(*CGlobals::Gxyz.offset(Gh_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    + *(*CGlobals::atv.offset(Rn as isize))
                        .offset(1 as ::core::ffi::c_int as isize));
            y = *(*CGlobals::Gxyz.offset(Gc_AN as isize)).offset(2 as ::core::ffi::c_int as isize)
                - (*(*CGlobals::Gxyz.offset(Gh_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                    + *(*CGlobals::atv.offset(Rn as isize))
                        .offset(2 as ::core::ffi::c_int as isize));
            z = *(*CGlobals::Gxyz.offset(Gc_AN as isize)).offset(3 as ::core::ffi::c_int as isize)
                - (*(*CGlobals::Gxyz.offset(Gh_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize)
                    + *(*CGlobals::atv.offset(Rn as isize))
                        .offset(3 as ::core::ffi::c_int as isize));
            sumr = sumr * dv;
            sumx = sumr * x / r;
            sumy = sumr * y / r;
            sumz = sumr * z / r;
        }
    } else {
        'port_c_scope_37243: {
            sumx = 0.0f64;
            sumy = 0.0f64;
            sumz = 0.0f64;
        }
    }
    *VH0ij.offset(0 as ::core::ffi::c_int as isize) = sum;
    *VH0ij.offset(1 as ::core::ffi::c_int as isize) = sumx;
    *VH0ij.offset(2 as ::core::ffi::c_int as isize) = sumy;
    *VH0ij.offset(3 as ::core::ffi::c_int as isize) = sumz;
}
pub(super) unsafe extern "C" fn EH0_TwoCenter_at_Cutoff(wan1: i32, wan2: i32, VH0ij: *mut f64) {
    let ban = *CGlobals::Spe_Spe2Ban.offset(wan1 as isize);
    let mut dv: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut r1: ::core::ffi::c_double = 0.;
    let mut r2: ::core::ffi::c_double = 0.;
    let mut va0: ::core::ffi::c_double = 0.;
    let mut rho0: ::core::ffi::c_double = 0.;
    let mut dr_va0: ::core::ffi::c_double = 0.;
    let mut rcut: ::core::ffi::c_double = 0.;
    let mut z2: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumr: ::core::ffi::c_double = 0.;
    let mut sumx: ::core::ffi::c_double = 0.;
    let mut sumy: ::core::ffi::c_double = 0.;
    let mut sumz: ::core::ffi::c_double = 0.;
    let mut wt: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut xx: ::core::ffi::c_double = 0.;

    let Nthrds0 = Port_AtomicI32::new(0);

    let mut Nloop: ::core::ffi::c_int = 0;
    let mut my_sum_threads: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();

    dv = *CGlobals::dv_EH0.offset(ban as isize);
    rcut = *CGlobals::Spe_Atom_Cut1.offset(wan1 as isize)
        + *CGlobals::Spe_Atom_Cut1.offset(wan2 as isize);
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.

        'port_c_scope_38201: {
            Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);
        }
    });
    my_sum_threads = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nthrds0.load(Port_Ordering::Relaxed) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_38203: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            'port_c_scope_38534: {
                *my_sum_threads.offset(Nloop as isize) = 0.0f64;
            }
            Nloop += 1;
        }
    }
    crate::port_openmp::parallel(&|| {
        // Original private bindings and original compound; join precedes the continuation.
        let mut n1: ::core::ffi::c_int = 0;
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut x: ::core::ffi::c_double = 0.;
        let mut y: ::core::ffi::c_double = 0.;
        let mut z: ::core::ffi::c_double = 0.;
        let mut rho0: ::core::ffi::c_double = 0.;
        let mut wt: ::core::ffi::c_double = 0.;
        let mut z2: ::core::ffi::c_double = 0.;
        let mut r2: ::core::ffi::c_double = 0.;
        let mut va0: ::core::ffi::c_double = 0.;
        let mut r: ::core::ffi::c_double = 0.;
        let mut xx: ::core::ffi::c_double = 0.;
        'port_c_scope_38204: {
            OMPID = omp_get_thread_num();
            Nthrds = omp_get_num_threads();
            Nprocs = omp_get_num_procs();
            'port_c_scope_38301: {
                n1 = OMPID * *CGlobals::TGN_EH0.offset(ban as isize) / Nthrds;
                while n1
                    < (OMPID + 1 as ::core::ffi::c_int) * *CGlobals::TGN_EH0.offset(ban as isize)
                        / Nthrds
                {
                    'port_c_scope_38305: {
                        x = *(*CGlobals::GridX_EH0.offset(ban as isize)).offset(n1 as isize);
                        y = *(*CGlobals::GridY_EH0.offset(ban as isize)).offset(n1 as isize);
                        z = *(*CGlobals::GridZ_EH0.offset(ban as isize)).offset(n1 as isize);
                        rho0 = *(*CGlobals::Arho_EH0.offset(ban as isize)).offset(n1 as isize);
                        wt = *(*CGlobals::Wt_EH0.offset(ban as isize)).offset(n1 as isize);
                        z2 = z - rcut;
                        r2 = x * x + y * y + z2 * z2;
                        r = sqrt(r2);
                        xx = 0.5f64 * log(r2);
                        va0 = VH_AtomF(
                            wan2,
                            *CGlobals::Spe_Num_Mesh_VPS.offset(wan2 as isize),
                            xx,
                            r,
                            *CGlobals::Spe_VPS_XV.offset(wan2 as isize),
                            *CGlobals::Spe_VPS_RV.offset(wan2 as isize),
                            *CGlobals::Spe_VH_Atom.offset(wan2 as isize),
                        );
                        *my_sum_threads.offset(OMPID as isize) += wt * va0 * rho0;
                    }
                    n1 += 1;
                }
            }
        }
    });
    sum = 0.0f64;
    'port_c_scope_38206: {
        Nloop = 0 as ::core::ffi::c_int;
        while Nloop < Nthrds0.load(Port_Ordering::Relaxed) {
            'port_c_scope_38275: {
                sum += *my_sum_threads.offset(Nloop as isize);
            }
            Nloop += 1;
        }
    }
    sum = sum * dv;
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    *VH0ij.offset(0 as ::core::ffi::c_int as isize) = sum;
    *VH0ij.offset(1 as ::core::ffi::c_int as isize) = sumx;
    *VH0ij.offset(2 as ::core::ffi::c_int as isize) = sumy;
    *VH0ij.offset(3 as ::core::ffi::c_int as isize) = sumz;
    free(my_sum_threads as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Calc_Ehub() -> ::core::ffi::c_double {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut cnt1: ::core::ffi::c_int = 0;
    let mut cnt2: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut mul2: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut max_spin: ::core::ffi::c_int = 0;
    let mut My_Ehub: ::core::ffi::c_double = 0.;
    let mut Ehub: ::core::ffi::c_double = 0.;
    let mut Uvalue: ::core::ffi::c_double = 0.;
    let mut tmpv: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut on_off: ::core::ffi::c_int = 0;
    let mut cnt_start: ::core::ffi::c_int = 0;
    let mut tmp_l1: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut ll: ::core::ffi::c_int = 0;
    let mut Jvalue: ::core::ffi::c_double = 0.;
    let mut tmpEhub1: ::core::ffi::c_double = 0.;
    let mut tmpEhub2: ::core::ffi::c_double = 0.;
    let mut tmpEhub3: ::core::ffi::c_double = 0.;
    let mut tmpEhub4: ::core::ffi::c_double = 0.;
    let mut trace_spin: ::core::ffi::c_double = 0.;
    let mut trace_opp_spin: ::core::ffi::c_double = 0.;
    let mut dd: ::core::ffi::c_int = 0;
    let mut NZUJ: ::core::ffi::c_int = 0;
    let mut N_00_ac: dcomplex = dcomplex { r: 0., i: 0. };
    let mut N_11_ac: dcomplex = dcomplex { r: 0., i: 0. };
    let mut N_00_bd: dcomplex = dcomplex { r: 0., i: 0. };
    let mut N_11_bd: dcomplex = dcomplex { r: 0., i: 0. };
    let mut N_01_ac: dcomplex = dcomplex { r: 0., i: 0. };
    let mut N_10_ac: dcomplex = dcomplex { r: 0., i: 0. };
    let mut N_01_bd: dcomplex = dcomplex { r: 0., i: 0. };
    let mut N_10_bd: dcomplex = dcomplex { r: 0., i: 0. };
    let mut AMF_00_ac: dcomplex = dcomplex { r: 0., i: 0. };
    let mut AMF_11_ac: dcomplex = dcomplex { r: 0., i: 0. };
    let mut AMF_00_bd: dcomplex = dcomplex { r: 0., i: 0. };
    let mut AMF_11_bd: dcomplex = dcomplex { r: 0., i: 0. };
    let mut AMF_01_ac: dcomplex = dcomplex { r: 0., i: 0. };
    let mut AMF_10_ac: dcomplex = dcomplex { r: 0., i: 0. };
    let mut AMF_01_bd: dcomplex = dcomplex { r: 0., i: 0. };
    let mut AMF_10_bd: dcomplex = dcomplex { r: 0., i: 0. };
    let mut trace_N00: dcomplex = dcomplex { r: 0., i: 0. };
    let mut trace_N11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut trace_N01: dcomplex = dcomplex { r: 0., i: 0. };
    let mut trace_N10: dcomplex = dcomplex { r: 0., i: 0. };
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        max_spin = 0 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        max_spin = 1 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        max_spin = 1 as ::core::ffi::c_int;
    }
    My_Ehub = 0.0f64;
    'port_c_scope_21120: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_21177: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
                    'port_c_scope_21182: {
                        match CGlobals::Hub_Type {
                            1 => 'port_c_scope_26917: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= max_spin {
                                    'port_c_scope_26921: {
                                        cnt1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_26923: {
                                            l1 = 0 as ::core::ffi::c_int;
                                            while l1
                                                <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize)
                                            {
                                                'port_c_scope_27144: {
                                                    'port_c_scope_27145: {
                                                        mul1 = 0 as ::core::ffi::c_int;
                                                        while mul1
                                                            < *(*CGlobals::Spe_Num_Basis
                                                                .offset(wan1 as isize))
                                                            .offset(l1 as isize)
                                                        {
                                                            'port_c_scope_27149: {
                                                                Uvalue =
                                                                    *(*(*CGlobals::Hub_U_Basis
                                                                        .offset(wan1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .offset(mul1 as isize);
                                                                'port_c_scope_27151: {
                                                                    m1 = 0 as ::core::ffi::c_int;
                                                                    while m1 < 2
                                                                        as ::core::ffi::c_int
                                                                        * l1
                                                                        + 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_27155: {
                                                                            tmpv = 0.5f64 * Uvalue
                                                                                * *(*(*(*(*CGlobals::DM_onsite
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(cnt1 as isize))
                                                                                    .offset(cnt1 as isize);
                                                                            My_Ehub += tmpv;
                                                                            cnt1 += 1;
                                                                        }
                                                                        m1 += 1;
                                                                    }
                                                                }
                                                            }
                                                            mul1 += 1;
                                                        }
                                                    }
                                                }
                                                l1 += 1;
                                            }
                                        }
                                        cnt1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_26925: {
                                            l1 = 0 as ::core::ffi::c_int;
                                            while l1
                                                <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize)
                                            {
                                                'port_c_scope_26929: {
                                                    'port_c_scope_26930: {
                                                        mul1 = 0 as ::core::ffi::c_int;
                                                        while mul1
                                                            < *(*CGlobals::Spe_Num_Basis
                                                                .offset(wan1 as isize))
                                                            .offset(l1 as isize)
                                                        {
                                                            'port_c_scope_26934: {
                                                                'port_c_scope_26935: {
                                                                    m1 = 0 as ::core::ffi::c_int;
                                                                    while m1 < 2
                                                                        as ::core::ffi::c_int
                                                                        * l1
                                                                        + 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_26939: {
                                                                            sum = 0.0f64;
                                                                            cnt2 = 0 as ::core::ffi::c_int;
                                                                            'port_c_scope_26942: {
                                                                                l2 = 0 as ::core::ffi::c_int;
                                                                                while l2 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                                                                    'port_c_scope_26954: {
                                                                                        'port_c_scope_26955: {
                                                                                            mul2 = 0 as ::core::ffi::c_int;
                                                                                            while mul2
                                                                                                < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                                    .offset(l2 as isize)
                                                                                            {
                                                                                                'port_c_scope_26959: {
                                                                                                    'port_c_scope_26960: {
                                                                                                        m2 = 0 as ::core::ffi::c_int;
                                                                                                        while m2
                                                                                                            < 2 as ::core::ffi::c_int * l2 + 1 as ::core::ffi::c_int
                                                                                                        {
                                                                                                            'port_c_scope_26964: {
                                                                                                                if l1 == l2 && mul1 == mul2 {
                                                                                                                    'port_c_scope_26970: {
                                                                                                                        Uvalue = *(*(*CGlobals::Hub_U_Basis.offset(wan1 as isize))
                                                                                                                            .offset(l1 as isize))
                                                                                                                            .offset(mul1 as isize);
                                                                                                                        sum
                                                                                                                            -= 0.5f64 * Uvalue
                                                                                                                                * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(spin as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt1 as isize))
                                                                                                                                    .offset(cnt2 as isize)
                                                                                                                                * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(spin as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt2 as isize))
                                                                                                                                    .offset(cnt1 as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                                cnt2 += 1;
                                                                                                            }
                                                                                                            m2 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                mul2 += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    l2 += 1;
                                                                                }
                                                                            }
                                                                            My_Ehub += sum;
                                                                            cnt1 += 1;
                                                                        }
                                                                        m1 += 1;
                                                                    }
                                                                }
                                                            }
                                                            mul1 += 1;
                                                        }
                                                    }
                                                }
                                                l1 += 1;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                            2 => 'port_c_scope_25287: {
                                l1 = 0 as ::core::ffi::c_int;
                                while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                    'port_c_scope_25291: {
                                        'port_c_scope_25292: {
                                            mul1 = 0 as ::core::ffi::c_int;
                                            while mul1
                                                < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                    .offset(l1 as isize)
                                            {
                                                'port_c_scope_25296: {
                                                    Uvalue = *(*(*CGlobals::Hub_U_Basis
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize))
                                                    .offset(mul1 as isize);
                                                    Jvalue = *(*(*CGlobals::Hund_J_Basis
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize))
                                                    .offset(mul1 as isize);
                                                    NZUJ = *(*(*CGlobals::Nonzero_UJ
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize))
                                                    .offset(mul1 as isize);
                                                    if NZUJ > 0 as ::core::ffi::c_int {
                                                        'port_c_scope_25302: {
                                                            cnt_start = 0 as ::core::ffi::c_int;
                                                            match mul1 {
                                                                0 => {
                                                                    if l1 > 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_26788: {
                                                                            'port_c_scope_26794: {
                                                                                tmp_l1 = 0 as ::core::ffi::c_int;
                                                                                while tmp_l1 < l1 {
                                                                                    'port_c_scope_26798: {
                                                                                        cnt_start
                                                                                            += (2 as ::core::ffi::c_int * tmp_l1
                                                                                                + 1 as ::core::ffi::c_int)
                                                                                                * *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                                    .offset(tmp_l1 as isize);
                                                                                    }
                                                                                    tmp_l1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_26789: {
                                                                            cnt_start = 0 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                }
                                                                1 => {
                                                                    if l1 > 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_26719: {
                                                                            'port_c_scope_26734: {
                                                                                tmp_l1 = 0 as ::core::ffi::c_int;
                                                                                while tmp_l1 < l1 {
                                                                                    'port_c_scope_26751: {
                                                                                        cnt_start
                                                                                            += (2 as ::core::ffi::c_int * tmp_l1
                                                                                                + 1 as ::core::ffi::c_int)
                                                                                                * *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                                    .offset(tmp_l1 as isize);
                                                                                    }
                                                                                    tmp_l1 += 1;
                                                                                }
                                                                            }
                                                                            cnt_start
                                                                                += (2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int)
                                                                                    * mul1;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_26720: {
                                                                            cnt_start = (2 as ::core::ffi::c_int * l1
                                                                                + 1 as ::core::ffi::c_int) * mul1;
                                                                        }
                                                                    }
                                                                }
                                                                _ => {}
                                                            }
                                                            trace_spin = 0.0f64;
                                                            trace_opp_spin = 0.0f64;
                                                            'port_c_scope_25307: {
                                                                ii = 0 as ::core::ffi::c_int;
                                                                while ii
                                                                    < 2 as ::core::ffi::c_int * l1
                                                                        + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_26632: {
                                                                        trace_spin
                                                                            += *(*(*(*(*CGlobals::DM_onsite
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + ii) as isize))
                                                                                .offset((cnt_start + ii) as isize);
                                                                        trace_opp_spin
                                                                            += *(*(*(*(*CGlobals::DM_onsite
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + ii) as isize))
                                                                                .offset((cnt_start + ii) as isize);
                                                                    }
                                                                    ii += 1;
                                                                }
                                                            }
                                                            if CGlobals::dc_Type
                                                                == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_26576: {
                                                                    My_Ehub
                                                                        -= 0.5f64 * Uvalue * (trace_spin + trace_opp_spin)
                                                                            * (trace_spin + trace_opp_spin - 1.0f64)
                                                                            - 0.5f64 * Jvalue
                                                                                * (trace_spin * (trace_spin - 1.0f64)
                                                                                    + trace_opp_spin * (trace_opp_spin - 1.0f64));
                                                                }
                                                            }
                                                            if CGlobals::dc_Type
                                                                == 3 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_26523: {
                                                                    My_Ehub -= 0.5f64
                                                                        * Uvalue
                                                                        * (trace_spin
                                                                            + trace_opp_spin)
                                                                        * (trace_spin
                                                                            + trace_opp_spin
                                                                            - 1.0f64)
                                                                        - 0.25f64
                                                                            * Jvalue
                                                                            * (trace_spin
                                                                                + trace_opp_spin)
                                                                            * (trace_spin
                                                                                + trace_opp_spin
                                                                                - 2.0f64);
                                                                }
                                                            }
                                                            'port_c_scope_25310: {
                                                                ii = 0 as ::core::ffi::c_int;
                                                                while ii
                                                                    < 2 as ::core::ffi::c_int * l1
                                                                        + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_25314: {
                                                                        'port_c_scope_25315: {
                                                                            jj = 0 as ::core::ffi::c_int;
                                                                            while jj
                                                                                < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                            {
                                                                                'port_c_scope_25319: {
                                                                                    'port_c_scope_25320: {
                                                                                        kk = 0 as ::core::ffi::c_int;
                                                                                        while kk
                                                                                            < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                                        {
                                                                                            'port_c_scope_25324: {
                                                                                                'port_c_scope_25325: {
                                                                                                    ll = 0 as ::core::ffi::c_int;
                                                                                                    while ll
                                                                                                        < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                                                    {
                                                                                                        'port_c_scope_25329: {
                                                                                                            match CGlobals::dc_Type {
                                                                                                                1 => {
                                                                                                                    tmpEhub1 = 0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                        * (*(*(*(*(*CGlobals::DM_onsite
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(Mc_AN as isize))
                                                                                                                            .offset((cnt_start + ii) as isize))
                                                                                                                            .offset((cnt_start + kk) as isize)
                                                                                                                            * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset((cnt_start + jj) as isize))
                                                                                                                                .offset((cnt_start + ll) as isize)
                                                                                                                            + *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset((cnt_start + ii) as isize))
                                                                                                                                .offset((cnt_start + kk) as isize)
                                                                                                                                * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset((cnt_start + jj) as isize))
                                                                                                                                    .offset((cnt_start + ll) as isize));
                                                                                                                    tmpEhub2 = 0.5f64
                                                                                                                        * (*(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                            - *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize))
                                                                                                                                .offset(kk as isize))
                                                                                                                        * (*(*(*(*(*CGlobals::DM_onsite
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(Mc_AN as isize))
                                                                                                                            .offset((cnt_start + ii) as isize))
                                                                                                                            .offset((cnt_start + kk) as isize)
                                                                                                                            * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset((cnt_start + jj) as isize))
                                                                                                                                .offset((cnt_start + ll) as isize)
                                                                                                                            + *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset((cnt_start + ii) as isize))
                                                                                                                                .offset((cnt_start + kk) as isize)
                                                                                                                                * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset((cnt_start + jj) as isize))
                                                                                                                                    .offset((cnt_start + ll) as isize));
                                                                                                                    My_Ehub += tmpEhub1 + tmpEhub2;
                                                                                                                }
                                                                                                                2 => {
                                                                                                                    tmpEhub1 = 0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                        * (*(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(kk as isize)
                                                                                                                            * *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize)
                                                                                                                            + *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(kk as isize)
                                                                                                                                * *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(jj as isize))
                                                                                                                                    .offset(ll as isize));
                                                                                                                    tmpEhub2 = 0.5f64
                                                                                                                        * (*(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                            - *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize))
                                                                                                                                .offset(kk as isize))
                                                                                                                        * (*(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(kk as isize)
                                                                                                                            * *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize)
                                                                                                                            + *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(kk as isize)
                                                                                                                                * *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(jj as isize))
                                                                                                                                    .offset(ll as isize));
                                                                                                                    My_Ehub += tmpEhub1 + tmpEhub2;
                                                                                                                }
                                                                                                                3 => {
                                                                                                                    tmpEhub1 = 0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                        * (*(*(*(*(*CGlobals::DM_onsite
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(Mc_AN as isize))
                                                                                                                            .offset((cnt_start + ii) as isize))
                                                                                                                            .offset((cnt_start + kk) as isize)
                                                                                                                            * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset((cnt_start + jj) as isize))
                                                                                                                                .offset((cnt_start + ll) as isize)
                                                                                                                            + *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset((cnt_start + ii) as isize))
                                                                                                                                .offset((cnt_start + kk) as isize)
                                                                                                                                * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset((cnt_start + jj) as isize))
                                                                                                                                    .offset((cnt_start + ll) as isize));
                                                                                                                    tmpEhub2 = 0.5f64
                                                                                                                        * (*(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                            - *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize))
                                                                                                                                .offset(kk as isize))
                                                                                                                        * (*(*(*(*(*CGlobals::DM_onsite
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(Mc_AN as isize))
                                                                                                                            .offset((cnt_start + ii) as isize))
                                                                                                                            .offset((cnt_start + kk) as isize)
                                                                                                                            * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset((cnt_start + jj) as isize))
                                                                                                                                .offset((cnt_start + ll) as isize)
                                                                                                                            + *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset((cnt_start + ii) as isize))
                                                                                                                                .offset((cnt_start + kk) as isize)
                                                                                                                                * *(*(*(*(*CGlobals::DM_onsite
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset((cnt_start + jj) as isize))
                                                                                                                                    .offset((cnt_start + ll) as isize));
                                                                                                                    My_Ehub += tmpEhub1 + tmpEhub2;
                                                                                                                }
                                                                                                                4 => {
                                                                                                                    tmpEhub1 = 0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                        * (*(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(kk as isize)
                                                                                                                            * *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize)
                                                                                                                            + *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(kk as isize)
                                                                                                                                * *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(jj as isize))
                                                                                                                                    .offset(ll as isize));
                                                                                                                    tmpEhub2 = 0.5f64
                                                                                                                        * (*(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                            - *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize))
                                                                                                                                .offset(kk as isize))
                                                                                                                        * (*(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(kk as isize)
                                                                                                                            * *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize)
                                                                                                                            + *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(kk as isize)
                                                                                                                                * *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(jj as isize))
                                                                                                                                    .offset(ll as isize));
                                                                                                                    My_Ehub += tmpEhub1 + tmpEhub2;
                                                                                                                }
                                                                                                                _ => {}
                                                                                                            }
                                                                                                        }
                                                                                                        ll += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            kk += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                jj += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    ii += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                mul1 += 1;
                                            }
                                        }
                                    }
                                    l1 += 1;
                                }
                            }
                            _ => {}
                        }
                    }
                } else {
                    'port_c_scope_21183: {
                        match CGlobals::Hub_Type {
                            1 => {
                                cnt1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_21188: {
                                    l1 = 0 as ::core::ffi::c_int;
                                    while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                        'port_c_scope_25136: {
                                            'port_c_scope_25137: {
                                                mul1 = 0 as ::core::ffi::c_int;
                                                while mul1
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize)
                                                {
                                                    'port_c_scope_25141: {
                                                        Uvalue = *(*(*CGlobals::Hub_U_Basis
                                                            .offset(wan1 as isize))
                                                        .offset(l1 as isize))
                                                        .offset(mul1 as isize);
                                                        'port_c_scope_25143: {
                                                            m1 = 0 as ::core::ffi::c_int;
                                                            while m1
                                                                < 2 as ::core::ffi::c_int * l1
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_25147: {
                                                                    tmpv = 0.5f64 * Uvalue
                                                                        * ((*(*(*(*(*(*CGlobals::NC_OcpN
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(cnt1 as isize))
                                                                            .offset(cnt1 as isize))
                                                                            .r
                                                                            + (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(cnt1 as isize))
                                                                                .offset(cnt1 as isize))
                                                                                .r);
                                                                    My_Ehub += tmpv;
                                                                    cnt1 += 1;
                                                                }
                                                                m1 += 1;
                                                            }
                                                        }
                                                    }
                                                    mul1 += 1;
                                                }
                                            }
                                        }
                                        l1 += 1;
                                    }
                                }
                                cnt1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_21190: {
                                    l1 = 0 as ::core::ffi::c_int;
                                    while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                        'port_c_scope_24558: {
                                            'port_c_scope_24559: {
                                                mul1 = 0 as ::core::ffi::c_int;
                                                while mul1
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize)
                                                {
                                                    'port_c_scope_24563: {
                                                        'port_c_scope_24564: {
                                                            m1 = 0 as ::core::ffi::c_int;
                                                            while m1
                                                                < 2 as ::core::ffi::c_int * l1
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_24568: {
                                                                    sum = 0.0f64;
                                                                    cnt2 = 0 as ::core::ffi::c_int;
                                                                    'port_c_scope_24571: {
                                                                        l2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while l2
                                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                                .offset(
                                                                                    wan1 as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_24585: {
                                                                                'port_c_scope_24586: {
                                                                                    mul2 = 0 as ::core::ffi::c_int;
                                                                                    while mul2
                                                                                        < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                            .offset(l2 as isize)
                                                                                    {
                                                                                        'port_c_scope_24590: {
                                                                                            'port_c_scope_24591: {
                                                                                                m2 = 0 as ::core::ffi::c_int;
                                                                                                while m2
                                                                                                    < 2 as ::core::ffi::c_int * l2 + 1 as ::core::ffi::c_int
                                                                                                {
                                                                                                    'port_c_scope_24595: {
                                                                                                        if l1 == l2 && mul1 == mul2 {
                                                                                                            'port_c_scope_24602: {
                                                                                                                Uvalue = *(*(*CGlobals::Hub_U_Basis.offset(wan1 as isize))
                                                                                                                    .offset(l1 as isize))
                                                                                                                    .offset(mul1 as isize);
                                                                                                                sum
                                                                                                                    -= 0.5f64 * Uvalue
                                                                                                                        * ((*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(Mc_AN as isize))
                                                                                                                            .offset(cnt1 as isize))
                                                                                                                            .offset(cnt2 as isize))
                                                                                                                            .r
                                                                                                                            * (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(cnt1 as isize))
                                                                                                                                .offset(cnt2 as isize))
                                                                                                                                .r
                                                                                                                            + (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(cnt1 as isize))
                                                                                                                                .offset(cnt2 as isize))
                                                                                                                                .i
                                                                                                                                * (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt1 as isize))
                                                                                                                                    .offset(cnt2 as isize))
                                                                                                                                    .i
                                                                                                                            + (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(cnt1 as isize))
                                                                                                                                .offset(cnt2 as isize))
                                                                                                                                .r
                                                                                                                                * (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt1 as isize))
                                                                                                                                    .offset(cnt2 as isize))
                                                                                                                                    .r
                                                                                                                            + (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(cnt1 as isize))
                                                                                                                                .offset(cnt2 as isize))
                                                                                                                                .i
                                                                                                                                * (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt1 as isize))
                                                                                                                                    .offset(cnt2 as isize))
                                                                                                                                    .i
                                                                                                                            + (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(cnt1 as isize))
                                                                                                                                .offset(cnt2 as isize))
                                                                                                                                .r
                                                                                                                                * (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt1 as isize))
                                                                                                                                    .offset(cnt2 as isize))
                                                                                                                                    .r
                                                                                                                            + (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(cnt1 as isize))
                                                                                                                                .offset(cnt2 as isize))
                                                                                                                                .i
                                                                                                                                * (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt1 as isize))
                                                                                                                                    .offset(cnt2 as isize))
                                                                                                                                    .i
                                                                                                                            + (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(cnt1 as isize))
                                                                                                                                .offset(cnt2 as isize))
                                                                                                                                .r
                                                                                                                                * (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt1 as isize))
                                                                                                                                    .offset(cnt2 as isize))
                                                                                                                                    .r
                                                                                                                            + (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(cnt1 as isize))
                                                                                                                                .offset(cnt2 as isize))
                                                                                                                                .i
                                                                                                                                * (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                    .offset(cnt1 as isize))
                                                                                                                                    .offset(cnt2 as isize))
                                                                                                                                    .i);
                                                                                                            }
                                                                                                        }
                                                                                                        cnt2 += 1;
                                                                                                    }
                                                                                                    m2 += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        mul2 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            l2 += 1;
                                                                        }
                                                                    }
                                                                    My_Ehub += sum;
                                                                    cnt1 += 1;
                                                                }
                                                                m1 += 1;
                                                            }
                                                        }
                                                    }
                                                    mul1 += 1;
                                                }
                                            }
                                        }
                                        l1 += 1;
                                    }
                                }
                            }
                            2 => 'port_c_scope_21195: {
                                l1 = 0 as ::core::ffi::c_int;
                                while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                    'port_c_scope_21199: {
                                        'port_c_scope_21200: {
                                            mul1 = 0 as ::core::ffi::c_int;
                                            while mul1
                                                < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                    .offset(l1 as isize)
                                            {
                                                'port_c_scope_21204: {
                                                    Uvalue = *(*(*CGlobals::Hub_U_Basis
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize))
                                                    .offset(mul1 as isize);
                                                    Jvalue = *(*(*CGlobals::Hund_J_Basis
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize))
                                                    .offset(mul1 as isize);
                                                    NZUJ = *(*(*CGlobals::Nonzero_UJ
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize))
                                                    .offset(mul1 as isize);
                                                    if NZUJ > 0 as ::core::ffi::c_int {
                                                        'port_c_scope_21210: {
                                                            cnt_start = 0 as ::core::ffi::c_int;
                                                            match mul1 {
                                                                0 => {
                                                                    if l1 > 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_24427: {
                                                                            'port_c_scope_24433: {
                                                                                tmp_l1 = 0 as ::core::ffi::c_int;
                                                                                while tmp_l1 < l1 {
                                                                                    'port_c_scope_24437: {
                                                                                        cnt_start
                                                                                            += (2 as ::core::ffi::c_int * tmp_l1
                                                                                                + 1 as ::core::ffi::c_int)
                                                                                                * *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                                    .offset(tmp_l1 as isize);
                                                                                    }
                                                                                    tmp_l1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_24428: {
                                                                            cnt_start = 0 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                }
                                                                1 => {
                                                                    if l1 > 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_24355: {
                                                                            'port_c_scope_24371: {
                                                                                tmp_l1 = 0 as ::core::ffi::c_int;
                                                                                while tmp_l1 < l1 {
                                                                                    'port_c_scope_24388: {
                                                                                        cnt_start
                                                                                            += (2 as ::core::ffi::c_int * tmp_l1
                                                                                                + 1 as ::core::ffi::c_int)
                                                                                                * *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                                    .offset(tmp_l1 as isize);
                                                                                    }
                                                                                    tmp_l1 += 1;
                                                                                }
                                                                            }
                                                                            cnt_start
                                                                                += (2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int)
                                                                                    * mul1;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_24356: {
                                                                            cnt_start = (2 as ::core::ffi::c_int * l1
                                                                                + 1 as ::core::ffi::c_int) * mul1;
                                                                        }
                                                                    }
                                                                }
                                                                _ => {}
                                                            }
                                                            trace_N00.r = 0.0f64;
                                                            trace_N00.i = 0.0f64;
                                                            trace_N11.r = 0.0f64;
                                                            trace_N11.i = 0.0f64;
                                                            trace_N01.r = 0.0f64;
                                                            trace_N01.i = 0.0f64;
                                                            trace_N10.r = 0.0f64;
                                                            trace_N10.i = 0.0f64;
                                                            'port_c_scope_21221: {
                                                                dd = 0 as ::core::ffi::c_int;
                                                                while dd
                                                                    < 2 as ::core::ffi::c_int * l1
                                                                        + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_24027: {
                                                                        trace_N00.r
                                                                            += (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .r;
                                                                        trace_N00.i
                                                                            += (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .i;
                                                                        trace_N11.r
                                                                            += (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .r;
                                                                        trace_N11.i
                                                                            += (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .i;
                                                                        trace_N01.r
                                                                            += (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .r;
                                                                        trace_N01.i
                                                                            += (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .i;
                                                                        trace_N10.r
                                                                            += (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .r;
                                                                        trace_N10.i
                                                                            += (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .offset((cnt_start + dd) as isize))
                                                                                .i;
                                                                    }
                                                                    dd += 1;
                                                                }
                                                            }
                                                            if CGlobals::dc_Type
                                                                == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_23912: {
                                                                    My_Ehub -= 0.5f64
                                                                        * Uvalue
                                                                        * (trace_N00.r
                                                                            + trace_N11.r)
                                                                        * (trace_N00.r
                                                                            + trace_N11.r
                                                                            - 1.0f64)
                                                                        - 0.5f64
                                                                            * Jvalue
                                                                            * (Cmul(
                                                                                trace_N00,
                                                                                Csub(
                                                                                    trace_N00,
                                                                                    Complex(
                                                                                        1.0f64,
                                                                                        0.0f64,
                                                                                    ),
                                                                                ),
                                                                            )
                                                                            .r + Cmul(
                                                                                trace_N11,
                                                                                Csub(
                                                                                    trace_N11,
                                                                                    Complex(
                                                                                        1.0f64,
                                                                                        0.0f64,
                                                                                    ),
                                                                                ),
                                                                            )
                                                                            .r);
                                                                    My_Ehub -= -0.5f64
                                                                        * Jvalue
                                                                        * (Cmul(
                                                                            trace_N01, trace_N10,
                                                                        )
                                                                        .r + Cmul(
                                                                            trace_N10, trace_N01,
                                                                        )
                                                                        .r);
                                                                }
                                                            }
                                                            if CGlobals::dc_Type
                                                                == 3 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_23849: {
                                                                    My_Ehub -= 0.5f64
                                                                        * Uvalue
                                                                        * (trace_N00.r
                                                                            + trace_N11.r)
                                                                        * (trace_N00.r
                                                                            + trace_N11.r
                                                                            - 1.0f64)
                                                                        - 0.25f64
                                                                            * Jvalue
                                                                            * (trace_N00.r
                                                                                + trace_N11.r)
                                                                            * (trace_N00.r
                                                                                + trace_N11.r
                                                                                - 2.0f64);
                                                                }
                                                            }
                                                            'port_c_scope_21224: {
                                                                ii = 0 as ::core::ffi::c_int;
                                                                while ii
                                                                    < 2 as ::core::ffi::c_int * l1
                                                                        + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_21228: {
                                                                        'port_c_scope_21229: {
                                                                            jj = 0 as ::core::ffi::c_int;
                                                                            while jj
                                                                                < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                            {
                                                                                'port_c_scope_21233: {
                                                                                    'port_c_scope_21234: {
                                                                                        kk = 0 as ::core::ffi::c_int;
                                                                                        while kk
                                                                                            < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                                        {
                                                                                            'port_c_scope_21238: {
                                                                                                'port_c_scope_21239: {
                                                                                                    ll = 0 as ::core::ffi::c_int;
                                                                                                    while ll
                                                                                                        < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                                                    {
                                                                                                        'port_c_scope_21243: {
                                                                                                            match CGlobals::dc_Type {
                                                                                                                1 => {
                                                                                                                    N_00_ac.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .r;
                                                                                                                    N_00_ac.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .i;
                                                                                                                    N_11_ac.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .r;
                                                                                                                    N_11_ac.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .i;
                                                                                                                    N_00_bd.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .r;
                                                                                                                    N_00_bd.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .i;
                                                                                                                    N_11_bd.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .r;
                                                                                                                    N_11_bd.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .i;
                                                                                                                    N_01_ac.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .r;
                                                                                                                    N_01_ac.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .i;
                                                                                                                    N_10_ac.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .r;
                                                                                                                    N_10_ac.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .i;
                                                                                                                    N_01_bd.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .r;
                                                                                                                    N_01_bd.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .i;
                                                                                                                    N_10_bd.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .r;
                                                                                                                    N_10_bd.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .i;
                                                                                                                    tmpEhub1 = 0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                        * (Cmul(N_00_ac, N_00_bd).r + Cmul(N_11_ac, N_11_bd).r
                                                                                                                            + Cmul(N_00_ac, N_11_bd).r + Cmul(N_11_ac, N_00_bd).r)
                                                                                                                        - 0.5f64
                                                                                                                            * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize))
                                                                                                                                .offset(kk as isize)
                                                                                                                            * (Cmul(N_00_ac, N_00_bd).r + Cmul(N_11_ac, N_11_bd).r);
                                                                                                                    tmpEhub2 = -0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(ll as isize))
                                                                                                                            .offset(kk as isize)
                                                                                                                        * (Cmul(N_01_ac, N_10_bd).r + Cmul(N_10_ac, N_01_bd).r);
                                                                                                                    My_Ehub += tmpEhub1 + tmpEhub2;
                                                                                                                }
                                                                                                                2 => {
                                                                                                                    N_00_ac.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_00_ac.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_11_ac.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_11_ac.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_00_bd.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_00_bd.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_11_bd.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_11_bd.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_01_ac.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_01_ac.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_10_ac.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_10_ac.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_01_bd.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_01_bd.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_10_bd.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_10_bd.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    tmpEhub1 = 0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                        * (Cmul(N_00_ac, N_00_bd).r + Cmul(N_11_ac, N_11_bd).r
                                                                                                                            + Cmul(N_00_ac, N_11_bd).r + Cmul(N_11_ac, N_00_bd).r)
                                                                                                                        - 0.5f64
                                                                                                                            * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize))
                                                                                                                                .offset(kk as isize)
                                                                                                                            * (Cmul(N_00_ac, N_00_bd).r + Cmul(N_11_ac, N_11_bd).r);
                                                                                                                    tmpEhub2 = -0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(ll as isize))
                                                                                                                            .offset(kk as isize)
                                                                                                                        * (Cmul(N_01_ac, N_10_bd).r + Cmul(N_10_ac, N_01_bd).r);
                                                                                                                    My_Ehub += tmpEhub1 + tmpEhub2;
                                                                                                                }
                                                                                                                3 => {
                                                                                                                    N_00_ac.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .r;
                                                                                                                    N_00_ac.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .i;
                                                                                                                    N_11_ac.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .r;
                                                                                                                    N_11_ac.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .i;
                                                                                                                    N_00_bd.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .r;
                                                                                                                    N_00_bd.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .i;
                                                                                                                    N_11_bd.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .r;
                                                                                                                    N_11_bd.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .i;
                                                                                                                    N_01_ac.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .r;
                                                                                                                    N_01_ac.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .i;
                                                                                                                    N_10_ac.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .r;
                                                                                                                    N_10_ac.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + ii) as isize))
                                                                                                                        .offset((cnt_start + kk) as isize))
                                                                                                                        .i;
                                                                                                                    N_01_bd.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .r;
                                                                                                                    N_01_bd.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .i;
                                                                                                                    N_10_bd.r = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .r;
                                                                                                                    N_10_bd.i = (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset((cnt_start + jj) as isize))
                                                                                                                        .offset((cnt_start + ll) as isize))
                                                                                                                        .i;
                                                                                                                    tmpEhub1 = 0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                        * (Cmul(N_00_ac, N_00_bd).r + Cmul(N_11_ac, N_11_bd).r
                                                                                                                            + Cmul(N_00_ac, N_11_bd).r + Cmul(N_11_ac, N_00_bd).r)
                                                                                                                        - 0.5f64
                                                                                                                            * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize))
                                                                                                                                .offset(kk as isize)
                                                                                                                            * (Cmul(N_00_ac, N_00_bd).r + Cmul(N_11_ac, N_11_bd).r);
                                                                                                                    tmpEhub2 = -0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(ll as isize))
                                                                                                                            .offset(kk as isize)
                                                                                                                        * (Cmul(N_01_ac, N_10_bd).r + Cmul(N_10_ac, N_01_bd).r);
                                                                                                                    My_Ehub += tmpEhub1 + tmpEhub2;
                                                                                                                }
                                                                                                                4 => {
                                                                                                                    N_00_ac.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_00_ac.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_11_ac.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_11_ac.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_00_bd.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_00_bd.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_11_bd.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_11_bd.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_01_ac.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_01_ac.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_10_ac.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_10_ac.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(ii as isize))
                                                                                                                        .offset(kk as isize);
                                                                                                                    N_01_bd.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_01_bd.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_10_bd.r = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    N_10_bd.i = *(*(*(*(*CGlobals::AMF_Array.offset(NZUJ as isize))
                                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(jj as isize))
                                                                                                                        .offset(ll as isize);
                                                                                                                    tmpEhub1 = 0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(kk as isize))
                                                                                                                            .offset(ll as isize)
                                                                                                                        * (Cmul(N_00_ac, N_00_bd).r + Cmul(N_11_ac, N_11_bd).r
                                                                                                                            + Cmul(N_00_ac, N_11_bd).r + Cmul(N_11_ac, N_00_bd).r)
                                                                                                                        - 0.5f64
                                                                                                                            * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                                .offset(ii as isize))
                                                                                                                                .offset(jj as isize))
                                                                                                                                .offset(ll as isize))
                                                                                                                                .offset(kk as isize)
                                                                                                                            * (Cmul(N_00_ac, N_00_bd).r + Cmul(N_11_ac, N_11_bd).r);
                                                                                                                    tmpEhub2 = -0.5f64
                                                                                                                        * *(*(*(*(*CGlobals::Coulomb_Array.offset(NZUJ as isize))
                                                                                                                            .offset(ii as isize))
                                                                                                                            .offset(jj as isize))
                                                                                                                            .offset(ll as isize))
                                                                                                                            .offset(kk as isize)
                                                                                                                        * (Cmul(N_01_ac, N_10_bd).r + Cmul(N_10_ac, N_01_bd).r);
                                                                                                                    My_Ehub += tmpEhub1 + tmpEhub2;
                                                                                                                }
                                                                                                                _ => {}
                                                                                                            }
                                                                                                        }
                                                                                                        ll += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            kk += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                jj += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    ii += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                mul1 += 1;
                                            }
                                        }
                                    }
                                    l1 += 1;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        My_Ehub = 2.0f64 * My_Ehub;
    }
    MPI_Allreduce(
        &raw mut My_Ehub as *const ::core::ffi::c_void,
        &raw mut Ehub as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    if CGlobals::F_U_flag == 0 as ::core::ffi::c_int {
        Ehub = 0.0f64;
    }
    return Ehub;
}
unsafe extern "C" fn Calc_EdftD() -> ::core::ffi::c_double {
    let mut My_EdftD: ::core::ffi::c_double = 0.;
    let mut EdftD: ::core::ffi::c_double = 0.;
    let mut rij: [::core::ffi::c_double; 4] = [0.; 4];
    let mut fdamp: ::core::ffi::c_double = 0.;
    let mut fdamp2: ::core::ffi::c_double = 0.;
    let mut rij0: [::core::ffi::c_double; 4] = [0.; 4];
    let mut par: ::core::ffi::c_double = 0.;
    let mut dist: ::core::ffi::c_double = 0.;
    let mut dist6: ::core::ffi::c_double = 0.;
    let mut dist2: ::core::ffi::c_double = 0.;
    let mut exparg: ::core::ffi::c_double = 0.;
    let mut expval: ::core::ffi::c_double = 0.;
    let mut rcut_dftD2: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Gc_BN: ::core::ffi::c_int = 0;
    let mut nrm: ::core::ffi::c_int = 0;
    let mut nr: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut per_flag1: ::core::ffi::c_int = 0;
    let mut per_flag2: ::core::ffi::c_int = 0;
    let mut n1_max: ::core::ffi::c_int = 0;
    let mut n2_max: ::core::ffi::c_int = 0;
    let mut n3_max: ::core::ffi::c_int = 0;
    let mut test_ene: ::core::ffi::c_double = 0.;
    let mut dblcnt_factor: ::core::ffi::c_double = 0.;
    let mut E: ::core::ffi::c_double = 0.;
    let mut dEx: ::core::ffi::c_double = 0.;
    let mut dEy: ::core::ffi::c_double = 0.;
    let mut dEz: ::core::ffi::c_double = 0.;
    let mut dist7: ::core::ffi::c_double = 0.;
    let mut my_st: [::core::ffi::c_double; 9] = [0.; 9];
    let mut st: [::core::ffi::c_double; 9] = [0.; 9];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    My_EdftD = 0.0f64;
    EdftD = 0.0f64;
    rcut_dftD2 = CGlobals::rcut_dftD * CGlobals::rcut_dftD;
    dblcnt_factor = 0.5f64;
    'port_c_scope_19955: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            my_st[i as usize] = 0.0f64;
            i += 1;
        }
    }
    'port_c_scope_19956: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_20102: {
                E = 0.0f64;
                dEx = 0.0f64;
                dEy = 0.0f64;
                dEz = 0.0f64;
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                per_flag1 = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(60 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int;
                'port_c_scope_20110: {
                    Gc_BN = 1 as ::core::ffi::c_int;
                    while Gc_BN <= CGlobals::atomnum {
                        'port_c_scope_20196: {
                            wanB = *CGlobals::WhatSpecies.offset(Gc_BN as isize);
                            per_flag2 = *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                .offset(60 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int;
                            rij0[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                .offset(Gc_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            rij0[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                .offset(Gc_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            rij0[3 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                .offset(Gc_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                    .offset(3 as ::core::ffi::c_int as isize);
                            par = CGlobals::beta_dftD
                                / *(*CGlobals::Rsum_dftD.offset(wanA as isize))
                                    .offset(wanB as isize);
                            if per_flag1 == 0 as ::core::ffi::c_int
                                && per_flag2 == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_20758: {
                                    n1_max = 0 as ::core::ffi::c_int;
                                    n2_max = 0 as ::core::ffi::c_int;
                                    n3_max = 0 as ::core::ffi::c_int;
                                }
                            } else if per_flag1 == 0 as ::core::ffi::c_int
                                && per_flag2 == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_20761: {
                                    n1_max = CGlobals::n1_DFT_D;
                                    n2_max = CGlobals::n2_DFT_D;
                                    n3_max = CGlobals::n3_DFT_D;
                                }
                            } else if per_flag1 == 1 as ::core::ffi::c_int
                                && per_flag2 == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_20764: {
                                    n1_max = 0 as ::core::ffi::c_int;
                                    n2_max = 0 as ::core::ffi::c_int;
                                    n3_max = 0 as ::core::ffi::c_int;
                                }
                            } else if per_flag1 == 1 as ::core::ffi::c_int
                                && per_flag2 == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_20767: {
                                    n1_max = CGlobals::n1_DFT_D;
                                    n2_max = CGlobals::n2_DFT_D;
                                    n3_max = CGlobals::n3_DFT_D;
                                }
                            }
                            'port_c_scope_20204: {
                                n1 = -n1_max;
                                while n1 <= n1_max {
                                    'port_c_scope_20208: {
                                        'port_c_scope_20209: {
                                            n2 = -n2_max;
                                            while n2 <= n2_max {
                                                'port_c_scope_20213: {
                                                    'port_c_scope_20214: {
                                                        n3 = -n3_max;
                                                        while n3 <= n3_max {
                                                            'port_c_scope_20218: {
                                                                if !(abs(n1) + abs(n2) + abs(n3) == 0 as ::core::ffi::c_int)
                                                                    && (per_flag1 == 0 as ::core::ffi::c_int
                                                                        && per_flag2 == 1 as ::core::ffi::c_int)
                                                                {
                                                                    'port_c_scope_20679: {
                                                                        dblcnt_factor = 1.0f64;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_20680: {
                                                                        dblcnt_factor = 0.5f64;
                                                                    }
                                                                }
                                                                rij[1 as ::core::ffi::c_int as usize] = rij0[1
                                                                    as ::core::ffi::c_int as usize]
                                                                    - (n1 as ::core::ffi::c_double
                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                            as usize][1 as ::core::ffi::c_int as usize]
                                                                        + n2 as ::core::ffi::c_double
                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                        + n3 as ::core::ffi::c_double
                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                as usize][1 as ::core::ffi::c_int as usize]);
                                                                rij[2 as ::core::ffi::c_int as usize] = rij0[2
                                                                    as ::core::ffi::c_int as usize]
                                                                    - (n1 as ::core::ffi::c_double
                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                            as usize][2 as ::core::ffi::c_int as usize]
                                                                        + n2 as ::core::ffi::c_double
                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                        + n3 as ::core::ffi::c_double
                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                as usize][2 as ::core::ffi::c_int as usize]);
                                                                rij[3 as ::core::ffi::c_int as usize] = rij0[3
                                                                    as ::core::ffi::c_int as usize]
                                                                    - (n1 as ::core::ffi::c_double
                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                            as usize][3 as ::core::ffi::c_int as usize]
                                                                        + n2 as ::core::ffi::c_double
                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                        + n3 as ::core::ffi::c_double
                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                as usize][3 as ::core::ffi::c_int as usize]);
                                                                dist2 = rij[1 as ::core::ffi::c_int
                                                                    as usize]
                                                                    * rij[1 as ::core::ffi::c_int
                                                                        as usize]
                                                                    + rij[2 as ::core::ffi::c_int
                                                                        as usize]
                                                                        * rij[2
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                    + rij[3 as ::core::ffi::c_int
                                                                        as usize]
                                                                        * rij[3
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                if 0.1f64 < dist2
                                                                    && dist2 <= rcut_dftD2
                                                                {
                                                                    'port_c_scope_20226: {
                                                                        dist = sqrt(dist2);
                                                                        dist6 =
                                                                            dist2 * dist2 * dist2;
                                                                        exparg = -CGlobals::beta_dftD
                                                                            * (dist
                                                                                / *(*CGlobals::Rsum_dftD
                                                                                    .offset(
                                                                                    wanA as isize,
                                                                                ))
                                                                                .offset(
                                                                                    wanB as isize,
                                                                                )
                                                                                - 1.0f64);
                                                                        expval = exp(exparg);
                                                                        fdamp = CGlobals::scal6_dftD
                                                                            / (1.0f64 + expval);
                                                                        E -= dblcnt_factor
                                                                            * *(*CGlobals::C6ij_dftD.offset(
                                                                                wanA as isize,
                                                                            ))
                                                                            .offset(wanB as isize)
                                                                            / dist6
                                                                            * fdamp;
                                                                        dist7 = dist6 * dist;
                                                                        fdamp2 =
                                                                            *(*CGlobals::C6ij_dftD
                                                                                .offset(
                                                                                    wanA as isize,
                                                                                ))
                                                                            .offset(wanB as isize)
                                                                                * fdamp
                                                                                / dist6
                                                                                * (expval * par
                                                                                    / (1.0f64
                                                                                        + expval)
                                                                                    - 6.0f64
                                                                                        / dist);
                                                                        dEx
                                                                            -= fdamp2 * rij[1 as ::core::ffi::c_int as usize] / dist;
                                                                        dEy
                                                                            -= fdamp2 * rij[2 as ::core::ffi::c_int as usize] / dist;
                                                                        dEz
                                                                            -= fdamp2 * rij[3 as ::core::ffi::c_int as usize] / dist;
                                                                        k = 0 as ::core::ffi::c_int;
                                                                        'port_c_scope_20239: {
                                                                            i = 1 as ::core::ffi::c_int;
                                                                            while i <= 3 as ::core::ffi::c_int {
                                                                                'port_c_scope_20243: {
                                                                                    'port_c_scope_20244: {
                                                                                        j = 1 as ::core::ffi::c_int;
                                                                                        while j <= 3 as ::core::ffi::c_int {
                                                                                            'port_c_scope_20248: {
                                                                                                my_st[k as usize]
                                                                                                    -= 0.5f64 * (fdamp2 * rij[i as usize] / dist)
                                                                                                        * rij[j as usize];
                                                                                                k += 1;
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
                                                            n3 += 1;
                                                        }
                                                    }
                                                }
                                                n2 += 1;
                                            }
                                        }
                                    }
                                    n1 += 1;
                                }
                            }
                        }
                        Gc_BN += 1;
                    }
                }
                My_EdftD += E;
                if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_20153: {
                        *(*(*CGlobals::DecEvdw.offset(0 as ::core::ffi::c_int as isize))
                            .offset(Mc_AN as isize))
                        .offset(0 as ::core::ffi::c_int as isize) = E;
                        *(*(*CGlobals::DecEvdw.offset(1 as ::core::ffi::c_int as isize))
                            .offset(Mc_AN as isize))
                        .offset(0 as ::core::ffi::c_int as isize) = E;
                    }
                }
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(17 as ::core::ffi::c_int as isize) += dEx;
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(18 as ::core::ffi::c_int as isize) += dEy;
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(19 as ::core::ffi::c_int as isize) += dEz;
            }
            Mc_AN += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_EdftD as *const ::core::ffi::c_void,
        &raw mut EdftD as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    MPI_Allreduce(
        (&raw mut my_st as *mut ::core::ffi::c_double).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
        (&raw mut st as *mut ::core::ffi::c_double).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
        9 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    'port_c_scope_19959: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_19993: {
                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                MPI_Bcast(
                    (*CGlobals::Gxyz.offset(Gc_AN as isize))
                        .offset(17 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    3 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            Gc_AN += 1;
        }
    }
    'port_c_scope_19960: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            CGlobals::Stress_Tensor[i as usize] += st[i as usize];
            i += 1;
        }
    }
    return EdftD;
}
unsafe extern "C" fn Calc_EdftD3() -> ::core::ffi::c_double {
    let mut My_EdftD: ::core::ffi::c_double = 0.;
    let mut EdftD: ::core::ffi::c_double = 0.;
    let mut E: ::core::ffi::c_double = 0.;
    let mut rij: [::core::ffi::c_double; 4] = [0.; 4];
    let mut fdamp: ::core::ffi::c_double = 0.;
    let mut fdamp6: ::core::ffi::c_double = 0.;
    let mut fdamp8: ::core::ffi::c_double = 0.;
    let mut t6: ::core::ffi::c_double = 0.;
    let mut t62: ::core::ffi::c_double = 0.;
    let mut t8: ::core::ffi::c_double = 0.;
    let mut t82: ::core::ffi::c_double = 0.;
    let mut dE6: ::core::ffi::c_double = 0.;
    let mut dE8: ::core::ffi::c_double = 0.;
    let mut dEC: ::core::ffi::c_double = 0.;
    let mut dEC0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut rij0: [::core::ffi::c_double; 4] = [0.; 4];
    let mut dist: ::core::ffi::c_double = 0.;
    let mut dist2: ::core::ffi::c_double = 0.;
    let mut dist5: ::core::ffi::c_double = 0.;
    let mut dist6: ::core::ffi::c_double = 0.;
    let mut dist7: ::core::ffi::c_double = 0.;
    let mut dist8: ::core::ffi::c_double = 0.;
    let mut rcut2: ::core::ffi::c_double = 0.;
    let mut cncut2: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Gc_BN: ::core::ffi::c_int = 0;
    let mut Gc_CN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut iZ: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut n1_max: ::core::ffi::c_int = 0;
    let mut n2_max: ::core::ffi::c_int = 0;
    let mut n3_max: ::core::ffi::c_int = 0;
    let mut per_flagA: ::core::ffi::c_double = 0.;
    let mut per_flagB: ::core::ffi::c_double = 0.;
    let mut dblcnt_factor: ::core::ffi::c_double = 0.;
    let mut dEx: ::core::ffi::c_double = 0.;
    let mut dEy: ::core::ffi::c_double = 0.;
    let mut dEz: ::core::ffi::c_double = 0.;
    let mut xn: ::core::ffi::c_double = 0.;
    let mut CN: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut dCN: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut exparg: ::core::ffi::c_double = 0.;
    let mut expval: ::core::ffi::c_double = 0.;
    let mut powarg: ::core::ffi::c_double = 0.;
    let mut powval: ::core::ffi::c_double = 0.;
    let mut Z: ::core::ffi::c_double = 0.;
    let mut W: ::core::ffi::c_double = 0.;
    let mut C6_ref: ::core::ffi::c_double = 0.;
    let mut dAi: ::core::ffi::c_double = 0.;
    let mut dBj: ::core::ffi::c_double = 0.;
    let mut Lij: ::core::ffi::c_double = 0.;
    let mut C6: ::core::ffi::c_double = 0.;
    let mut C8: ::core::ffi::c_double = 0.;
    let mut dC6ij: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut dZi: ::core::ffi::c_double = 0.;
    let mut dZj: ::core::ffi::c_double = 0.;
    let mut dWi: ::core::ffi::c_double = 0.;
    let mut dWj: ::core::ffi::c_double = 0.;
    let mut C8C6: ::core::ffi::c_double = 0.;
    let mut my_st: [::core::ffi::c_double; 9] = [0.; 9];
    let mut st: [::core::ffi::c_double; 9] = [0.; 9];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    n1_max = CGlobals::n1_CN_DFT_D;
    n2_max = CGlobals::n2_CN_DFT_D;
    n3_max = CGlobals::n3_CN_DFT_D;
    My_EdftD = 0.0f64;
    EdftD = 0.0f64;
    rcut2 = CGlobals::rcut_dftD * CGlobals::rcut_dftD;
    cncut2 = CGlobals::cncut_dftD * CGlobals::cncut_dftD;
    'port_c_scope_15745: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            my_st[i as usize] = 0.0f64;
            i += 1;
        }
    }
    CN = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    dC6ij = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    dEC0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    dCN = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_15750: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_19510: {
                let fresh2 = &raw mut *dC6ij.offset(Gc_AN as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh3 = &raw mut *dEC0.offset(Gc_AN as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_19513: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_19709: {
                            *(*dC6ij.offset(Gc_AN as isize)).offset(i as isize) = 0.0f64;
                            *(*dEC0.offset(Gc_AN as isize)).offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
                let fresh4 = &raw mut *dCN.offset(Gc_AN as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_19515: {
                    Gc_BN = 0 as ::core::ffi::c_int;
                    while Gc_BN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_19519: {
                            let fresh5 =
                                &raw mut *(*dCN.offset(Gc_AN as isize)).offset(Gc_BN as isize);
                            *fresh5 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int * n1_max + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_19521: {
                                n1 = 0 as ::core::ffi::c_int;
                                while n1 <= 2 as ::core::ffi::c_int * n1_max {
                                    'port_c_scope_19525: {
                                        let fresh6 = &raw mut *(*(*dCN.offset(Gc_AN as isize))
                                            .offset(Gc_BN as isize))
                                        .offset(n1 as isize);
                                        *fresh6 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (2 as ::core::ffi::c_int * n2_max
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_19527: {
                                            n2 = 0 as ::core::ffi::c_int;
                                            while n2 <= 2 as ::core::ffi::c_int * n2_max {
                                                'port_c_scope_19531: {
                                                    let fresh7 = &raw mut *(*(*(*dCN
                                                        .offset(Gc_AN as isize))
                                                    .offset(Gc_BN as isize))
                                                    .offset(n1 as isize))
                                                    .offset(n2 as isize);
                                                    *fresh7 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * n3_max
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_19533: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < 2 as ::core::ffi::c_int * n3_max
                                                            + 1 as ::core::ffi::c_int
                                                        {
                                                            *(*(*(*(*dCN
                                                                .offset(Gc_AN as isize))
                                                            .offset(Gc_BN as isize))
                                                            .offset(n1 as isize))
                                                            .offset(n2 as isize))
                                                            .offset(i as isize) = 0.0f64;
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                n2 += 1;
                                            }
                                        }
                                    }
                                    n1 += 1;
                                }
                            }
                        }
                        Gc_BN += 1;
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    'port_c_scope_15751: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_18892: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                iZ = *CGlobals::Spe_WhatAtom.offset(wanA as isize);
                if iZ > 0 as ::core::ffi::c_int {
                    'port_c_scope_18898: {
                        xn = 0.0f64;
                        'port_c_scope_18900: {
                            Gc_BN = 1 as ::core::ffi::c_int;
                            while Gc_BN <= CGlobals::atomnum {
                                'port_c_scope_18914: {
                                    wanB = *CGlobals::WhatSpecies.offset(Gc_BN as isize);
                                    iZ = *CGlobals::Spe_WhatAtom.offset(wanB as isize);
                                    if iZ > 0 as ::core::ffi::c_int {
                                        'port_c_scope_18919: {
                                            per_flagB = *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                .offset(60 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int
                                                as ::core::ffi::c_double;
                                            rij0[1 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                            rij0[2 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                            rij0[3 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                            if per_flagB
                                                == 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                            {
                                                'port_c_scope_19324: {
                                                    n1_max = 0 as ::core::ffi::c_int;
                                                    n2_max = 0 as ::core::ffi::c_int;
                                                    n3_max = 0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_19325: {
                                                    n1_max = CGlobals::n1_CN_DFT_D;
                                                    n2_max = CGlobals::n2_CN_DFT_D;
                                                    n3_max = CGlobals::n3_CN_DFT_D;
                                                }
                                            }
                                            'port_c_scope_18925: {
                                                n1 = -n1_max;
                                                while n1 <= n1_max {
                                                    'port_c_scope_18929: {
                                                        'port_c_scope_18930: {
                                                            n2 = -n2_max;
                                                            while n2 <= n2_max {
                                                                'port_c_scope_18934: {
                                                                    'port_c_scope_18935: {
                                                                        n3 = -n3_max;
                                                                        while n3 <= n3_max {
                                                                            'port_c_scope_18939: {
                                                                                rij[1 as ::core::ffi::c_int as usize] = rij0[1
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][1 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][1 as ::core::ffi::c_int as usize]);
                                                                                rij[2 as ::core::ffi::c_int as usize] = rij0[2
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][2 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][2 as ::core::ffi::c_int as usize]);
                                                                                rij[3 as ::core::ffi::c_int as usize] = rij0[3
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][3 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][3 as ::core::ffi::c_int as usize]);
                                                                                dist2 = rij[1 as ::core::ffi::c_int as usize]
                                                                                    * rij[1 as ::core::ffi::c_int as usize]
                                                                                    + rij[2 as ::core::ffi::c_int as usize]
                                                                                        * rij[2 as ::core::ffi::c_int as usize]
                                                                                    + rij[3 as ::core::ffi::c_int as usize]
                                                                                        * rij[3 as ::core::ffi::c_int as usize];
                                                                                if dist2 < cncut2
                                                                                    && dist2
                                                                                        > 0.1f64
                                                                                {
                                                                                    'port_c_scope_18946: {
                                                                                        dist = sqrt(
                                                                                            dist2,
                                                                                        );
                                                                                        exparg = -CGlobals::k1_dftD
                                                                                            * (*(*CGlobals::rcovab_dftD.offset(wanA as isize))
                                                                                                .offset(wanB as isize) / dist - 1.0f64);
                                                                                        expval = exp(exparg);
                                                                                        fdamp = 1.0f64 / (1.0f64 + expval);
                                                                                        xn += fdamp;
                                                                                        *(*(*(*(*dCN.offset(Gc_AN as isize)).offset(Gc_BN as isize))
                                                                                            .offset((n1 + CGlobals::n1_CN_DFT_D) as isize))
                                                                                            .offset((n2 + CGlobals::n2_CN_DFT_D) as isize))
                                                                                            .offset((n3 + CGlobals::n3_CN_DFT_D) as isize) = -fdamp * fdamp
                                                                                            * expval * CGlobals::k1_dftD
                                                                                            * *(*CGlobals::rcovab_dftD.offset(wanA as isize))
                                                                                                .offset(wanB as isize) / dist2;
                                                                                    }
                                                                                } else {
                                                                                    'port_c_scope_18947: {
                                                                                        *(*(*(*(*dCN.offset(Gc_AN as isize)).offset(Gc_BN as isize))
                                                                                            .offset((n1 + CGlobals::n1_CN_DFT_D) as isize))
                                                                                            .offset((n2 + CGlobals::n2_CN_DFT_D) as isize))
                                                                                            .offset((n3 + CGlobals::n3_CN_DFT_D) as isize) = 0.0f64;
                                                                                    }
                                                                                }
                                                                            }
                                                                            n3 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                n2 += 1;
                                                            }
                                                        }
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                Gc_BN += 1;
                            }
                        }
                        *CN.offset(Gc_AN as isize) = xn;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_15753: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_18640: {
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                iZ = *CGlobals::Spe_WhatAtom.offset(wanA as isize);
                if iZ > 0 as ::core::ffi::c_int {
                    'port_c_scope_18645: {
                        ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                        MPI_Bcast(
                            CN.offset(Gc_AN as isize) as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            ID,
                            CGlobals::mpi_comm_level1,
                        );
                        'port_c_scope_18648: {
                            Gc_BN = 1 as ::core::ffi::c_int;
                            while Gc_BN <= CGlobals::atomnum {
                                'port_c_scope_18652: {
                                    wanB = *CGlobals::WhatSpecies.offset(Gc_BN as isize);
                                    iZ = *CGlobals::Spe_WhatAtom.offset(wanB as isize);
                                    if iZ > 0 as ::core::ffi::c_int {
                                        'port_c_scope_18657: {
                                            per_flagB = *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                .offset(60 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int
                                                as ::core::ffi::c_double;
                                            if per_flagB
                                                == 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                            {
                                                'port_c_scope_18754: {
                                                    n1_max = 0 as ::core::ffi::c_int;
                                                    n2_max = 0 as ::core::ffi::c_int;
                                                    n3_max = 0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_18755: {
                                                    n1_max = CGlobals::n1_CN_DFT_D;
                                                    n2_max = CGlobals::n2_CN_DFT_D;
                                                    n3_max = CGlobals::n3_CN_DFT_D;
                                                }
                                            }
                                            'port_c_scope_18660: {
                                                n1 = -n1_max;
                                                while n1 <= n1_max {
                                                    'port_c_scope_18664: {
                                                        'port_c_scope_18665: {
                                                            n2 = -n2_max;
                                                            while n2 <= n2_max {
                                                                'port_c_scope_18669: {
                                                                    'port_c_scope_18670: {
                                                                        n3 = -n3_max;
                                                                        while n3 <= n3_max {
                                                                            'port_c_scope_18674: {
                                                                                MPI_Bcast(
                                                                                    (*(*(*(*dCN.offset(Gc_AN as isize)).offset(Gc_BN as isize))
                                                                                        .offset((n1 + CGlobals::n1_CN_DFT_D) as isize))
                                                                                        .offset((n2 + CGlobals::n2_CN_DFT_D) as isize))
                                                                                        .offset((n3 + CGlobals::n3_CN_DFT_D) as isize)
                                                                                        as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                    1 as ::core::ffi::c_int,
                                                                                    MPI_DOUBLE,
                                                                                    ID,
                                                                                    CGlobals::mpi_comm_level1,
                                                                                );
                                                                            }
                                                                            n3 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                n2 += 1;
                                                            }
                                                        }
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                Gc_BN += 1;
                            }
                        }
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    'port_c_scope_15754: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_17019: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                iZ = *CGlobals::Spe_WhatAtom.offset(wanA as isize);
                if iZ > 0 as ::core::ffi::c_int {
                    'port_c_scope_17025: {
                        dblcnt_factor = 0.5f64;
                        dEx = 0.0f64;
                        dEy = 0.0f64;
                        dEz = 0.0f64;
                        E = 0.0f64;
                        per_flagA = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(60 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            as ::core::ffi::c_double;
                        'port_c_scope_17032: {
                            Gc_BN = 1 as ::core::ffi::c_int;
                            while Gc_BN <= CGlobals::atomnum {
                                'port_c_scope_17114: {
                                    wanB = *CGlobals::WhatSpecies.offset(Gc_BN as isize);
                                    iZ = *CGlobals::Spe_WhatAtom.offset(wanB as isize);
                                    if iZ > 0 as ::core::ffi::c_int {
                                        'port_c_scope_17119: {
                                            *(*dEC0.offset(Gc_AN as isize))
                                                .offset(Gc_BN as isize) = 0.0f64;
                                            per_flagB = *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                .offset(60 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int
                                                as ::core::ffi::c_double;
                                            rij0[1 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                            rij0[2 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                            rij0[3 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                            Z = 0.0f64;
                                            W = 0.0f64;
                                            dZi = 0.0f64;
                                            dZj = 0.0f64;
                                            dWi = 0.0f64;
                                            dWj = 0.0f64;
                                            'port_c_scope_17131: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::maxcn_dftD
                                                    .offset(wanA as isize)
                                                {
                                                    'port_c_scope_18203: {
                                                        'port_c_scope_18204: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::maxcn_dftD
                                                                .offset(wanB as isize)
                                                            {
                                                                'port_c_scope_18208: {
                                                                    C6_ref = *(*(*(*(*CGlobals::C6ab_dftD
                                                                        .offset(wanA as isize))
                                                                    .offset(wanB as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                    if C6_ref > 1.0e-12f64 {
                                                                        'port_c_scope_18212: {
                                                                            dAi = *CN.offset(Gc_AN as isize)
                                                                                - *(*(*(*(*CGlobals::C6ab_dftD.offset(wanA as isize))
                                                                                    .offset(wanB as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                            dBj = *CN.offset(Gc_BN as isize)
                                                                                - *(*(*(*(*CGlobals::C6ab_dftD.offset(wanA as isize))
                                                                                    .offset(wanB as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                            exparg =
                                                                                -CGlobals::k3_dftD
                                                                                    * (dAi * dAi
                                                                                        + dBj
                                                                                            * dBj);
                                                                            Lij = exp(exparg);
                                                                            Z += C6_ref * Lij;
                                                                            W += Lij;
                                                                            dZi += C6_ref
                                                                                * Lij
                                                                                * 2.0f64
                                                                                * CGlobals::k3_dftD
                                                                                * dAi;
                                                                            dZj += C6_ref
                                                                                * Lij
                                                                                * 2.0f64
                                                                                * CGlobals::k3_dftD
                                                                                * dBj;
                                                                            dWi += Lij
                                                                                * 2.0f64
                                                                                * CGlobals::k3_dftD
                                                                                * dAi;
                                                                            dWj += Lij
                                                                                * 2.0f64
                                                                                * CGlobals::k3_dftD
                                                                                * dBj;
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
                                            if W > 1.0e-12f64 {
                                                'port_c_scope_18083: {
                                                    C6 = Z / W;
                                                    C8 = 3.0f64
                                                        * C6
                                                        * *(*CGlobals::r2r4ab_dftD
                                                            .offset(wanA as isize))
                                                        .offset(wanB as isize);
                                                    C8C6 = 3.0f64
                                                        * *(*CGlobals::r2r4ab_dftD
                                                            .offset(wanA as isize))
                                                        .offset(wanB as isize);
                                                    *(*dC6ij.offset(Gc_AN as isize))
                                                        .offset(Gc_BN as isize) =
                                                        (dZi * W - dWi * Z) / (W * W);
                                                }
                                            } else {
                                                'port_c_scope_18084: {
                                                    C6 = 0.0f64;
                                                    C8 = 0.0f64;
                                                    C8C6 = 3.0f64
                                                        * *(*CGlobals::r2r4ab_dftD
                                                            .offset(wanA as isize))
                                                        .offset(wanB as isize);
                                                    *(*dC6ij.offset(Gc_AN as isize))
                                                        .offset(Gc_BN as isize) = 0.0f64;
                                                }
                                            }
                                            if per_flagB
                                                == 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                            {
                                                'port_c_scope_18046: {
                                                    n1_max = 0 as ::core::ffi::c_int;
                                                    n2_max = 0 as ::core::ffi::c_int;
                                                    n3_max = 0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_18047: {
                                                    n1_max = CGlobals::n1_DFT_D;
                                                    n2_max = CGlobals::n2_DFT_D;
                                                    n3_max = CGlobals::n3_DFT_D;
                                                }
                                            }
                                            'port_c_scope_17134: {
                                                n1 = -n1_max;
                                                while n1 <= n1_max {
                                                    'port_c_scope_17138: {
                                                        'port_c_scope_17139: {
                                                            n2 = -n2_max;
                                                            while n2 <= n2_max {
                                                                'port_c_scope_17143: {
                                                                    'port_c_scope_17144: {
                                                                        n3 = -n3_max;
                                                                        while n3 <= n3_max {
                                                                            'port_c_scope_17148: {
                                                                                if !(abs(n1) + abs(n2) + abs(n3) == 0 as ::core::ffi::c_int)
                                                                                    && (per_flagA
                                                                                        == 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                                                                        && per_flagB
                                                                                            == 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                                                                                {
                                                                                    'port_c_scope_17968: {
                                                                                        dblcnt_factor = 1.0f64;
                                                                                    }
                                                                                } else {
                                                                                    'port_c_scope_17969: {
                                                                                        dblcnt_factor = 0.5f64;
                                                                                    }
                                                                                }
                                                                                rij[1 as ::core::ffi::c_int as usize] = rij0[1
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][1 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][1 as ::core::ffi::c_int as usize]);
                                                                                rij[2 as ::core::ffi::c_int as usize] = rij0[2
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][2 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][2 as ::core::ffi::c_int as usize]);
                                                                                rij[3 as ::core::ffi::c_int as usize] = rij0[3
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][3 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][3 as ::core::ffi::c_int as usize]);
                                                                                dist2 = rij[1 as ::core::ffi::c_int as usize]
                                                                                    * rij[1 as ::core::ffi::c_int as usize]
                                                                                    + rij[2 as ::core::ffi::c_int as usize]
                                                                                        * rij[2 as ::core::ffi::c_int as usize]
                                                                                    + rij[3 as ::core::ffi::c_int as usize]
                                                                                        * rij[3 as ::core::ffi::c_int as usize];
                                                                                if 0.1f64 < dist2
                                                                                    && dist2 < rcut2
                                                                                {
                                                                                    'port_c_scope_17156: {
                                                                                        dist = sqrt(
                                                                                            dist2,
                                                                                        );
                                                                                        dist5 = dist2 * dist2 * dist;
                                                                                        dist6 = dist2 * dist2 * dist2;
                                                                                        dist7 = dist6 * dist;
                                                                                        dist8 = dist6 * dist2;
                                                                                        if CGlobals::DFTD3_damp_dftD == 1 as ::core::ffi::c_int {
                                                                                            'port_c_scope_17486: {
                                                                                                powarg = dist
                                                                                                    / (CGlobals::sr6_dftD
                                                                                                        * *(*CGlobals::r0ab_dftD.offset(wanB as isize))
                                                                                                            .offset(wanA as isize));
                                                                                                powval = pow(powarg, -CGlobals::alp6_dftD);
                                                                                                fdamp6 = 1.0f64 / (1.0f64 + 6.0f64 * powval);
                                                                                                E -= dblcnt_factor * CGlobals::s6_dftD * C6 * fdamp6 / dist6;
                                                                                                dE6 = CGlobals::s6_dftD * C6 * fdamp6 / dist6 * (6.0f64 / dist)
                                                                                                    * (-1.0f64 + CGlobals::alp6_dftD * powval * fdamp6);
                                                                                                powarg = dist
                                                                                                    / (CGlobals::sr8_dftD
                                                                                                        * *(*CGlobals::r0ab_dftD.offset(wanB as isize))
                                                                                                            .offset(wanA as isize));
                                                                                                powval = pow(powarg, -CGlobals::alp8_dftD);
                                                                                                fdamp8 = 1.0f64 / (1.0f64 + 6.0f64 * powval);
                                                                                                E -= dblcnt_factor * CGlobals::s8_dftD * C8 * fdamp8 / dist8;
                                                                                                dE8 = CGlobals::s8_dftD * C8 * fdamp8 / dist8 * (2.0f64 / dist)
                                                                                                    * (-4.0f64 + 3.0f64 * CGlobals::alp8_dftD * powval * fdamp8);
                                                                                                *(*dEC0.offset(Gc_AN as isize)).offset(Gc_BN as isize)
                                                                                                    += CGlobals::s6_dftD * fdamp6 / dist6
                                                                                                        + CGlobals::s8_dftD * 3.0f64
                                                                                                            * *(*CGlobals::r2r4ab_dftD.offset(wanA as isize))
                                                                                                                .offset(wanB as isize) * fdamp8 / dist8;
                                                                                            }
                                                                                        }
                                                                                        if CGlobals::DFTD3_damp_dftD == 2 as ::core::ffi::c_int {
                                                                                            'port_c_scope_17285: {
                                                                                                fdamp = CGlobals::a1_dftD * sqrt(C8C6) + CGlobals::a2_dftD;
                                                                                                fdamp6 = fdamp * fdamp * fdamp * fdamp * fdamp * fdamp;
                                                                                                fdamp8 = fdamp6 * fdamp * fdamp;
                                                                                                t6 = dist6 + fdamp6;
                                                                                                t62 = t6 * t6;
                                                                                                t8 = dist8 + fdamp8;
                                                                                                t82 = t8 * t8;
                                                                                                E -= dblcnt_factor * CGlobals::s6_dftD * C6 / t6;
                                                                                                dE6 = -CGlobals::s6_dftD * C6 * 6.0f64 * dist5 / t62;
                                                                                                E -= dblcnt_factor * CGlobals::s8_dftD * C8 / t8;
                                                                                                dE8 = -CGlobals::s8_dftD * C8 * 8.0f64 * dist7 / t82;
                                                                                                *(*dEC0.offset(Gc_AN as isize)).offset(Gc_BN as isize)
                                                                                                    += CGlobals::s6_dftD / t6
                                                                                                        + CGlobals::s8_dftD * 3.0f64
                                                                                                            * *(*CGlobals::r2r4ab_dftD.offset(wanA as isize))
                                                                                                                .offset(wanB as isize) / t8;
                                                                                            }
                                                                                        }
                                                                                        dEx
                                                                                            -= (dE6 + dE8) * rij[1 as ::core::ffi::c_int as usize]
                                                                                                / dist;
                                                                                        dEy
                                                                                            -= (dE6 + dE8) * rij[2 as ::core::ffi::c_int as usize]
                                                                                                / dist;
                                                                                        dEz
                                                                                            -= (dE6 + dE8) * rij[3 as ::core::ffi::c_int as usize]
                                                                                                / dist;
                                                                                        k = 0 as ::core::ffi::c_int;
                                                                                        'port_c_scope_17168: {
                                                                                            i = 1 as ::core::ffi::c_int;
                                                                                            while i <= 3 as ::core::ffi::c_int {
                                                                                                'port_c_scope_17172: {
                                                                                                    'port_c_scope_17173: {
                                                                                                        j = 1 as ::core::ffi::c_int;
                                                                                                        while j <= 3 as ::core::ffi::c_int {
                                                                                                            'port_c_scope_17177: {
                                                                                                                my_st[k as usize]
                                                                                                                    -= 0.5f64 * ((dE6 + dE8) * rij[i as usize] / dist)
                                                                                                                        * rij[j as usize];
                                                                                                                k += 1;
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
                                                                            n3 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                n2 += 1;
                                                            }
                                                        }
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                Gc_BN += 1;
                            }
                        }
                        My_EdftD += E;
                        if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
                            'port_c_scope_17072: {
                                *(*(*CGlobals::DecEvdw.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize) = E;
                                *(*(*CGlobals::DecEvdw.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize) = E;
                            }
                        }
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(17 as ::core::ffi::c_int as isize) += dEx;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(18 as ::core::ffi::c_int as isize) += dEy;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(19 as ::core::ffi::c_int as isize) += dEz;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_EdftD as *const ::core::ffi::c_void,
        &raw mut EdftD as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    'port_c_scope_15756: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_16833: {
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                iZ = *CGlobals::Spe_WhatAtom.offset(wanA as isize);
                if iZ > 0 as ::core::ffi::c_int {
                    'port_c_scope_16838: {
                        ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                        MPI_Bcast(
                            CN.offset(Gc_AN as isize) as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            ID,
                            CGlobals::mpi_comm_level1,
                        );
                        'port_c_scope_16841: {
                            Gc_BN = 1 as ::core::ffi::c_int;
                            while Gc_BN <= CGlobals::atomnum {
                                'port_c_scope_16845: {
                                    wanB = *CGlobals::WhatSpecies.offset(Gc_BN as isize);
                                    iZ = *CGlobals::Spe_WhatAtom.offset(wanB as isize);
                                    if iZ > 0 as ::core::ffi::c_int {
                                        'port_c_scope_16850: {
                                            MPI_Bcast(
                                                (*dC6ij.offset(Gc_AN as isize))
                                                    .offset(Gc_BN as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *mut ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                MPI_DOUBLE,
                                                ID,
                                                CGlobals::mpi_comm_level1,
                                            );
                                            MPI_Bcast(
                                                (*dEC0.offset(Gc_AN as isize))
                                                    .offset(Gc_BN as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *mut ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                MPI_DOUBLE,
                                                ID,
                                                CGlobals::mpi_comm_level1,
                                            );
                                        }
                                    }
                                }
                                Gc_BN += 1;
                            }
                        }
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_15758: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_16064: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                iZ = *CGlobals::Spe_WhatAtom.offset(wanA as isize);
                if iZ > 0 as ::core::ffi::c_int {
                    'port_c_scope_16070: {
                        dEx = 0.0f64;
                        dEy = 0.0f64;
                        dEz = 0.0f64;
                        'port_c_scope_16074: {
                            Gc_BN = 1 as ::core::ffi::c_int;
                            while Gc_BN <= CGlobals::atomnum {
                                'port_c_scope_16117: {
                                    wanB = *CGlobals::WhatSpecies.offset(Gc_BN as isize);
                                    iZ = *CGlobals::Spe_WhatAtom.offset(wanB as isize);
                                    if iZ > 0 as ::core::ffi::c_int {
                                        'port_c_scope_16122: {
                                            per_flagB = *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                .offset(60 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int
                                                as ::core::ffi::c_double;
                                            rij0[1 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                            rij0[2 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                            rij0[3 as ::core::ffi::c_int as usize] =
                                                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Gxyz.offset(Gc_BN as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                            if per_flagB
                                                == 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                            {
                                                'port_c_scope_16631: {
                                                    n1_max = 0 as ::core::ffi::c_int;
                                                    n2_max = 0 as ::core::ffi::c_int;
                                                    n3_max = 0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_16632: {
                                                    n1_max = CGlobals::n1_CN_DFT_D;
                                                    n2_max = CGlobals::n2_CN_DFT_D;
                                                    n3_max = CGlobals::n3_CN_DFT_D;
                                                }
                                            }
                                            'port_c_scope_16128: {
                                                n1 = -n1_max;
                                                while n1 <= n1_max {
                                                    'port_c_scope_16132: {
                                                        'port_c_scope_16133: {
                                                            n2 = -n2_max;
                                                            while n2 <= n2_max {
                                                                'port_c_scope_16137: {
                                                                    'port_c_scope_16138: {
                                                                        n3 = -n3_max;
                                                                        while n3 <= n3_max {
                                                                            'port_c_scope_16142: {
                                                                                dEC = 0.0f64;
                                                                                rij[1 as ::core::ffi::c_int as usize] = rij0[1
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][1 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][1 as ::core::ffi::c_int as usize]);
                                                                                rij[2 as ::core::ffi::c_int as usize] = rij0[2
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][2 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][2 as ::core::ffi::c_int as usize]);
                                                                                rij[3 as ::core::ffi::c_int as usize] = rij0[3
                                                                                    as ::core::ffi::c_int as usize]
                                                                                    - (n1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][3 as ::core::ffi::c_int as usize]
                                                                                        + n2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                        + n3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][3 as ::core::ffi::c_int as usize]);
                                                                                dist2 = rij[1 as ::core::ffi::c_int as usize]
                                                                                    * rij[1 as ::core::ffi::c_int as usize]
                                                                                    + rij[2 as ::core::ffi::c_int as usize]
                                                                                        * rij[2 as ::core::ffi::c_int as usize]
                                                                                    + rij[3 as ::core::ffi::c_int as usize]
                                                                                        * rij[3 as ::core::ffi::c_int as usize];
                                                                                if 0.1f64 < dist2
                                                                                    && dist2
                                                                                        < cncut2
                                                                                {
                                                                                    'port_c_scope_16150: {
                                                                                        dist = sqrt(
                                                                                            dist2,
                                                                                        );
                                                                                        'port_c_scope_16152: {
                                                                                            Gc_CN = 1 as ::core::ffi::c_int;
                                                                                            while Gc_CN <= CGlobals::atomnum {
                                                                                                'port_c_scope_16262: {
                                                                                                    dEC
                                                                                                        += *(*dEC0.offset(Gc_AN as isize)).offset(Gc_CN as isize)
                                                                                                            * *(*dC6ij.offset(Gc_AN as isize)).offset(Gc_CN as isize)
                                                                                                            * *(*(*(*(*dCN.offset(Gc_AN as isize))
                                                                                                                .offset(Gc_BN as isize))
                                                                                                                .offset((n1 + CGlobals::n1_CN_DFT_D) as isize))
                                                                                                                .offset((n2 + CGlobals::n2_CN_DFT_D) as isize))
                                                                                                                .offset((n3 + CGlobals::n3_CN_DFT_D) as isize);
                                                                                                    dEC
                                                                                                        += *(*dEC0.offset(Gc_BN as isize)).offset(Gc_CN as isize)
                                                                                                            * *(*dC6ij.offset(Gc_BN as isize)).offset(Gc_CN as isize)
                                                                                                            * *(*(*(*(*dCN.offset(Gc_AN as isize))
                                                                                                                .offset(Gc_BN as isize))
                                                                                                                .offset((n1 + CGlobals::n1_CN_DFT_D) as isize))
                                                                                                                .offset((n2 + CGlobals::n2_CN_DFT_D) as isize))
                                                                                                                .offset((n3 + CGlobals::n3_CN_DFT_D) as isize);
                                                                                                }
                                                                                                Gc_CN += 1;
                                                                                            }
                                                                                        }
                                                                                        dEx += dEC * rij[1 as ::core::ffi::c_int as usize] / dist;
                                                                                        dEy += dEC * rij[2 as ::core::ffi::c_int as usize] / dist;
                                                                                        dEz += dEC * rij[3 as ::core::ffi::c_int as usize] / dist;
                                                                                        k = 0 as ::core::ffi::c_int;
                                                                                        'port_c_scope_16157: {
                                                                                            i = 1 as ::core::ffi::c_int;
                                                                                            while i <= 3 as ::core::ffi::c_int {
                                                                                                'port_c_scope_16161: {
                                                                                                    'port_c_scope_16162: {
                                                                                                        j = 1 as ::core::ffi::c_int;
                                                                                                        while j <= 3 as ::core::ffi::c_int {
                                                                                                            'port_c_scope_16166: {
                                                                                                                my_st[k as usize]
                                                                                                                    += 0.5f64 * dEC * rij[i as usize] / dist * rij[j as usize];
                                                                                                                k += 1;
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
                                                                            n3 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                n2 += 1;
                                                            }
                                                        }
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                Gc_BN += 1;
                            }
                        }
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(17 as ::core::ffi::c_int as isize) += dEx;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(18 as ::core::ffi::c_int as isize) += dEy;
                        *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(19 as ::core::ffi::c_int as isize) += dEz;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    MPI_Allreduce(
        (&raw mut my_st as *mut ::core::ffi::c_double).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
        (&raw mut st as *mut ::core::ffi::c_double).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
        9 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    'port_c_scope_15760: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            CGlobals::Stress_Tensor[i as usize] += st[i as usize];
            i += 1;
        }
    }
    'port_c_scope_15761: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_15957: {
                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                MPI_Bcast(
                    (*CGlobals::Gxyz.offset(Gc_AN as isize))
                        .offset(17 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    3 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            Gc_AN += 1;
        }
    }
    'port_c_scope_15762: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_15802: {
                'port_c_scope_15803: {
                    Gc_BN = 0 as ::core::ffi::c_int;
                    while Gc_BN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_15841: {
                            'port_c_scope_15842: {
                                n1 = 0 as ::core::ffi::c_int;
                                while n1 <= 2 as ::core::ffi::c_int * CGlobals::n1_CN_DFT_D {
                                    'port_c_scope_15862: {
                                        'port_c_scope_15863: {
                                            n2 = 0 as ::core::ffi::c_int;
                                            while n2
                                                <= 2 as ::core::ffi::c_int * CGlobals::n2_CN_DFT_D
                                            {
                                                'port_c_scope_15887: {
                                                    free(
                                                        *(*(*(*dCN.offset(Gc_AN as isize))
                                                            .offset(Gc_BN as isize))
                                                        .offset(n1 as isize))
                                                        .offset(n2 as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                n2 += 1;
                                            }
                                        }
                                        free(
                                            *(*(*dCN.offset(Gc_AN as isize)).offset(Gc_BN as isize))
                                                .offset(n1 as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    n1 += 1;
                                }
                            }
                            free(*(*dCN.offset(Gc_AN as isize)).offset(Gc_BN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Gc_BN += 1;
                    }
                }
                free(*dC6ij.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
                free(*dEC0.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
                free(*dCN.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Gc_AN += 1;
        }
    }
    free(dC6ij as *mut ::core::ffi::c_void);
    free(dEC0 as *mut ::core::ffi::c_void);
    free(dCN as *mut ::core::ffi::c_void);
    free(CN as *mut ::core::ffi::c_void);
    return EdftD;
}
unsafe extern "C" fn Energy_Decomposition(mut ECE: *mut ::core::ffi::c_double) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut numS: ::core::ffi::c_int = 0;
    let mut numR: ::core::ffi::c_int = 0;
    let mut My_GNum: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut max_ene: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut Ng1: ::core::ffi::c_int = 0;
    let mut Ng2: ::core::ffi::c_int = 0;
    let mut Ng3: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut DN: ::core::ffi::c_int = 0;
    let mut LN: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut n2D: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut intVH1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut intVxc: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_intVH1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_intVxc: [::core::ffi::c_double; 2] = [0.; 2];
    let mut c: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Etot: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gradxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut sden: [::core::ffi::c_double; 2] = [0.; 2];
    let mut tden: ::core::ffi::c_double = 0.;
    let mut aden: ::core::ffi::c_double = 0.;
    let mut pden: [::core::ffi::c_double; 2] = [0.; 2];
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tsum: ::core::ffi::c_double = 0.;
    let mut Total_Mul_up: ::core::ffi::c_double = 0.;
    let mut Total_Mul_dn: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    max_ene = 14 as ::core::ffi::c_int;
    Etot = 0.0f64;
    'port_c_scope_13879: {
        i = 0 as ::core::ffi::c_int;
        while i <= max_ene {
            'port_c_scope_15300: {
                Etot += *ECE.offset(i as isize);
            }
            i += 1;
        }
    }
    Etot = Etot
        - *ECE.offset(0 as ::core::ffi::c_int as isize)
        - *ECE.offset(1 as ::core::ffi::c_int as isize)
        - *ECE.offset(13 as ::core::ffi::c_int as isize);
    Total_Mul_up = 0.0f64;
    Total_Mul_dn = 0.0f64;
    'port_c_scope_13883: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_15242: {
                Total_Mul_up += *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                Total_Mul_dn += *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
            }
            Gc_AN += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_15136: {
            c[0 as ::core::ffi::c_int as usize] =
                0.5f64 * (Etot - CGlobals::Uele) / (Total_Mul_up + 1.0e-15f64);
        }
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_15139: {
            c[0 as ::core::ffi::c_int as usize] =
                (Etot - CGlobals::Uele) / (Total_Mul_up + Total_Mul_dn + 1.0e-15f64);
            c[1 as ::core::ffi::c_int as usize] = c[0 as ::core::ffi::c_int as usize];
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_15142: {
            c[0 as ::core::ffi::c_int as usize] =
                (Etot - CGlobals::Uele) / (Total_Mul_up + Total_Mul_dn + 1.0e-15f64);
            c[1 as ::core::ffi::c_int as usize] = c[0 as ::core::ffi::c_int as usize];
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_13887: {
            'port_c_scope_14739: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_14743: {
                        'port_c_scope_14744: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_14748: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_14752: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_14756: {
                                                *(*(*CGlobals::DecEkin.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(i as isize) = 0.0f64;
                                                *(*(*CGlobals::DecEv.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(i as isize) = 0.0f64;
                                                *(*(*CGlobals::DecEcon.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(i as isize) = 0.0f64;
                                                'port_c_scope_14760: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_14764: {
                                                            wanB = *CGlobals::WhatSpecies.offset(
                                                                *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize)
                                                                    as isize,
                                                            );
                                                            tnoB = *CGlobals::Spe_Total_CNO
                                                                .offset(wanB as isize);
                                                            'port_c_scope_14767: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_14771: {
                                                                        *(*(*CGlobals::DecEkin.offset(spin as isize)).offset(Mc_AN as isize))
                                                                            .offset(i as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::H0.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                        *(*(*CGlobals::DecEv.offset(spin as isize)).offset(Mc_AN as isize))
                                                                            .offset(i as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * (*(*(*(*(*CGlobals::H.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    - *(*(*(*(*CGlobals::H0.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize));
                                                                        *(*(*CGlobals::DecEcon.offset(spin as isize)).offset(Mc_AN as isize))
                                                                            .offset(i as isize)
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) * c[spin as usize];
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                Mc_AN += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_13890: {
            'port_c_scope_13891: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_13895: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_13899: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tnoA {
                                'port_c_scope_13903: {
                                    *(*(*CGlobals::DecEkin
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize) = 0.0f64;
                                    *(*(*CGlobals::DecEkin
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize) = 0.0f64;
                                    *(*(*CGlobals::DecEv
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize) = 0.0f64;
                                    *(*(*CGlobals::DecEv
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize) = 0.0f64;
                                    *(*(*CGlobals::DecEcon
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize) = 0.0f64;
                                    *(*(*CGlobals::DecEcon
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize) = 0.0f64;
                                    'port_c_scope_13910: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_13914: {
                                                wanB = *CGlobals::WhatSpecies.offset(
                                                    *(*CGlobals::natn.offset(Gc_AN as isize))
                                                        .offset(h_AN as isize)
                                                        as isize,
                                                );
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_13917: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_13921: {
                                                            *(*(*CGlobals::DecEkin.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(i as isize) +=
                                                                *(*(*(*(*(*CGlobals::DM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::H0
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                            *(*(*CGlobals::DecEkin.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(i as isize) +=
                                                                *(*(*(*(*(*CGlobals::DM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::H0
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                            *(*(*CGlobals::DecEcon.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(i as isize) +=
                                                                *(*(*(*(*(*CGlobals::DM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::OLP
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                    * c[0 as ::core::ffi::c_int
                                                                        as usize];
                                                            *(*(*CGlobals::DecEcon.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(i as isize) +=
                                                                *(*(*(*(*(*CGlobals::DM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*(*CGlobals::OLP
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                    * c[1 as ::core::ffi::c_int
                                                                        as usize];
                                                            *(*(*CGlobals::DecEv.offset(0 as ::core::ffi::c_int as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(i as isize)
                                                                += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                    * (*(*(*(*(*CGlobals::H.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize)
                                                                        - *(*(*(*(*CGlobals::H0.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                    - *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize)
                                                                        * *(*(*(*(*CGlobals::iHNL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                    + *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize)
                                                                        * (*(*(*(*(*CGlobals::H.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                            - *(*(*(*(*CGlobals::H0.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                    - *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize)
                                                                        * *(*(*(*(*CGlobals::iHNL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                    + 2.0f64
                                                                        * *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                        * *(*(*(*(*CGlobals::H.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                    - 2.0f64
                                                                        * *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                        * (*(*(*(*(*CGlobals::H.offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                            + *(*(*(*(*CGlobals::iHNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize));
                                                            *(*(*CGlobals::DecEv.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(i as isize) = 0.0f64;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
}
unsafe extern "C" fn Energy_Decomposition_CWF(mut ECE: *mut ::core::ffi::c_double) {
    let mut i: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut spinmax1: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut numS: ::core::ffi::c_int = 0;
    let mut numR: ::core::ffi::c_int = 0;
    let mut My_GNum: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut Ng1: ::core::ffi::c_int = 0;
    let mut Ng2: ::core::ffi::c_int = 0;
    let mut Ng3: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Ncwf: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut MNc: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut DN: ::core::ffi::c_int = 0;
    let mut LN: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut n2D: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut My_dcEXC: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_dcEH1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut dcEXC: [::core::ffi::c_double; 2] = [0.; 2];
    let mut dcEH1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Edc: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ne: [::core::ffi::c_double; 2] = [0.; 2];
    let mut c: [::core::ffi::c_double; 2] = [0.; 2];
    let mut LNe: ::core::ffi::c_double = 0.;
    let mut CWF_Energy2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut CWF_Energy3: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut sden: [::core::ffi::c_double; 2] = [0.; 2];
    let mut aden: ::core::ffi::c_double = 0.;
    let mut w: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut Zc: ::core::ffi::c_double = 0.;
    let mut Zh: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_13761: {
            spinmax = 0 as ::core::ffi::c_int;
            spinmax1 = 0 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_13764: {
            spinmax = 1 as ::core::ffi::c_int;
            spinmax1 = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_13767: {
            spinmax = 1 as ::core::ffi::c_int;
            spinmax1 = 0 as ::core::ffi::c_int;
        }
    }
    CWF_Energy2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10248: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_13702: {
                let fresh0 = &raw mut *CWF_Energy2.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::TNum_CWFs as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_13704: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TNum_CWFs {
                        *(*CWF_Energy2.offset(spin as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    CWF_Energy3 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10250: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_13640: {
                let fresh1 = &raw mut *CWF_Energy3.offset(spin as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::TNum_CWFs as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_13642: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TNum_CWFs {
                        *(*CWF_Energy3.offset(spin as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    XC_P_switch = 1 as ::core::ffi::c_int;
    super::Set_XC_Grid::Port_xc_grid::potential(2 as ::core::ffi::c_int, XC_P_switch, myid);
    My_dcEH1[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_dcEH1[1 as ::core::ffi::c_int as usize] = 0.0f64;
    My_dcEXC[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_dcEXC[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_10261: {
        BN = 0 as ::core::ffi::c_int;
        while BN < CGlobals::My_NumGridB_AB {
            'port_c_scope_13197: {
                sden[0 as ::core::ffi::c_int as usize] = *(*CGlobals::Density_Grid_B
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(BN as isize);
                sden[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Density_Grid_B
                    .offset(1 as ::core::ffi::c_int as isize))
                .offset(BN as isize);
                aden = *CGlobals::ADensity_Grid_B.offset(BN as isize);
                'port_c_scope_13201: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= spinmax {
                        'port_c_scope_13205: {
                            My_dcEH1[spin as usize] += (sden[spin as usize] + aden)
                                * *CGlobals::dVHart_Grid_B.offset(BN as isize);
                            My_dcEXC[spin as usize] += sden[spin as usize]
                                * *(*CGlobals::Vxc_Grid_B.offset(spin as isize))
                                    .offset(BN as isize);
                        }
                        spin += 1;
                    }
                }
            }
            BN += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    My_dcEH1[0 as ::core::ffi::c_int as usize] *= -(0.5f64 * CGlobals::GridVol);
    My_dcEH1[1 as ::core::ffi::c_int as usize] *= -(0.5f64 * CGlobals::GridVol);
    My_dcEXC[0 as ::core::ffi::c_int as usize] *= -CGlobals::GridVol;
    My_dcEXC[1 as ::core::ffi::c_int as usize] *= -CGlobals::GridVol;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_10268: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= spinmax {
            'port_c_scope_13063: {
                MPI_Allreduce(
                    (&raw mut My_dcEH1 as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    (&raw mut dcEH1 as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    (&raw mut My_dcEXC as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    (&raw mut dcEXC as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_13034: {
            dcEH1[1 as ::core::ffi::c_int as usize] = dcEH1[0 as ::core::ffi::c_int as usize];
            dcEXC[1 as ::core::ffi::c_int as usize] = dcEXC[0 as ::core::ffi::c_int as usize];
        }
    }
    Ne[0 as ::core::ffi::c_int as usize] = 0.0f64;
    Ne[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_10272: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_12988: {
                Ne[0 as ::core::ffi::c_int as usize] +=
                    *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                Ne[1 as ::core::ffi::c_int as usize] +=
                    *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
            }
            Gc_AN += 1;
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        Ne[0 as ::core::ffi::c_int as usize] =
            Ne[0 as ::core::ffi::c_int as usize] + Ne[1 as ::core::ffi::c_int as usize];
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_12829: {
            Edc[0 as ::core::ffi::c_int as usize] = dcEH1[0 as ::core::ffi::c_int as usize]
                + dcEH1[1 as ::core::ffi::c_int as usize]
                + dcEXC[0 as ::core::ffi::c_int as usize]
                + dcEXC[1 as ::core::ffi::c_int as usize]
                + *ECE.offset(6 as ::core::ffi::c_int as isize)
                + *ECE.offset(7 as ::core::ffi::c_int as isize);
            c[0 as ::core::ffi::c_int as usize] = Edc[0 as ::core::ffi::c_int as usize]
                / (Ne[0 as ::core::ffi::c_int as usize] + 1.0e-15f64);
        }
    } else {
        'port_c_scope_12830: {
            'port_c_scope_12831: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= spinmax1 {
                    'port_c_scope_12835: {
                        Edc[spin as usize] = dcEH1[spin as usize]
                            + dcEXC[spin as usize]
                            + *ECE.offset((6 as ::core::ffi::c_int + spin) as isize);
                        c[spin as usize] = Edc[spin as usize] / (Ne[spin as usize] + 1.0e-15f64);
                    }
                    spin += 1;
                }
            }
        }
    }
    'port_c_scope_10275: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= spinmax1 {
            'port_c_scope_12777: {
                'port_c_scope_12778: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TNum_CWFs {
                        'port_c_scope_12782: {
                            *(*CWF_Energy2.offset(spin as isize)).offset(i as isize) = c
                                [spin as usize]
                                * *(*CGlobals::CWF_Charge.offset(spin as isize)).offset(i as isize);
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    i0 = 0 as ::core::ffi::c_int;
    'port_c_scope_10277: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_12555: {
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                    Ncwf = 2 as ::core::ffi::c_int
                        * *CGlobals::CWF_Num_predefined.offset(Cwan as isize);
                } else {
                    Ncwf = *CGlobals::CWF_Num_predefined.offset(Cwan as isize);
                }
                if *CGlobals::G2ID.offset(Gc_AN as isize) == myid {
                    'port_c_scope_12567: {
                        Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                        sum = 2.0f64
                            * *(*(*CGlobals::DecEscc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(Mc_AN as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        LNe = 0.0f64;
                        'port_c_scope_12571: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= spinmax1 {
                                'port_c_scope_12654: {
                                    'port_c_scope_12655: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < Ncwf {
                                            'port_c_scope_12659: {
                                                LNe += *(*CGlobals::CWF_Charge
                                                    .offset(spin as isize))
                                                .offset((i0 + i) as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                            LNe *= 2.0f64;
                        }
                        'port_c_scope_12573: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= spinmax1 {
                                'port_c_scope_12577: {
                                    'port_c_scope_12578: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < Ncwf {
                                            'port_c_scope_12582: {
                                                w = *(*CGlobals::CWF_Charge.offset(spin as isize))
                                                    .offset((i0 + i) as isize)
                                                    / (LNe + 1.0e-15f64);
                                                *(*CWF_Energy3.offset(spin as isize))
                                                    .offset((i0 + i) as isize) = sum * w;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                }
                i0 += Ncwf;
            }
            Gc_AN += 1;
        }
    }
    'port_c_scope_10278: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= spinmax1 {
            'port_c_scope_12499: {
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*CWF_Energy3.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    CGlobals::TNum_CWFs,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_10344: {
            let mut i0: ::core::ffi::c_int = 0;
            let mut wan1: ::core::ffi::c_int = 0;
            let mut file_CWF: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
            let mut fp_CWF: *mut FILE = ::core::ptr::null_mut::<FILE>();
            let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
            let mut sumE: [::core::ffi::c_double; 2] = [0.; 2];
            let mut sumE2: [::core::ffi::c_double; 2] = [0.; 2];
            let mut TsumE: [::core::ffi::c_double; 2] = [0.; 2];
            let mut TsumE2: [::core::ffi::c_double; 2] = [0.; 2];
            'port_c_scope_10351: {
                let mut sp1: ::core::ffi::c_double = 0.;
                let mut sp2: ::core::ffi::c_double = 0.;
                let mut d1: ::core::ffi::c_double = 0.;
                let mut d2: ::core::ffi::c_double = 0.;
                let mut Csp: ::core::ffi::c_double = 0.;
                let mut Cd: ::core::ffi::c_double = 0.;
                sp1 = 0.0f64;
                sp2 = 0.0f64;
                Csp = 0.0f64;
                'port_c_scope_12334: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= 4 as ::core::ffi::c_int {
                        if i < CGlobals::TNum_CWFs {
                            'port_c_scope_12418: {
                                sp1 += 2.0f64
                                    * *(*CGlobals::CWF_Energy
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize);
                                sp2 += 2.0f64
                                    * (*(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize)
                                        + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize));
                                Csp += 2.0f64
                                    * *(*CGlobals::CWF_Charge
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize);
                            }
                        }
                        i += 1;
                    }
                }
                d1 = 0.0f64;
                d2 = 0.0f64;
                Cd = 0.0f64;
                'port_c_scope_12338: {
                    i = 5 as ::core::ffi::c_int;
                    while i < 10 as ::core::ffi::c_int {
                        if i < CGlobals::TNum_CWFs {
                            'port_c_scope_12342: {
                                d1 += 2.0f64
                                    * *(*CGlobals::CWF_Energy
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize);
                                d2 += 2.0f64
                                    * (*(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize)
                                        + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize));
                                Cd += 2.0f64
                                    * *(*CGlobals::CWF_Charge
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize);
                            }
                        }
                        i += 1;
                    }
                }
            }
            sprintf(
                &raw mut file_CWF as *mut ::core::ffi::c_char,
                b"%s%s.CWF_Energy\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_CWF = fopen(
                &raw mut file_CWF as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_CWF != NULL.cast() {
                'port_c_scope_10355: {
                    setvbuf(
                        fp_CWF,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(fp_CWF, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fprintf(
                        fp_CWF,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_CWF,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_CWF,
                        b"                Energy decomposition by CWF                \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_CWF,
                        b"                The unit is Hartree.                       \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_CWF,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_CWF,
                        b"***********************************************************\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_10383: {
                            fprintf(
                                fp_CWF,
                                b"             Eband(up)  Eband(dn)  Eband(sum) Eband(dif)  Edc(up)     Edc(dn)     Edc(sum)   Edc(dif)    Etot(sum)  Etot(dif)\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            i0 = 0 as ::core::ffi::c_int;
                            TsumE[0 as ::core::ffi::c_int as usize] = 0.0f64;
                            TsumE[1 as ::core::ffi::c_int as usize] = 0.0f64;
                            TsumE2[0 as ::core::ffi::c_int as usize] = 0.0f64;
                            TsumE2[1 as ::core::ffi::c_int as usize] = 0.0f64;
                            'port_c_scope_10836: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_11859: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        sumE[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumE[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumE2[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumE2[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                        'port_c_scope_11865: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= CGlobals::SpinP_switch {
                                                'port_c_scope_12071: {
                                                    'port_c_scope_12072: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::CWF_Num_predefined
                                                            .offset(wan1 as isize)
                                                        {
                                                            'port_c_scope_12076: {
                                                                sumE[spin as usize] +=
                                                                    *(*CGlobals::CWF_Energy
                                                                        .offset(spin as isize))
                                                                    .offset((i0 + i) as isize);
                                                                sumE2[spin as usize] +=
                                                                    *(*CWF_Energy2
                                                                        .offset(spin as isize))
                                                                    .offset((i0 + i) as isize)
                                                                        + *(*CWF_Energy3
                                                                            .offset(spin as isize))
                                                                        .offset((i0 + i) as isize);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                spin += 1;
                                            }
                                        }
                                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                            'port_c_scope_12042: {
                                                sumE[1 as ::core::ffi::c_int as usize] =
                                                    sumE[0 as ::core::ffi::c_int as usize];
                                                sumE2[1 as ::core::ffi::c_int as usize] =
                                                    sumE2[0 as ::core::ffi::c_int as usize];
                                            }
                                        }
                                        fprintf(
                                            fp_CWF,
                                            b" %4d %4s  %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            sumE[0 as ::core::ffi::c_int as usize],
                                            sumE[1 as ::core::ffi::c_int as usize],
                                            sumE[0 as ::core::ffi::c_int as usize]
                                                + sumE[1 as ::core::ffi::c_int as usize],
                                            sumE[0 as ::core::ffi::c_int as usize]
                                                - sumE[1 as ::core::ffi::c_int as usize],
                                            sumE2[0 as ::core::ffi::c_int as usize],
                                            sumE2[1 as ::core::ffi::c_int as usize],
                                            sumE2[0 as ::core::ffi::c_int as usize]
                                                + sumE2[1 as ::core::ffi::c_int as usize],
                                            sumE2[0 as ::core::ffi::c_int as usize]
                                                - sumE2[1 as ::core::ffi::c_int as usize],
                                            sumE[0 as ::core::ffi::c_int as usize]
                                                + sumE[1 as ::core::ffi::c_int as usize]
                                                + sumE2[0 as ::core::ffi::c_int as usize]
                                                + sumE2[1 as ::core::ffi::c_int as usize],
                                            sumE[0 as ::core::ffi::c_int as usize]
                                                + sumE2[0 as ::core::ffi::c_int as usize]
                                                - sumE[1 as ::core::ffi::c_int as usize]
                                                - sumE2[1 as ::core::ffi::c_int as usize],
                                        );
                                        i0 += *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                        'port_c_scope_11869: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= CGlobals::SpinP_switch {
                                                'port_c_scope_11873: {
                                                    TsumE[spin as usize] += sumE[spin as usize];
                                                    TsumE2[spin as usize] += sumE2[spin as usize];
                                                }
                                                spin += 1;
                                            }
                                        }
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            fprintf(fp_CWF, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_CWF,
                                b" Sum of decomposed energies evaluated by CWF\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF,
                                b"        up  = %12.8f  down = %12.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                TsumE[0 as ::core::ffi::c_int as usize]
                                    + TsumE2[0 as ::core::ffi::c_int as usize],
                                TsumE[1 as ::core::ffi::c_int as usize]
                                    + TsumE2[1 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_CWF,
                                b"  Total Sum = %12.8f  Dif  = %12.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                TsumE[0 as ::core::ffi::c_int as usize]
                                    + TsumE2[0 as ::core::ffi::c_int as usize]
                                    + TsumE[1 as ::core::ffi::c_int as usize]
                                    + TsumE2[1 as ::core::ffi::c_int as usize],
                                TsumE[0 as ::core::ffi::c_int as usize]
                                    + TsumE2[0 as ::core::ffi::c_int as usize]
                                    - TsumE[1 as ::core::ffi::c_int as usize]
                                    - TsumE2[1 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_CWF,
                                b"\n\n  Orbitally decomposed energies (Hartree) evaluated by CWF\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            i0 = 0 as ::core::ffi::c_int;
                            'port_c_scope_10843: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_10847: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        fprintf(
                                            fp_CWF,
                                            b"\n %4d%4s  Eband(up)  Eband(dn)  Eband(sum) Eband(dif) Edc(up)    Edc(dn)    Edc(sum)   Edc(dif)   Etot(sum)  Etot(dif)\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                        );
                                        fprintf(
                                            fp_CWF,
                                            b"  orbital index\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        sumE[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumE[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                            'port_c_scope_10865: {
                                                'port_c_scope_11280: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::CWF_Num_predefined
                                                        .offset(wan1 as isize)
                                                    {
                                                        'port_c_scope_11284: {
                                                            fprintf(
                                                                fp_CWF,
                                                                b"   %2d    %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                i,
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    - *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_10868: {
                                                'port_c_scope_10869: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::CWF_Num_predefined
                                                        .offset(wan1 as isize)
                                                    {
                                                        'port_c_scope_10873: {
                                                            fprintf(
                                                                fp_CWF,
                                                                b"   %2d    %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f %10.6f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                i,
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CGlobals::CWF_Energy.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    - *(*CGlobals::CWF_Energy.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CWF_Energy2.offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy2.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CWF_Energy2.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CWF_Energy3.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CGlobals::CWF_Energy.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy2.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy2.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    + *(*CWF_Energy3.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CGlobals::CWF_Energy.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CWF_Energy2.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize)
                                                                    - *(*CWF_Energy3.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        }
                                        i0 += *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                    }
                                    Gc_AN += 1;
                                }
                            }
                        }
                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_10386: {
                            fprintf(
                                fp_CWF,
                                b"                Eband        Edc           Etot\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            i0 = 0 as ::core::ffi::c_int;
                            TsumE[0 as ::core::ffi::c_int as usize] = 0.0f64;
                            TsumE2[0 as ::core::ffi::c_int as usize] = 0.0f64;
                            'port_c_scope_10391: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_10632: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        sumE[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumE2[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        'port_c_scope_10636: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 2 as ::core::ffi::c_int
                                                * *CGlobals::CWF_Num_predefined
                                                    .offset(wan1 as isize)
                                            {
                                                'port_c_scope_10712: {
                                                    sumE[0 as ::core::ffi::c_int as usize] +=
                                                        *(*CGlobals::CWF_Energy.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((i0 + i) as isize);
                                                    sumE2[0 as ::core::ffi::c_int as usize] +=
                                                        *(*CWF_Energy2.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((i0 + i) as isize)
                                                            + *(*CWF_Energy3.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((i0 + i) as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        fprintf(
                                            fp_CWF,
                                            b" %4d %4s     %10.6f %10.6f %10.6f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            sumE[0 as ::core::ffi::c_int as usize],
                                            sumE2[0 as ::core::ffi::c_int as usize],
                                            sumE[0 as ::core::ffi::c_int as usize]
                                                + sumE2[0 as ::core::ffi::c_int as usize],
                                        );
                                        i0 += 2 as ::core::ffi::c_int
                                            * *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                        TsumE[0 as ::core::ffi::c_int as usize] +=
                                            sumE[0 as ::core::ffi::c_int as usize];
                                        TsumE2[0 as ::core::ffi::c_int as usize] +=
                                            sumE2[0 as ::core::ffi::c_int as usize];
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            fprintf(fp_CWF, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_CWF,
                                b"  Total Sum = %12.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                TsumE[0 as ::core::ffi::c_int as usize]
                                    + TsumE2[0 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_CWF,
                                b"\n\n  Orbitally decomposed energies (Hartree) evaluated by CWF\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            i0 = 0 as ::core::ffi::c_int;
                            'port_c_scope_10396: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_10400: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        fprintf(
                                            fp_CWF,
                                            b"\n %4d%4s       Eband      Edc        Etot\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                        );
                                        fprintf(
                                            fp_CWF,
                                            b"  orbital index\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        sumE[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumE[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                        'port_c_scope_10407: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 2 as ::core::ffi::c_int
                                                * *CGlobals::CWF_Num_predefined
                                                    .offset(wan1 as isize)
                                            {
                                                'port_c_scope_10424: {
                                                    fprintf(
                                                        fp_CWF,
                                                        b"   %2d         %10.6f %10.6f %10.6f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        i,
                                                        *(*CGlobals::CWF_Energy.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((i0 + i) as isize),
                                                        *(*CWF_Energy2.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((i0 + i) as isize)
                                                            + *(*CWF_Energy3.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((i0 + i) as isize),
                                                        *(*CGlobals::CWF_Energy.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((i0 + i) as isize)
                                                            + *(*CWF_Energy2.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((i0 + i) as isize)
                                                            + *(*CWF_Energy3.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((i0 + i) as isize),
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        i0 += 2 as ::core::ffi::c_int
                                            * *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                    }
                                    Gc_AN += 1;
                                }
                            }
                        }
                    }
                    fclose(fp_CWF);
                }
            } else {
                'port_c_scope_10356: {
                    printf(
                        b"Failure of saving the CWF_Energy file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    'port_c_scope_10280: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_10324: {
                free(*CWF_Energy2.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CWF_Energy2 as *mut ::core::ffi::c_void);
    'port_c_scope_10282: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_10294: {
                free(*CWF_Energy3.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CWF_Energy3 as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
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
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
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
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Stress_Tensor: [::core::ffi::c_double; 9];
    }
    unsafe extern "C" {
        pub(super) static mut UpV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure: ::core::ffi::c_double;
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
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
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
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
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
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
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
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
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
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_Step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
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
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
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
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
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
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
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
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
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
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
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
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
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
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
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
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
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
        pub(super) static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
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
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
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
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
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
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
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
        pub(super) static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN: *mut ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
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
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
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
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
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
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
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
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut nblk: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_FWHM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_AddMaxE: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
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
    #[no_mangle]
    pub static mut OneD2Mc_AN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut OneD2h_AN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut OneD_Nloop: ::core::ffi::c_int = 0;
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
pub struct ompi_request_t {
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

pub const YOUSO10: ::core::ffi::c_int = 500;
