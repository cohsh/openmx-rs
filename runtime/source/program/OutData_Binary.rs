// Original source: source/OutData_Binary.c (not built by the original makefile).
// /**********************************************************************
//   OutData_Binary.c:
//
//    OutData_Binary.c is a subrutine to output values of electron densities,
//    potetianls, wave functions, and etc. on the grids in the format of
//    Gaussian cube, and atomic cartesian coordinates.
//    However, the data are stored in a binary format, and the text format
//    can be recovered by a post processing code "bin2txt.c".
//
//   Log of OutData_Binary.c:
//
//      27/Dec/2012  Released by T. Ozaki
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn system(__command: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn log10(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn fsync(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn Data_Grid_Copy_B2C_2(
        data_B: *mut *mut ::core::ffi::c_double,
        data_C: *mut *mut ::core::ffi::c_double,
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
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn fnjoint2(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
        name4: *mut ::core::ffi::c_char,
    );
    fn GN2N(GN: ::core::ffi::c_int, N3: *mut ::core::ffi::c_int);
    fn Get_Grid_XYZ(GN: ::core::ffi::c_int, xyz: *mut ::core::ffi::c_double);
    fn sgn(nu: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Isend(
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        dest: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        request: *mut MPI_Request,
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
    fn MPI_Reduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Wait(request: *mut MPI_Request, status: *mut MPI_Status) -> ::core::ffi::c_int;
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
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SEEK_END: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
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
pub const YOUSO10: ::core::ffi::c_int = 500 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const CUBE_EXTENSION: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b".cube.bin\0") };
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const MPI_SUM: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_sum).cast();
pub unsafe extern "C" fn OutData_Binary(
    mut inputfile: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    let mut operate: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut i: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut fname1: [::core::ffi::c_char; 300] = [0; 300];
    let mut fname2: [::core::ffi::c_char; 300] = [0; 300];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut buf1: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut buf2: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut Stime);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        printf(
            b"\noutputting data on grids to files...\n\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    out_atomxyz();
    if 1 as ::core::ffi::c_int <= CGlobals::level_fileout {
        'port_c_scope_30823: {
            out_density();
            out_Veff();
            out_Vhart();
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_fileout {
        'port_c_scope_30801: {
            out_grid();
            if CGlobals::ProExpn_VNA == 0 as ::core::ffi::c_int {
                out_Vna();
            }
            out_Vxc();
        }
    }
    if CGlobals::specified_system != 0 as ::core::ffi::c_int {
        out_coordinates_bulk();
    }
    if CGlobals::MO_fileout == 1 as ::core::ffi::c_int
        && CGlobals::specified_system == 0 as ::core::ffi::c_int
    {
        'port_c_scope_30755: {
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                out_Cluster_NC_MO();
            } else {
                out_Cluster_MO();
            }
        }
    } else if CGlobals::MO_fileout == 1 as ::core::ffi::c_int
        && CGlobals::specified_system != 0 as ::core::ffi::c_int
    {
        'port_c_scope_30758: {
            out_Bulk_MO();
        }
    }
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_30743: {
            out_OrbOpt(inputfile);
        }
    }
    if CGlobals::cal_partial_charge != 0 {
        'port_c_scope_30735: {
            out_Partial_Charge_Density();
        }
    }
    if CGlobals::Dos_fileout != 0
        && (CGlobals::Solver == 5 as ::core::ffi::c_int
            || CGlobals::Solver == 6 as ::core::ffi::c_int
            || CGlobals::Solver == 8 as ::core::ffi::c_int
            || CGlobals::Solver == 11 as ::core::ffi::c_int)
    {
        'port_c_scope_30496: {
            if myid == Host_ID {
                'port_c_scope_30499: {
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.Dos.vec\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp1 = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"ab\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if fp1 != NULL.cast() {
                        'port_c_scope_30667: {
                            remove(&raw mut fname1 as *mut ::core::ffi::c_char);
                            fclose(fp1);
                        }
                    }
                    'port_c_scope_30503: {
                        i = 0 as ::core::ffi::c_int;
                        while i < numprocs {
                            'port_c_scope_30545: {
                                sprintf(
                                    &raw mut fname1 as *mut ::core::ffi::c_char,
                                    b"%s%s.Dos.vec\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                );
                                fp1 = fopen(
                                    &raw mut fname1 as *mut ::core::ffi::c_char,
                                    b"ab\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fseek(fp1, 0 as ::core::ffi::c_long, SEEK_END);
                                sprintf(
                                    &raw mut fname2 as *mut ::core::ffi::c_char,
                                    b"%s%s.Dos.vec%i\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    i,
                                );
                                fp2 = fopen(
                                    &raw mut fname2 as *mut ::core::ffi::c_char,
                                    b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                if fp2 != NULL.cast() {
                                    'port_c_scope_30560: {
                                        'port_c_scope_30561: {
                                            c = getc(fp2);
                                            while c != EOF {
                                                putc(c, fp1);
                                                c = getc(fp2);
                                            }
                                        }
                                        fclose(fp2);
                                    }
                                }
                                fclose(fp1);
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_30504: {
                        i = 0 as ::core::ffi::c_int;
                        while i < numprocs {
                            'port_c_scope_30508: {
                                sprintf(
                                    &raw mut fname2 as *mut ::core::ffi::c_char,
                                    b"%s%s.Dos.vec%i\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    i,
                                );
                                remove(&raw mut fname2 as *mut ::core::ffi::c_char);
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    dtime(&raw mut Etime);
    return Etime - Stime;
}
unsafe extern "C" fn out_density() {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut vx: ::core::ffi::c_double = 0.;
    let mut vy: ::core::ffi::c_double = 0.;
    let mut vz: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut sden: ::core::ffi::c_double = 0.;
    let mut oden: ::core::ffi::c_double = 0.;
    let mut xmin: ::core::ffi::c_double = 0.;
    let mut ymin: ::core::ffi::c_double = 0.;
    let mut zmin: ::core::ffi::c_double = 0.;
    let mut xmax: ::core::ffi::c_double = 0.;
    let mut ymax: ::core::ffi::c_double = 0.;
    let mut zmax: ::core::ffi::c_double = 0.;
    let mut fname: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".tden\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file2: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".den0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file3: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".den1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file4: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".sden\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file9: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".nc.xsf\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file10: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".ncsden.xsf.bin\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file12: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".nco.xsf\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file11: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".dden\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    strcat(
        &raw mut file1 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    strcat(
        &raw mut file2 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    strcat(
        &raw mut file3 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    strcat(
        &raw mut file4 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    strcat(
        &raw mut file11 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file11 as *mut ::core::ffi::c_char,
        digit,
        myid,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_17182: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            if myid == Host_ID {
                Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
            }
            'port_c_scope_17192: {
                MN = 0 as ::core::ffi::c_int;
                while MN < CGlobals::My_NumGridB_AB {
                    'port_c_scope_17218: {
                        *CGlobals::ADensity_Grid_B.offset(MN as isize) =
                            *(*CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize))
                                .offset(MN as isize)
                                + *(*CGlobals::Density_Grid_B
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(MN as isize)
                                - 2.0f64 * *CGlobals::ADensity_Grid_B.offset(MN as isize);
                    }
                    MN += 1;
                }
            }
            Print_CubeData(
                fp,
                &raw mut file11 as *mut ::core::ffi::c_char,
                CGlobals::ADensity_Grid_B,
                NULL as *mut ::core::ffi::c_double,
                NULL as *mut ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_17183: {
            printf(
                b"Failure of saving the electron density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file1 as *mut ::core::ffi::c_char,
        digit,
        myid,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_17029: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            if myid == Host_ID {
                Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
            }
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_17041: {
                    'port_c_scope_17066: {
                        MN = 0 as ::core::ffi::c_int;
                        while MN < CGlobals::My_NumGridB_AB {
                            'port_c_scope_17093: {
                                *(*CGlobals::Density_Grid_B
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(MN as isize) = 2.0f64
                                    * *(*CGlobals::Density_Grid_B
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(MN as isize);
                            }
                            MN += 1;
                        }
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                        NULL as *mut ::core::ffi::c_double,
                        NULL as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                'port_c_scope_17042: {
                    Print_CubeData(
                        fp,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize),
                        b"add\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    } else {
        'port_c_scope_17030: {
            printf(
                b"Failure of saving the electron density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        'port_c_scope_15792: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file2 as *mut ::core::ffi::c_char,
                digit,
                myid,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_16933: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    if myid == Host_ID {
                        Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file2 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                        NULL.cast::<::core::ffi::c_double>(),
                        NULL.cast::<::core::ffi::c_char>(),
                    );
                }
            } else {
                'port_c_scope_16934: {
                    printf(
                        b"Failure of saving the electron density\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file3 as *mut ::core::ffi::c_char,
                digit,
                myid,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_16845: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    if myid == Host_ID {
                        Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file3 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize),
                        NULL.cast::<::core::ffi::c_double>(),
                        NULL.cast::<::core::ffi::c_char>(),
                    );
                }
            } else {
                'port_c_scope_16846: {
                    printf(
                        b"Failure of saving the electron density\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file4 as *mut ::core::ffi::c_char,
                digit,
                myid,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_15800: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    if myid == Host_ID {
                        Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file4 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize),
                        b"diff\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                'port_c_scope_15801: {
                    printf(
                        b"Failure of saving the electron density\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_13876: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file10 as *mut ::core::ffi::c_char,
                digit,
                myid,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_14652: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    Print_VectorData(
                        fp,
                        &raw mut file10 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize),
                        *CGlobals::Density_Grid_B.offset(2 as ::core::ffi::c_int as isize),
                        *CGlobals::Density_Grid_B.offset(3 as ::core::ffi::c_int as isize),
                    );
                }
            } else {
                'port_c_scope_14653: {
                    printf(
                        b"Failure of saving the electron spin density with a vector\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            if myid == Host_ID {
                'port_c_scope_13881: {
                    sprintf(
                        &raw mut fname as *mut ::core::ffi::c_char,
                        b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file9 as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if fp != NULL.cast() {
                        'port_c_scope_14279: {
                            setvbuf(
                                fp,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                _IOFBF,
                                fp_bsize as size_t,
                            );
                            fprintf(
                                fp,
                                b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp,
                                b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp,
                                b" %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                BohrR
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp,
                                b" %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                BohrR
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp,
                                b" %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                BohrR
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp,
                                b"PRIMCOORD\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp,
                                b"%4d 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::atomnum,
                            );
                            'port_c_scope_14295: {
                                ct_AN = 1 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_14305: {
                                        i = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                                        j = *CGlobals::Spe_WhatAtom.offset(i as isize);
                                        theta = *CGlobals::Angle0_Spin.offset(ct_AN as isize);
                                        phi = *CGlobals::Angle1_Spin.offset(ct_AN as isize);
                                        sden = *CGlobals::InitN_USpin.offset(ct_AN as isize)
                                            - *CGlobals::InitN_DSpin.offset(ct_AN as isize);
                                        vx = sden * sin(theta) * cos(phi);
                                        vy = sden * sin(theta) * sin(phi);
                                        vz = sden * cos(theta);
                                        fprintf(
                                            fp,
                                            b"%s %13.3E %13.3E %13.3E %13.3E %13.3E %13.3E\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut *(&raw mut CGlobals::Atom_Symbol
                                                as *mut [::core::ffi::c_char; 4])
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_char,
                                            BohrR
                                                * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                            BohrR
                                                * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            BohrR
                                                * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize),
                                            vx,
                                            vy,
                                            vz,
                                        );
                                    }
                                    ct_AN += 1;
                                }
                            }
                            fclose(fp);
                        }
                    } else {
                        'port_c_scope_14280: {
                            printf(
                                b"Failure of saving the Mulliken spin vector\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    sprintf(
                        &raw mut fname as *mut ::core::ffi::c_char,
                        b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file12 as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if fp != NULL.cast() {
                        'port_c_scope_13887: {
                            setvbuf(
                                fp,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                _IOFBF,
                                fp_bsize as size_t,
                            );
                            fprintf(
                                fp,
                                b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp,
                                b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp,
                                b" %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                BohrR
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp,
                                b" %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                BohrR
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp,
                                b" %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                BohrR
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize],
                                BohrR
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp,
                                b"PRIMCOORD\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp,
                                b"%4d 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::atomnum,
                            );
                            'port_c_scope_13905: {
                                ct_AN = 1 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_13917: {
                                        i = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                                        j = *CGlobals::Spe_WhatAtom.offset(i as isize);
                                        theta = *CGlobals::Angle0_Orbital.offset(ct_AN as isize);
                                        phi = *CGlobals::Angle1_Orbital.offset(ct_AN as isize);
                                        oden = *CGlobals::OrbitalMoment.offset(ct_AN as isize);
                                        vx = oden * sin(theta) * cos(phi);
                                        vy = oden * sin(theta) * sin(phi);
                                        vz = oden * cos(theta);
                                        fprintf(
                                            fp,
                                            b"%s %13.3E %13.3E %13.3E %13.3E %13.3E %13.3E\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut *(&raw mut CGlobals::Atom_Symbol
                                                as *mut [::core::ffi::c_char; 4])
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_char,
                                            BohrR
                                                * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                            BohrR
                                                * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            BohrR
                                                * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize),
                                            vx,
                                            vy,
                                            vz,
                                        );
                                    }
                                    ct_AN += 1;
                                }
                            }
                            fclose(fp);
                        }
                    } else {
                        'port_c_scope_13888: {
                            printf(
                                b"Failure of saving orbital magnetic moments\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
    }
}
unsafe extern "C" fn out_Vhart() {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    let mut fname: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".vhart\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    strcat(
        &raw mut file1 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file1 as *mut ::core::ffi::c_char,
        digit,
        myid,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_17631: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            if myid == Host_ID {
                Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
            }
            Print_CubeData(
                fp,
                &raw mut file1 as *mut ::core::ffi::c_char,
                CGlobals::dVHart_Grid_B,
                NULL.cast::<::core::ffi::c_double>(),
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    } else {
        'port_c_scope_17632: {
            printf(
                b"Failure of saving the electron density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
unsafe extern "C" fn out_Vna() {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut fname: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".vna\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    strcat(
        &raw mut file1 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file1 as *mut ::core::ffi::c_char,
        digit,
        myid,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_17778: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            if myid == Host_ID {
                Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
            }
            Print_CubeData(
                fp,
                &raw mut file1 as *mut ::core::ffi::c_char,
                CGlobals::VNA_Grid_B,
                NULL.cast::<::core::ffi::c_double>(),
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    } else {
        'port_c_scope_17779: {
            printf(
                b"Failure of saving the electron density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
unsafe extern "C" fn out_Vxc() {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Ng1: ::core::ffi::c_int = 0;
    let mut Ng2: ::core::ffi::c_int = 0;
    let mut Ng3: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut DN: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut fname: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".vxc0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file2: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".vxc1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    strcat(
        &raw mut file1 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    strcat(
        &raw mut file2 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    Set_XC_Grid(
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        CGlobals::XC_switch,
        *CGlobals::Density_Grid_D.offset(0 as ::core::ffi::c_int as isize),
        *CGlobals::Density_Grid_D.offset(1 as ::core::ffi::c_int as isize),
        *CGlobals::Density_Grid_D.offset(2 as ::core::ffi::c_int as isize),
        *CGlobals::Density_Grid_D.offset(3 as ::core::ffi::c_int as isize),
        *CGlobals::Vxc_Grid_D.offset(0 as ::core::ffi::c_int as isize),
        *CGlobals::Vxc_Grid_D.offset(1 as ::core::ffi::c_int as isize),
        *CGlobals::Vxc_Grid_D.offset(2 as ::core::ffi::c_int as isize),
        *CGlobals::Vxc_Grid_D.offset(3 as ::core::ffi::c_int as isize),
        NULL.cast::<*mut *mut ::core::ffi::c_double>(),
        NULL.cast::<*mut *mut ::core::ffi::c_double>(),
    );
    Ng1 = CGlobals::Max_Grid_Index_D[1 as ::core::ffi::c_int as usize]
        - CGlobals::Min_Grid_Index_D[1 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int;
    Ng2 = CGlobals::Max_Grid_Index_D[2 as ::core::ffi::c_int as usize]
        - CGlobals::Min_Grid_Index_D[2 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int;
    Ng3 = CGlobals::Max_Grid_Index_D[3 as ::core::ffi::c_int as usize]
        - CGlobals::Min_Grid_Index_D[3 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int;
    'port_c_scope_17929: {
        n = 0 as ::core::ffi::c_int;
        while n < *CGlobals::Num_Rcv_Grid_B2D.offset(myid as isize) {
            'port_c_scope_18096: {
                DN = *(*CGlobals::Index_Rcv_Grid_B2D.offset(myid as isize)).offset(n as isize);
                BN = *(*CGlobals::Index_Snd_Grid_B2D.offset(myid as isize)).offset(n as isize);
                i = DN / (Ng2 * Ng3);
                j = (DN - i * Ng2 * Ng3) / Ng3;
                k = DN - i * Ng2 * Ng3 - j * Ng3;
                if !(i <= 1 as ::core::ffi::c_int
                    || Ng1 - 2 as ::core::ffi::c_int <= i
                    || j <= 1 as ::core::ffi::c_int
                    || Ng2 - 2 as ::core::ffi::c_int <= j
                    || k <= 1 as ::core::ffi::c_int
                    || Ng3 - 2 as ::core::ffi::c_int <= k)
                {
                    'port_c_scope_18104: {
                        'port_c_scope_18105: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_18109: {
                                    *(*CGlobals::Vxc_Grid_B.offset(spin as isize))
                                        .offset(BN as isize) = *(*CGlobals::Vxc_Grid_D
                                        .offset(spin as isize))
                                    .offset(DN as isize);
                                }
                                spin += 1;
                            }
                        }
                    }
                }
            }
            n += 1;
        }
    }
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s%s%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file1 as *mut ::core::ffi::c_char,
        myid,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_18019: {
            if myid == Host_ID {
                Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
            }
            Print_CubeData(
                fp,
                &raw mut file1 as *mut ::core::ffi::c_char,
                *CGlobals::Vxc_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                NULL.cast::<::core::ffi::c_double>(),
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    } else {
        'port_c_scope_18020: {
            printf(
                b"Failure of saving the electron density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if 1 as ::core::ffi::c_int <= CGlobals::SpinP_switch {
        'port_c_scope_17934: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s%s%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file2 as *mut ::core::ffi::c_char,
                myid,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_17938: {
                    if myid == Host_ID {
                        Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file2 as *mut ::core::ffi::c_char,
                        *CGlobals::Vxc_Grid_B.offset(1 as ::core::ffi::c_int as isize),
                        NULL.cast::<::core::ffi::c_double>(),
                        NULL.cast::<::core::ffi::c_char>(),
                    );
                }
            } else {
                'port_c_scope_17939: {
                    printf(
                        b"Failure of saving the electron density\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn out_Veff() {
    let mut fname: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".v0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file2: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".v1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    strcat(
        &raw mut file1 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    strcat(
        &raw mut file2 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file1 as *mut ::core::ffi::c_char,
        digit,
        myid,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_17500: {
            if myid == Host_ID {
                Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
            }
            Print_CubeData(
                fp,
                &raw mut file1 as *mut ::core::ffi::c_char,
                *CGlobals::Vpot_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                NULL.cast::<::core::ffi::c_double>(),
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    } else {
        'port_c_scope_17501: {
            printf(
                b"Failure of saving the electron density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if 1 as ::core::ffi::c_int <= CGlobals::SpinP_switch {
        'port_c_scope_17412: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file2 as *mut ::core::ffi::c_char,
                digit,
                myid,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_17416: {
                    if myid == Host_ID {
                        Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file2 as *mut ::core::ffi::c_char,
                        *CGlobals::Vpot_Grid_B.offset(1 as ::core::ffi::c_int as isize),
                        NULL.cast::<::core::ffi::c_double>(),
                        NULL.cast::<::core::ffi::c_char>(),
                    );
                }
            } else {
                'port_c_scope_17417: {
                    printf(
                        b"Failure of saving the electron density\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn out_grid() {
    let mut N: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".grid.bin\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_18430: {
            dlist = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Ngrid2 as size_t)
                    .wrapping_mul(CGlobals::Ngrid3 as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut ::core::ffi::c_double;
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file1 as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_18443: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fwrite(
                        &raw mut CGlobals::Ngrid1 as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp,
                    );
                    fwrite(
                        &raw mut CGlobals::Ngrid2 as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp,
                    );
                    fwrite(
                        &raw mut CGlobals::Ngrid3 as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp,
                    );
                    'port_c_scope_18456: {
                        n1 = 0 as ::core::ffi::c_int;
                        while n1 < CGlobals::Ngrid1 {
                            'port_c_scope_18467: {
                                i = 0 as ::core::ffi::c_int;
                                'port_c_scope_18469: {
                                    n2 = 0 as ::core::ffi::c_int;
                                    while n2 < CGlobals::Ngrid2 {
                                        'port_c_scope_18487: {
                                            'port_c_scope_18488: {
                                                n3 = 0 as ::core::ffi::c_int;
                                                while n3 < CGlobals::Ngrid3 {
                                                    'port_c_scope_18492: {
                                                        x = n1 as ::core::ffi::c_double
                                                            * CGlobals::gtv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                            + n2 as ::core::ffi::c_double
                                                                * CGlobals::gtv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [1 as ::core::ffi::c_int
                                                                        as usize]
                                                            + n3 as ::core::ffi::c_double
                                                                * CGlobals::gtv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [1 as ::core::ffi::c_int
                                                                        as usize]
                                                            + CGlobals::Grid_Origin
                                                                [1 as ::core::ffi::c_int as usize];
                                                        y = n1 as ::core::ffi::c_double
                                                            * CGlobals::gtv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                            + n2 as ::core::ffi::c_double
                                                                * CGlobals::gtv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [2 as ::core::ffi::c_int
                                                                        as usize]
                                                            + n3 as ::core::ffi::c_double
                                                                * CGlobals::gtv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [2 as ::core::ffi::c_int
                                                                        as usize]
                                                            + CGlobals::Grid_Origin
                                                                [2 as ::core::ffi::c_int as usize];
                                                        z = n1 as ::core::ffi::c_double
                                                            * CGlobals::gtv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                            + n2 as ::core::ffi::c_double
                                                                * CGlobals::gtv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [3 as ::core::ffi::c_int
                                                                        as usize]
                                                            + n3 as ::core::ffi::c_double
                                                                * CGlobals::gtv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [3 as ::core::ffi::c_int
                                                                        as usize]
                                                            + CGlobals::Grid_Origin
                                                                [3 as ::core::ffi::c_int as usize];
                                                        *dlist.offset(i as isize) = BohrR * x;
                                                        i += 1;
                                                        *dlist.offset(i as isize) = BohrR * y;
                                                        i += 1;
                                                        *dlist.offset(i as isize) = BohrR * z;
                                                        i += 1;
                                                    }
                                                    n3 += 1;
                                                }
                                            }
                                        }
                                        n2 += 1;
                                    }
                                }
                                fwrite(
                                    dlist as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    i as size_t,
                                    fp,
                                );
                            }
                            n1 += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_18444: {
                    printf(
                        b"Failure of saving grids\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            free(dlist as *mut ::core::ffi::c_void);
        }
    }
}
unsafe extern "C" fn out_atomxyz() {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut filexyz: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".xyz\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_18830: {
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut filexyz as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut filexyz as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_18834: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(
                        fp,
                        b"%i \n\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::atomnum,
                    );
                    'port_c_scope_18845: {
                        k = 1 as ::core::ffi::c_int;
                        while k <= CGlobals::atomnum {
                            'port_c_scope_18856: {
                                i = *CGlobals::WhatSpecies.offset(k as isize);
                                j = *CGlobals::Spe_WhatAtom.offset(i as isize);
                                fprintf(
                                    fp,
                                    b"%s   %8.5f  %8.5f  %8.5f  %18.15f  %18.15f  %18.15f\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut *(&raw mut CGlobals::Atom_Symbol
                                        as *mut [::core::ffi::c_char; 4])
                                        .offset(j as isize)
                                        as *mut ::core::ffi::c_char,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(17 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(18 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(19 as ::core::ffi::c_int as isize),
                                );
                            }
                            k += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_18835: {
                    printf(
                        b"could not save the xyz file\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn out_atomxsf() {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut filexsf: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".coord.xsf\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_19045: {
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut filexsf as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut filexsf as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_19049: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(
                        fp,
                        b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b"PRIMCOORD 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"%4d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::atomnum,
                        1 as ::core::ffi::c_int,
                    );
                    'port_c_scope_19066: {
                        k = 1 as ::core::ffi::c_int;
                        while k <= CGlobals::atomnum {
                            'port_c_scope_19077: {
                                i = *CGlobals::WhatSpecies.offset(k as isize);
                                fprintf(
                                    fp,
                                    b"%4d  %8.5f  %8.5f  %8.5f  %8.5f  %8.5f  %8.5f\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    *CGlobals::Spe_WhatAtom.offset(i as isize),
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(24 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(25 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(26 as ::core::ffi::c_int as isize),
                                );
                            }
                            k += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_19050: {
                    printf(
                        b"failure of saving coord.xsf file\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn out_coordinates_bulk() {
    let mut n: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut tx: ::core::ffi::c_double = 0.;
    let mut ty: ::core::ffi::c_double = 0.;
    let mut tz: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".bulk.xyz\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_19392: {
            n = 1 as ::core::ffi::c_int;
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file1 as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_19397: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(
                        fp,
                        b"%d\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::atomnum
                            * (2 as ::core::ffi::c_int * n + 1 as ::core::ffi::c_int)
                            * (2 as ::core::ffi::c_int * n + 1 as ::core::ffi::c_int)
                            * (2 as ::core::ffi::c_int * n + 1 as ::core::ffi::c_int),
                    );
                    'port_c_scope_19407: {
                        i1 = -n;
                        while i1 <= n {
                            'port_c_scope_19418: {
                                'port_c_scope_19419: {
                                    i2 = -n;
                                    while i2 <= n {
                                        'port_c_scope_19423: {
                                            'port_c_scope_19424: {
                                                i3 = -n;
                                                while i3 <= n {
                                                    'port_c_scope_19428: {
                                                        tx = i1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                            + i2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [1 as ::core::ffi::c_int
                                                                        as usize]
                                                            + i3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [1 as ::core::ffi::c_int
                                                                        as usize];
                                                        ty = i1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                            + i2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [2 as ::core::ffi::c_int
                                                                        as usize]
                                                            + i3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [2 as ::core::ffi::c_int
                                                                        as usize];
                                                        tz = i1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                            + i2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [3 as ::core::ffi::c_int
                                                                        as usize]
                                                            + i3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [3 as ::core::ffi::c_int
                                                                        as usize];
                                                        'port_c_scope_19432: {
                                                            ct_AN = 1 as ::core::ffi::c_int;
                                                            while ct_AN <= CGlobals::atomnum {
                                                                'port_c_scope_19436: {
                                                                    i = *CGlobals::WhatSpecies
                                                                        .offset(ct_AN as isize);
                                                                    j = *CGlobals::Spe_WhatAtom
                                                                        .offset(i as isize);
                                                                    x = BohrR
                                                                        * (*(*CGlobals::Gxyz
                                                                            .offset(
                                                                                ct_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + tx);
                                                                    y = BohrR
                                                                        * (*(*CGlobals::Gxyz
                                                                            .offset(
                                                                                ct_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + ty);
                                                                    z = BohrR
                                                                        * (*(*CGlobals::Gxyz
                                                                            .offset(
                                                                                ct_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + tz);
                                                                    fprintf(
                                                                        fp,
                                                                        b"%s %8.5f %8.5f %8.5f\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        &raw mut *(&raw mut CGlobals::Atom_Symbol
                                                                            as *mut [::core::ffi::c_char; 4])
                                                                            .offset(j as isize) as *mut ::core::ffi::c_char,
                                                                        x,
                                                                        y,
                                                                        z,
                                                                    );
                                                                }
                                                                ct_AN += 1;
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
                            i1 += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_19398: {
                    printf(
                        b"Failure of saving atomic coordinates\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn out_Cluster_MO() {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut orbit: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut so: ::core::ffi::c_int = 0;
    let mut MO_Grid_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut MO_Grid: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MO_Grid_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    MO_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_19808: {
        so = 0 as ::core::ffi::c_int;
        while so <= CGlobals::SO_switch {
            'port_c_scope_20311: {
                'port_c_scope_20312: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_20316: {
                            'port_c_scope_20317: {
                                orbit = 0 as ::core::ffi::c_int;
                                while orbit < CGlobals::num_HOMOs {
                                    'port_c_scope_20321: {
                                        'port_c_scope_20322: {
                                            GN = 0 as ::core::ffi::c_int;
                                            while GN < CGlobals::TNumGrid {
                                                *MO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                                GN += 1;
                                            }
                                        }
                                        'port_c_scope_20323: {
                                            Mc_AN = 1 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_20502: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    NO0 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    if so == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_20508: {
                                                            'port_c_scope_20603: {
                                                                Nc = 0 as ::core::ffi::c_int;
                                                                while Nc
                                                                    < *CGlobals::GridN_Atom
                                                                        .offset(Gc_AN as isize)
                                                                {
                                                                    'port_c_scope_20607: {
                                                                        GN = *(*CGlobals::GridListAtom
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(Nc as isize);
                                                                        'port_c_scope_20609: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i < NO0 {
                                                                                'port_c_scope_20613: {
                                                                                    *MO_Grid_tmp.offset(GN as isize)
                                                                                        += (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(spin as isize))
                                                                                            .offset(orbit as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .r
                                                                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                                .offset(Nc as isize))
                                                                                                .offset(i as isize) as ::core::ffi::c_double;
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    Nc += 1;
                                                                }
                                                            }
                                                        }
                                                    } else if so == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_20511: {
                                                            'port_c_scope_20512: {
                                                                Nc = 0 as ::core::ffi::c_int;
                                                                while Nc
                                                                    < *CGlobals::GridN_Atom
                                                                        .offset(Gc_AN as isize)
                                                                {
                                                                    'port_c_scope_20516: {
                                                                        GN = *(*CGlobals::GridListAtom
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(Nc as isize);
                                                                        'port_c_scope_20518: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i < NO0 {
                                                                                'port_c_scope_20522: {
                                                                                    *MO_Grid_tmp.offset(GN as isize)
                                                                                        += (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(spin as isize))
                                                                                            .offset(orbit as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .i
                                                                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                                .offset(Nc as isize))
                                                                                                .offset(i as isize) as ::core::ffi::c_double;
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    Nc += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        MPI_Reduce(
                                            MO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            MO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            CGlobals::TNumGrid,
                                            MPI_DOUBLE,
                                            MPI_SUM,
                                            Host_ID,
                                            CGlobals::mpi_comm_level1,
                                        );
                                        if myid == Host_ID {
                                            'port_c_scope_20327: {
                                                if so == 0 as ::core::ffi::c_int {
                                                    sprintf(
                                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                                        b"%s%s.homo%i_%i_r%s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut CGlobals::filepath
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut CGlobals::filename
                                                            as *mut ::core::ffi::c_char,
                                                        spin,
                                                        orbit,
                                                        CUBE_EXTENSION.as_ptr(),
                                                    );
                                                } else if so == 1 as ::core::ffi::c_int {
                                                    sprintf(
                                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                                        b"%s%s.homo%i_%i_i%s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut CGlobals::filepath
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut CGlobals::filename
                                                            as *mut ::core::ffi::c_char,
                                                        spin,
                                                        orbit,
                                                        CUBE_EXTENSION.as_ptr(),
                                                    );
                                                }
                                                fp = fopen(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"wb\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp != NULL.cast() {
                                                    'port_c_scope_20331: {
                                                        setvbuf(
                                                            fp,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            _IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        Print_CubeTitle(
                                                            fp,
                                                            1 as ::core::ffi::c_int,
                                                            (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(spin as isize))
                                                            .offset(orbit as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r,
                                                        );
                                                        fwrite(
                                                            MO_Grid as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            (CGlobals::Ngrid1
                                                                * CGlobals::Ngrid2
                                                                * CGlobals::Ngrid3)
                                                                as size_t,
                                                            fp,
                                                        );
                                                        fclose(fp);
                                                    }
                                                } else {
                                                    'port_c_scope_20332: {
                                                        printf(
                                                            b"Failure of saving MOs\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    orbit += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            so += 1;
        }
    }
    'port_c_scope_19809: {
        so = 0 as ::core::ffi::c_int;
        while so <= CGlobals::SO_switch {
            'port_c_scope_19829: {
                'port_c_scope_19830: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_19834: {
                            'port_c_scope_19835: {
                                orbit = 0 as ::core::ffi::c_int;
                                while orbit < CGlobals::num_LUMOs {
                                    'port_c_scope_19839: {
                                        'port_c_scope_19840: {
                                            GN = 0 as ::core::ffi::c_int;
                                            while GN < CGlobals::TNumGrid {
                                                *MO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                                GN += 1;
                                            }
                                        }
                                        'port_c_scope_19841: {
                                            Mc_AN = 1 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_20034: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    NO0 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    if so == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_20040: {
                                                            'port_c_scope_20141: {
                                                                Nc = 0 as ::core::ffi::c_int;
                                                                while Nc
                                                                    < *CGlobals::GridN_Atom
                                                                        .offset(Gc_AN as isize)
                                                                {
                                                                    'port_c_scope_20145: {
                                                                        GN = *(*CGlobals::GridListAtom
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(Nc as isize);
                                                                        'port_c_scope_20147: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i < NO0 {
                                                                                'port_c_scope_20151: {
                                                                                    *MO_Grid_tmp.offset(GN as isize)
                                                                                        += (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(spin as isize))
                                                                                            .offset(orbit as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .r
                                                                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                                .offset(Nc as isize))
                                                                                                .offset(i as isize) as ::core::ffi::c_double;
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    Nc += 1;
                                                                }
                                                            }
                                                        }
                                                    } else if so == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_20043: {
                                                            'port_c_scope_20044: {
                                                                Nc = 0 as ::core::ffi::c_int;
                                                                while Nc
                                                                    < *CGlobals::GridN_Atom
                                                                        .offset(Gc_AN as isize)
                                                                {
                                                                    'port_c_scope_20048: {
                                                                        GN = *(*CGlobals::GridListAtom
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(Nc as isize);
                                                                        'port_c_scope_20050: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i < NO0 {
                                                                                'port_c_scope_20054: {
                                                                                    *MO_Grid_tmp.offset(GN as isize)
                                                                                        += (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(spin as isize))
                                                                                            .offset(orbit as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .i
                                                                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                                .offset(Nc as isize))
                                                                                                .offset(i as isize) as ::core::ffi::c_double;
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    Nc += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        MPI_Reduce(
                                            MO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            MO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            CGlobals::TNumGrid,
                                            MPI_DOUBLE,
                                            MPI_SUM,
                                            Host_ID,
                                            CGlobals::mpi_comm_level1,
                                        );
                                        if myid == Host_ID {
                                            'port_c_scope_19845: {
                                                if so == 0 as ::core::ffi::c_int {
                                                    sprintf(
                                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                                        b"%s%s.lumo%i_%i_r%s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut CGlobals::filepath
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut CGlobals::filename
                                                            as *mut ::core::ffi::c_char,
                                                        spin,
                                                        orbit,
                                                        CUBE_EXTENSION.as_ptr(),
                                                    );
                                                } else if so == 0 as ::core::ffi::c_int {
                                                    sprintf(
                                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                                        b"%s%s.lumo%i_%i_i%s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut CGlobals::filepath
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut CGlobals::filename
                                                            as *mut ::core::ffi::c_char,
                                                        spin,
                                                        orbit,
                                                        CUBE_EXTENSION.as_ptr(),
                                                    );
                                                }
                                                fp = fopen(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"wb\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp != NULL.cast() {
                                                    'port_c_scope_19849: {
                                                        setvbuf(
                                                            fp,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            _IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        Print_CubeTitle(
                                                            fp,
                                                            1 as ::core::ffi::c_int,
                                                            (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(spin as isize))
                                                            .offset(orbit as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r,
                                                        );
                                                        fwrite(
                                                            MO_Grid as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            (CGlobals::Ngrid1
                                                                * CGlobals::Ngrid2
                                                                * CGlobals::Ngrid3)
                                                                as size_t,
                                                            fp,
                                                        );
                                                        fclose(fp);
                                                    }
                                                } else {
                                                    'port_c_scope_19850: {
                                                        printf(
                                                            b"Failure of saving MOs\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    orbit += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            so += 1;
        }
    }
    free(MO_Grid as *mut ::core::ffi::c_void);
    free(MO_Grid_tmp as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn out_Cluster_NC_MO() {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut orbit: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut RMO_Grid_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IMO_Grid_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RMO_Grid: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IMO_Grid: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    RMO_Grid_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    IMO_Grid_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    RMO_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    IMO_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_20827: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= 1 as ::core::ffi::c_int {
            'port_c_scope_21391: {
                'port_c_scope_21392: {
                    orbit = 0 as ::core::ffi::c_int;
                    while orbit < CGlobals::num_HOMOs {
                        'port_c_scope_21396: {
                            'port_c_scope_21397: {
                                GN = 0 as ::core::ffi::c_int;
                                while GN < CGlobals::TNumGrid {
                                    'port_c_scope_21862: {
                                        *RMO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                        *IMO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                    }
                                    GN += 1;
                                }
                            }
                            'port_c_scope_21398: {
                                Mc_AN = 1 as ::core::ffi::c_int;
                                while Mc_AN <= CGlobals::Matomnum {
                                    'port_c_scope_21690: {
                                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                        'port_c_scope_21694: {
                                            Nc = 0 as ::core::ffi::c_int;
                                            while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_21698: {
                                                    GN = *(*CGlobals::GridListAtom
                                                        .offset(Mc_AN as isize))
                                                    .offset(Nc as isize);
                                                    'port_c_scope_21700: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < NO0 {
                                                            'port_c_scope_21704: {
                                                                *RMO_Grid_tmp
                                                                    .offset(GN as isize) +=
                                                                    (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(orbit as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .r * *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(Nc as isize))
                                                                    .offset(i as isize)
                                                                        as ::core::ffi::c_double;
                                                                *IMO_Grid_tmp
                                                                    .offset(GN as isize) +=
                                                                    (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(orbit as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .i * *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(Nc as isize))
                                                                    .offset(i as isize)
                                                                        as ::core::ffi::c_double;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                Nc += 1;
                                            }
                                        }
                                    }
                                    Mc_AN += 1;
                                }
                            }
                            MPI_Reduce(
                                RMO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *const ::core::ffi::c_void,
                                RMO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                CGlobals::TNumGrid,
                                MPI_DOUBLE,
                                MPI_SUM,
                                Host_ID,
                                CGlobals::mpi_comm_level1,
                            );
                            MPI_Reduce(
                                IMO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *const ::core::ffi::c_void,
                                IMO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                CGlobals::TNumGrid,
                                MPI_DOUBLE,
                                MPI_SUM,
                                Host_ID,
                                CGlobals::mpi_comm_level1,
                            );
                            if myid == Host_ID {
                                'port_c_scope_21403: {
                                    sprintf(
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                        b"%s%s.homo%i_%i_r%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                        spin,
                                        orbit,
                                        CUBE_EXTENSION.as_ptr(),
                                    );
                                    fp = fopen(
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if fp != NULL.cast() {
                                        'port_c_scope_21513: {
                                            setvbuf(
                                                fp,
                                                &raw mut buf as *mut ::core::ffi::c_char,
                                                _IOFBF,
                                                fp_bsize as size_t,
                                            );
                                            Print_CubeTitle(
                                                fp,
                                                1 as ::core::ffi::c_int,
                                                (*(*(*(*(*CGlobals::HOMOs_Coef
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(orbit as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .r,
                                            );
                                            fwrite(
                                                RMO_Grid as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                (CGlobals::Ngrid1
                                                    * CGlobals::Ngrid2
                                                    * CGlobals::Ngrid3)
                                                    as size_t,
                                                fp,
                                            );
                                            fclose(fp);
                                        }
                                    } else {
                                        'port_c_scope_21514: {
                                            printf(
                                                b"Failure of saving MOs\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                    sprintf(
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                        b"%s%s.homo%i_%i_i%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                        spin,
                                        orbit,
                                        CUBE_EXTENSION.as_ptr(),
                                    );
                                    fp = fopen(
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if fp != NULL.cast() {
                                        'port_c_scope_21409: {
                                            setvbuf(
                                                fp,
                                                &raw mut buf as *mut ::core::ffi::c_char,
                                                _IOFBF,
                                                fp_bsize as size_t,
                                            );
                                            Print_CubeTitle(
                                                fp,
                                                1 as ::core::ffi::c_int,
                                                (*(*(*(*(*CGlobals::HOMOs_Coef
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(orbit as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .r,
                                            );
                                            fwrite(
                                                IMO_Grid as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                (CGlobals::Ngrid1
                                                    * CGlobals::Ngrid2
                                                    * CGlobals::Ngrid3)
                                                    as size_t,
                                                fp,
                                            );
                                            fclose(fp);
                                        }
                                    } else {
                                        'port_c_scope_21410: {
                                            printf(
                                                b"Failure of saving MOs\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        orbit += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_20828: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= 1 as ::core::ffi::c_int {
            'port_c_scope_20864: {
                'port_c_scope_20865: {
                    orbit = 0 as ::core::ffi::c_int;
                    while orbit < CGlobals::num_HOMOs {
                        'port_c_scope_20869: {
                            'port_c_scope_20870: {
                                GN = 0 as ::core::ffi::c_int;
                                while GN < CGlobals::TNumGrid {
                                    'port_c_scope_21348: {
                                        *RMO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                        *IMO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                    }
                                    GN += 1;
                                }
                            }
                            'port_c_scope_20871: {
                                Mc_AN = 1 as ::core::ffi::c_int;
                                while Mc_AN <= CGlobals::Matomnum {
                                    'port_c_scope_21169: {
                                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                        'port_c_scope_21173: {
                                            Nc = 0 as ::core::ffi::c_int;
                                            while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_21177: {
                                                    GN = *(*CGlobals::GridListAtom
                                                        .offset(Mc_AN as isize))
                                                    .offset(Nc as isize);
                                                    'port_c_scope_21179: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < NO0 {
                                                            'port_c_scope_21183: {
                                                                *RMO_Grid_tmp
                                                                    .offset(GN as isize) +=
                                                                    (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(orbit as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .r * *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(Nc as isize))
                                                                    .offset(i as isize)
                                                                        as ::core::ffi::c_double;
                                                                *IMO_Grid_tmp
                                                                    .offset(GN as isize) +=
                                                                    (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(orbit as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .i * *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(Nc as isize))
                                                                    .offset(i as isize)
                                                                        as ::core::ffi::c_double;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                Nc += 1;
                                            }
                                        }
                                    }
                                    Mc_AN += 1;
                                }
                            }
                            MPI_Reduce(
                                RMO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *const ::core::ffi::c_void,
                                RMO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                CGlobals::TNumGrid,
                                MPI_DOUBLE,
                                MPI_SUM,
                                Host_ID,
                                CGlobals::mpi_comm_level1,
                            );
                            MPI_Reduce(
                                IMO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *const ::core::ffi::c_void,
                                IMO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                CGlobals::TNumGrid,
                                MPI_DOUBLE,
                                MPI_SUM,
                                Host_ID,
                                CGlobals::mpi_comm_level1,
                            );
                            if myid == Host_ID {
                                'port_c_scope_20876: {
                                    sprintf(
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                        b"%s%s.lumo%i_%i_r%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                        spin,
                                        orbit,
                                        CUBE_EXTENSION.as_ptr(),
                                    );
                                    fp = fopen(
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if fp != NULL.cast() {
                                        'port_c_scope_20991: {
                                            setvbuf(
                                                fp,
                                                &raw mut buf as *mut ::core::ffi::c_char,
                                                _IOFBF,
                                                fp_bsize as size_t,
                                            );
                                            Print_CubeTitle(
                                                fp,
                                                1 as ::core::ffi::c_int,
                                                (*(*(*(*(*CGlobals::LUMOs_Coef
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(orbit as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .r,
                                            );
                                            fwrite(
                                                RMO_Grid as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                (CGlobals::Ngrid1
                                                    * CGlobals::Ngrid2
                                                    * CGlobals::Ngrid3)
                                                    as size_t,
                                                fp,
                                            );
                                            fclose(fp);
                                        }
                                    } else {
                                        'port_c_scope_20992: {
                                            printf(
                                                b"Failure of saving MOs\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                    sprintf(
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                        b"%s%s.lumo%i_%i_i%s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                        spin,
                                        orbit,
                                        CUBE_EXTENSION.as_ptr(),
                                    );
                                    fp = fopen(
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if fp != NULL.cast() {
                                        'port_c_scope_20882: {
                                            setvbuf(
                                                fp,
                                                &raw mut buf as *mut ::core::ffi::c_char,
                                                _IOFBF,
                                                fp_bsize as size_t,
                                            );
                                            Print_CubeTitle(
                                                fp,
                                                1 as ::core::ffi::c_int,
                                                (*(*(*(*(*CGlobals::LUMOs_Coef
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(orbit as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .r,
                                            );
                                            fwrite(
                                                IMO_Grid as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                (CGlobals::Ngrid1
                                                    * CGlobals::Ngrid2
                                                    * CGlobals::Ngrid3)
                                                    as size_t,
                                                fp,
                                            );
                                            fclose(fp);
                                        }
                                    } else {
                                        'port_c_scope_20883: {
                                            printf(
                                                b"Failure of saving MOs\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        orbit += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(RMO_Grid_tmp as *mut ::core::ffi::c_void);
    free(IMO_Grid_tmp as *mut ::core::ffi::c_void);
    free(RMO_Grid as *mut ::core::ffi::c_void);
    free(IMO_Grid as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn out_Bulk_MO() {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut RnG: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut orbit: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut ReCoef: ::core::ffi::c_double = 0.;
    let mut ImCoef: ::core::ffi::c_double = 0.;
    let mut RMO_Grid: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IMO_Grid: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RMO_Grid_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IMO_Grid_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    RMO_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    IMO_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    RMO_Grid_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    IMO_Grid_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spinmax = 0 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        spinmax = 1 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        spinmax = 1 as ::core::ffi::c_int;
    }
    'port_c_scope_21988: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < CGlobals::MO_Nkpoint {
            'port_c_scope_22810: {
                k1 = *(*CGlobals::MO_kpoint.offset(kloop as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                k2 = *(*CGlobals::MO_kpoint.offset(kloop as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                k3 = *(*CGlobals::MO_kpoint.offset(kloop as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
                'port_c_scope_22814: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= spinmax {
                        'port_c_scope_22818: {
                            'port_c_scope_22819: {
                                orbit = 0 as ::core::ffi::c_int;
                                while orbit < *CGlobals::Bulk_Num_HOMOs.offset(kloop as isize) {
                                    'port_c_scope_22823: {
                                        'port_c_scope_22824: {
                                            GN = 0 as ::core::ffi::c_int;
                                            while GN < CGlobals::TNumGrid {
                                                'port_c_scope_23472: {
                                                    *RMO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                                    *IMO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                                }
                                                GN += 1;
                                            }
                                        }
                                        'port_c_scope_22825: {
                                            Mc_AN = 1 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_23129: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    NO0 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_23133: {
                                                        Nc = 0 as ::core::ffi::c_int;
                                                        while Nc
                                                            < *CGlobals::GridN_Atom
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_23137: {
                                                                GN = *(*CGlobals::GridListAtom
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc as isize);
                                                                Rn = *(*CGlobals::CellListAtom
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc as isize);
                                                                l1 = -*(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                l2 = -*(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                l3 = -*(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                kRn = k1
                                                                    * l1 as ::core::ffi::c_double
                                                                    + k2 * l2
                                                                        as ::core::ffi::c_double
                                                                    + k3 * l3
                                                                        as ::core::ffi::c_double;
                                                                si = sin(2.0f64 * PI * kRn);
                                                                co = cos(2.0f64 * PI * kRn);
                                                                'port_c_scope_23146: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < NO0 {
                                                                        'port_c_scope_23150: {
                                                                            ReCoef = co
                                                                                * (*(*(*(*(*CGlobals::HOMOs_Coef.offset(kloop as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(orbit as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .r
                                                                                - si
                                                                                    * (*(*(*(*(*CGlobals::HOMOs_Coef.offset(kloop as isize))
                                                                                        .offset(spin as isize))
                                                                                        .offset(orbit as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .i;
                                                                            ImCoef = co
                                                                                * (*(*(*(*(*CGlobals::HOMOs_Coef.offset(kloop as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(orbit as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .i
                                                                                + si
                                                                                    * (*(*(*(*(*CGlobals::HOMOs_Coef.offset(kloop as isize))
                                                                                        .offset(spin as isize))
                                                                                        .offset(orbit as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .r;
                                                                            *RMO_Grid_tmp.offset(GN as isize)
                                                                                += ReCoef
                                                                                    * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                        .offset(Nc as isize))
                                                                                        .offset(i as isize) as ::core::ffi::c_double;
                                                                            *IMO_Grid_tmp.offset(GN as isize)
                                                                                += ImCoef
                                                                                    * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                        .offset(Nc as isize))
                                                                                        .offset(i as isize) as ::core::ffi::c_double;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            Nc += 1;
                                                        }
                                                    }
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        MPI_Reduce(
                                            RMO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            RMO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            CGlobals::TNumGrid,
                                            MPI_DOUBLE,
                                            MPI_SUM,
                                            Host_ID,
                                            CGlobals::mpi_comm_level1,
                                        );
                                        MPI_Reduce(
                                            IMO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            IMO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            CGlobals::TNumGrid,
                                            MPI_DOUBLE,
                                            MPI_SUM,
                                            Host_ID,
                                            CGlobals::mpi_comm_level1,
                                        );
                                        if myid == Host_ID {
                                            'port_c_scope_22836: {
                                                sprintf(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"%s%s.homo%i_%i_%i_r%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut CGlobals::filepath
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut CGlobals::filename
                                                        as *mut ::core::ffi::c_char,
                                                    kloop,
                                                    spin,
                                                    orbit,
                                                    CUBE_EXTENSION.as_ptr(),
                                                );
                                                fp = fopen(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"wb\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp != NULL.cast() {
                                                    'port_c_scope_22949: {
                                                        setvbuf(
                                                            fp,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            _IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        Print_CubeTitle(
                                                            fp,
                                                            1 as ::core::ffi::c_int,
                                                            (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                .offset(kloop as isize))
                                                            .offset(spin as isize))
                                                            .offset(orbit as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r,
                                                        );
                                                        fwrite(
                                                            RMO_Grid as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            (CGlobals::Ngrid1
                                                                * CGlobals::Ngrid2
                                                                * CGlobals::Ngrid3)
                                                                as size_t,
                                                            fp,
                                                        );
                                                        fclose(fp);
                                                    }
                                                } else {
                                                    'port_c_scope_22950: {
                                                        printf(
                                                            b"Failure of saving MOs\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                                sprintf(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"%s%s.homo%i_%i_%i_i%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut CGlobals::filepath
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut CGlobals::filename
                                                        as *mut ::core::ffi::c_char,
                                                    kloop,
                                                    spin,
                                                    orbit,
                                                    CUBE_EXTENSION.as_ptr(),
                                                );
                                                fp = fopen(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"wb\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp != NULL.cast() {
                                                    'port_c_scope_22842: {
                                                        setvbuf(
                                                            fp,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            _IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        Print_CubeTitle(
                                                            fp,
                                                            1 as ::core::ffi::c_int,
                                                            (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                .offset(kloop as isize))
                                                            .offset(spin as isize))
                                                            .offset(orbit as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r,
                                                        );
                                                        fwrite(
                                                            IMO_Grid as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            (CGlobals::Ngrid1
                                                                * CGlobals::Ngrid2
                                                                * CGlobals::Ngrid3)
                                                                as size_t,
                                                            fp,
                                                        );
                                                        fclose(fp);
                                                    }
                                                } else {
                                                    'port_c_scope_22843: {
                                                        printf(
                                                            b"Failure of saving MOs\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                        MPI_Barrier(CGlobals::mpi_comm_level1);
                                    }
                                    orbit += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            kloop += 1;
        }
    }
    'port_c_scope_21989: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < CGlobals::MO_Nkpoint {
            'port_c_scope_22025: {
                k1 = *(*CGlobals::MO_kpoint.offset(kloop as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                k2 = *(*CGlobals::MO_kpoint.offset(kloop as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                k3 = *(*CGlobals::MO_kpoint.offset(kloop as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
                'port_c_scope_22029: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= spinmax {
                        'port_c_scope_22033: {
                            'port_c_scope_22034: {
                                orbit = 0 as ::core::ffi::c_int;
                                while orbit < *CGlobals::Bulk_Num_LUMOs.offset(kloop as isize) {
                                    'port_c_scope_22038: {
                                        'port_c_scope_22039: {
                                            GN = 0 as ::core::ffi::c_int;
                                            while GN < CGlobals::TNumGrid {
                                                'port_c_scope_22720: {
                                                    *RMO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                                    *IMO_Grid_tmp.offset(GN as isize) = 0.0f64;
                                                }
                                                GN += 1;
                                            }
                                        }
                                        'port_c_scope_22040: {
                                            Mc_AN = 1 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_22357: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    NO0 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_22361: {
                                                        Nc = 0 as ::core::ffi::c_int;
                                                        while Nc
                                                            < *CGlobals::GridN_Atom
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_22365: {
                                                                GN = *(*CGlobals::GridListAtom
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc as isize);
                                                                Rn = *(*CGlobals::CellListAtom
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc as isize);
                                                                l1 = -*(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                l2 = -*(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                l3 = -*(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                kRn = k1
                                                                    * l1 as ::core::ffi::c_double
                                                                    + k2 * l2
                                                                        as ::core::ffi::c_double
                                                                    + k3 * l3
                                                                        as ::core::ffi::c_double;
                                                                si = sin(2.0f64 * PI * kRn);
                                                                co = cos(2.0f64 * PI * kRn);
                                                                'port_c_scope_22374: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < NO0 {
                                                                        'port_c_scope_22378: {
                                                                            ReCoef = co
                                                                                * (*(*(*(*(*CGlobals::LUMOs_Coef.offset(kloop as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(orbit as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .r
                                                                                - si
                                                                                    * (*(*(*(*(*CGlobals::LUMOs_Coef.offset(kloop as isize))
                                                                                        .offset(spin as isize))
                                                                                        .offset(orbit as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .i;
                                                                            ImCoef = co
                                                                                * (*(*(*(*(*CGlobals::LUMOs_Coef.offset(kloop as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(orbit as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .i
                                                                                + si
                                                                                    * (*(*(*(*(*CGlobals::LUMOs_Coef.offset(kloop as isize))
                                                                                        .offset(spin as isize))
                                                                                        .offset(orbit as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .r;
                                                                            *RMO_Grid_tmp.offset(GN as isize)
                                                                                += ReCoef
                                                                                    * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                        .offset(Nc as isize))
                                                                                        .offset(i as isize) as ::core::ffi::c_double;
                                                                            *IMO_Grid_tmp.offset(GN as isize)
                                                                                += ImCoef
                                                                                    * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                        .offset(Nc as isize))
                                                                                        .offset(i as isize) as ::core::ffi::c_double;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            Nc += 1;
                                                        }
                                                    }
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        MPI_Reduce(
                                            RMO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            RMO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            CGlobals::TNumGrid,
                                            MPI_DOUBLE,
                                            MPI_SUM,
                                            Host_ID,
                                            CGlobals::mpi_comm_level1,
                                        );
                                        MPI_Reduce(
                                            IMO_Grid_tmp.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            IMO_Grid.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            CGlobals::TNumGrid,
                                            MPI_DOUBLE,
                                            MPI_SUM,
                                            Host_ID,
                                            CGlobals::mpi_comm_level1,
                                        );
                                        if myid == Host_ID {
                                            'port_c_scope_22051: {
                                                sprintf(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"%s%s.lumo%i_%i_%i_r%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut CGlobals::filepath
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut CGlobals::filename
                                                        as *mut ::core::ffi::c_char,
                                                    kloop,
                                                    spin,
                                                    orbit,
                                                    CUBE_EXTENSION.as_ptr(),
                                                );
                                                fp = fopen(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"wb\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp != NULL.cast() {
                                                    'port_c_scope_22170: {
                                                        setvbuf(
                                                            fp,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            _IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        Print_CubeTitle(
                                                            fp,
                                                            1 as ::core::ffi::c_int,
                                                            (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                .offset(kloop as isize))
                                                            .offset(spin as isize))
                                                            .offset(orbit as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r,
                                                        );
                                                        fwrite(
                                                            RMO_Grid as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            (CGlobals::Ngrid1
                                                                * CGlobals::Ngrid2
                                                                * CGlobals::Ngrid3)
                                                                as size_t,
                                                            fp,
                                                        );
                                                        fclose(fp);
                                                    }
                                                } else {
                                                    'port_c_scope_22171: {
                                                        printf(
                                                            b"Failure of saving MOs\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fclose(fp);
                                                    }
                                                }
                                                sprintf(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"%s%s.lumo%i_%i_%i_i%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut CGlobals::filepath
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut CGlobals::filename
                                                        as *mut ::core::ffi::c_char,
                                                    kloop,
                                                    spin,
                                                    orbit,
                                                    CUBE_EXTENSION.as_ptr(),
                                                );
                                                fp = fopen(
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                    b"wb\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp != NULL.cast() {
                                                    'port_c_scope_22057: {
                                                        setvbuf(
                                                            fp,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            _IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        Print_CubeTitle(
                                                            fp,
                                                            1 as ::core::ffi::c_int,
                                                            (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                .offset(kloop as isize))
                                                            .offset(spin as isize))
                                                            .offset(orbit as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r,
                                                        );
                                                        fwrite(
                                                            IMO_Grid as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            (CGlobals::Ngrid1
                                                                * CGlobals::Ngrid2
                                                                * CGlobals::Ngrid3)
                                                                as size_t,
                                                            fp,
                                                        );
                                                        fclose(fp);
                                                    }
                                                } else {
                                                    'port_c_scope_22058: {
                                                        printf(
                                                            b"Failure of saving MOs\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                        MPI_Barrier(CGlobals::mpi_comm_level1);
                                    }
                                    orbit += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            kloop += 1;
        }
    }
    free(RMO_Grid as *mut ::core::ffi::c_void);
    free(IMO_Grid as *mut ::core::ffi::c_void);
    free(RMO_Grid_tmp as *mut ::core::ffi::c_void);
    free(IMO_Grid_tmp as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Print_CubeTitle(
    mut fp: *mut FILE,
    mut EigenValue_flag: ::core::ffi::c_int,
    mut EigenValue: ::core::ffi::c_double,
) {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut clist: [::core::ffi::c_char; 300] = [0; 300];
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    if EigenValue_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_16702: {
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b" SYS1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fwrite(
                &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                200 as size_t,
                fp,
            );
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b" SYS1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fwrite(
                &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                200 as size_t,
                fp,
            );
        }
    } else {
        'port_c_scope_16703: {
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b" Absolute eigenvalue=%10.7f (Hartree)  Relative eigenvalue=%10.7f (Hartree)\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                EigenValue,
                EigenValue - CGlobals::ChemP,
            );
            fwrite(
                &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                200 as size_t,
                fp,
            );
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b" Chemical Potential=%10.7f (Hartree)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::ChemP,
            );
            fwrite(
                &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                200 as size_t,
                fp,
            );
        }
    }
    fwrite(
        &raw mut CGlobals::atomnum as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fwrite(
        (&raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    fwrite(
        &raw mut CGlobals::Ngrid1 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fwrite(
        (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    fwrite(
        &raw mut CGlobals::Ngrid2 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fwrite(
        (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    fwrite(
        &raw mut CGlobals::Ngrid3 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fwrite(
        (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    dlist = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t)
            .wrapping_mul(5 as size_t),
    ) as *mut ::core::ffi::c_double;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_16423: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_16450: {
                spe = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                *dlist.offset(n as isize) =
                    *CGlobals::Spe_WhatAtom.offset(spe as isize) as ::core::ffi::c_double;
                n += 1;
                *dlist.offset(n as isize) = *CGlobals::Spe_Core_Charge.offset(spe as isize)
                    - *CGlobals::InitN_USpin.offset(ct_AN as isize)
                    - *CGlobals::InitN_DSpin.offset(ct_AN as isize);
                n += 1;
                *dlist.offset(n as isize) = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                n += 1;
                *dlist.offset(n as isize) = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                n += 1;
                *dlist.offset(n as isize) = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
                n += 1;
            }
            ct_AN += 1;
        }
    }
    fwrite(
        dlist as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        (CGlobals::atomnum * 5 as ::core::ffi::c_int) as size_t,
        fp,
    );
    free(dlist as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Print_CubeData(
    mut fp: *mut FILE,
    mut fext: *mut ::core::ffi::c_char,
    mut data0: *mut ::core::ffi::c_double,
    mut data1: *mut ::core::ffi::c_double,
    mut op: *mut ::core::ffi::c_char,
) {
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut cmd: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    let mut fd: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut operate: [::core::ffi::c_char; 300] = [0; 300];
    let mut operate1: [::core::ffi::c_char; 300] = [0; 300];
    let mut operate2: [::core::ffi::c_char; 300] = [0; 300];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    if op == NULL.cast() {
        'port_c_scope_16176: {
            fwrite(
                data0 as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                CGlobals::My_NumGridB_AB as size_t,
                fp,
            );
        }
    } else if strcmp(op, b"add\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_16179: {
            'port_c_scope_16270: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_16313: {
                        *data0.offset(BN_AB as isize) += *data1.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
            fwrite(
                data0 as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                CGlobals::My_NumGridB_AB as size_t,
                fp,
            );
            'port_c_scope_16272: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_16276: {
                        *data0.offset(BN_AB as isize) -= *data1.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
        }
    } else if strcmp(op, b"diff\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_16182: {
            'port_c_scope_16194: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_16238: {
                        *data0.offset(BN_AB as isize) -= *data1.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
            fwrite(
                data0 as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                CGlobals::My_NumGridB_AB as size_t,
                fp,
            );
            'port_c_scope_16196: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_16200: {
                        *data0.offset(BN_AB as isize) += *data1.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
        }
    } else {
        'port_c_scope_16183: {
            printf(
                b"Print_CubeData: op=%s not supported\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                op,
            );
            return;
        }
    }
    fd = fileno(fp);
    fsync(fd);
    fclose(fp);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID {
        'port_c_scope_15858: {
            po = 0 as ::core::ffi::c_int;
            num = 0 as ::core::ffi::c_int;
            loop {
                'port_c_scope_16066: {
                    'port_c_scope_16078: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs {
                            'port_c_scope_16085: {
                                sprintf(
                                    &raw mut operate2 as *mut ::core::ffi::c_char,
                                    b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    fext,
                                    digit,
                                    ID,
                                );
                                fp2 = fopen(
                                    &raw mut operate2 as *mut ::core::ffi::c_char,
                                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                if fp2 == NULL.cast() {
                                    po = 1 as ::core::ffi::c_int;
                                } else {
                                    fclose(fp2);
                                }
                            }
                            ID += 1;
                        }
                    }
                    num += 1;
                }
                if !(po == 1 as ::core::ffi::c_int && num < 100000 as ::core::ffi::c_int) {
                    break;
                }
            }
            sprintf(
                &raw mut operate1 as *mut ::core::ffi::c_char,
                b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                fext,
            );
            fp1 = fopen(
                &raw mut operate1 as *mut ::core::ffi::c_char,
                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp1 != NULL.cast() {
                'port_c_scope_16023: {
                    fclose(fp1);
                    remove(&raw mut operate1 as *mut ::core::ffi::c_char);
                }
            }
            'port_c_scope_15865: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_15891: {
                        sprintf(
                            &raw mut operate1 as *mut ::core::ffi::c_char,
                            b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            fext,
                        );
                        fp1 = fopen(
                            &raw mut operate1 as *mut ::core::ffi::c_char,
                            b"ab\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fseek(fp1, 0 as ::core::ffi::c_long, SEEK_END);
                        sprintf(
                            &raw mut operate2 as *mut ::core::ffi::c_char,
                            b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            fext,
                            digit,
                            ID,
                        );
                        fp2 = fopen(
                            &raw mut operate2 as *mut ::core::ffi::c_char,
                            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if fp2 != NULL.cast() {
                            'port_c_scope_15906: {
                                'port_c_scope_15907: {
                                    c = getc(fp2);
                                    while c != EOF {
                                        putc(c, fp1);
                                        c = getc(fp2);
                                    }
                                }
                                fclose(fp2);
                            }
                        }
                        fclose(fp1);
                    }
                    ID += 1;
                }
            }
            sprintf(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"rm %s%s%s_*\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                fext,
            );
            system(&raw mut operate as *mut ::core::ffi::c_char);
        }
    }
}
unsafe extern "C" fn Print_VectorData(
    mut fp: *mut FILE,
    mut fext: *mut ::core::ffi::c_char,
    mut data0: *mut ::core::ffi::c_double,
    mut data1: *mut ::core::ffi::c_double,
    mut data2: *mut ::core::ffi::c_double,
    mut data3: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut GridNum: ::core::ffi::c_int = 0;
    let mut GN_AB: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut interval: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut vx: ::core::ffi::c_double = 0.;
    let mut vy: ::core::ffi::c_double = 0.;
    let mut vz: ::core::ffi::c_double = 0.;
    let mut sden: ::core::ffi::c_double = 0.;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut tv0: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut operate: [::core::ffi::c_char; 300] = [0; 300];
    let mut operate1: [::core::ffi::c_char; 300] = [0; 300];
    let mut operate2: [::core::ffi::c_char; 300] = [0; 300];
    let mut clist: [::core::ffi::c_char; 300] = [0; 300];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    interval = 4 as ::core::ffi::c_int;
    if myid == Host_ID {
        'port_c_scope_15353: {
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fwrite(
                &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                200 as size_t,
                fp,
            );
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fwrite(
                &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                200 as size_t,
                fp,
            );
            'port_c_scope_15358: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_15628: {
                        'port_c_scope_15629: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_15633: {
                                    tv0[i as usize][j as usize] =
                                        BohrR * CGlobals::tv[i as usize][j as usize];
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fwrite(
                (&raw mut *(&raw mut tv0 as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                3 as size_t,
                fp,
            );
            fwrite(
                (&raw mut *(&raw mut tv0 as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                3 as size_t,
                fp,
            );
            fwrite(
                (&raw mut *(&raw mut tv0 as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                3 as size_t,
                fp,
            );
            GridNum = 0 as ::core::ffi::c_int;
            'port_c_scope_15363: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_15508: {
                        'port_c_scope_15509: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_15513: {
                                    'port_c_scope_15514: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < CGlobals::Ngrid3 {
                                            'port_c_scope_15518: {
                                                if n1 % interval == 0 as ::core::ffi::c_int
                                                    && n2 % interval == 0 as ::core::ffi::c_int
                                                    && n3 % interval == 0 as ::core::ffi::c_int
                                                {
                                                    GridNum += 1;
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
            fwrite(
                &raw mut CGlobals::atomnum as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            fwrite(
                &raw mut GridNum as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            'port_c_scope_15366: {
                k = 1 as ::core::ffi::c_int;
                while k <= CGlobals::atomnum {
                    'port_c_scope_15370: {
                        i = *CGlobals::WhatSpecies.offset(k as isize);
                        j = *CGlobals::Spe_WhatAtom.offset(i as isize);
                        fwrite(
                            &raw mut *(&raw mut CGlobals::Atom_Symbol
                                as *mut [::core::ffi::c_char; 4])
                                .offset(j as isize)
                                as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            4 as size_t,
                            fp,
                        );
                        Cxyz[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                            .offset(k as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                            * BohrR;
                        Cxyz[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                            .offset(k as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                            * BohrR;
                        Cxyz[3 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                            .offset(k as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                            * BohrR;
                        fwrite(
                            (&raw mut Cxyz as *mut ::core::ffi::c_double)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            3 as size_t,
                            fp,
                        );
                    }
                    k += 1;
                }
            }
        }
    }
    dlist = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_NumGridB_AB as size_t)
            .wrapping_mul(6 as size_t),
    ) as *mut ::core::ffi::c_double;
    N2D = CGlobals::Ngrid1 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid3;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_14728: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_14988: {
                GN_AB = BN_AB + GNs;
                n1 = GN_AB / (CGlobals::Ngrid2 * CGlobals::Ngrid3);
                n2 = (GN_AB - n1 * (CGlobals::Ngrid2 * CGlobals::Ngrid3)) / CGlobals::Ngrid3;
                n3 = GN_AB - n1 * (CGlobals::Ngrid2 * CGlobals::Ngrid3) - n2 * CGlobals::Ngrid3;
                if n1 % interval == 0 as ::core::ffi::c_int
                    && n2 % interval == 0 as ::core::ffi::c_int
                    && n3 % interval == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_14995: {
                        GN = n1 * CGlobals::Ngrid2 * CGlobals::Ngrid3 + n2 * CGlobals::Ngrid3 + n3;
                        Get_Grid_XYZ(GN, &raw mut Cxyz as *mut ::core::ffi::c_double);
                        x = BohrR * Cxyz[1 as ::core::ffi::c_int as usize];
                        y = BohrR * Cxyz[2 as ::core::ffi::c_int as usize];
                        z = BohrR * Cxyz[3 as ::core::ffi::c_int as usize];
                        sden = *data0.offset(BN_AB as isize) - *data1.offset(BN_AB as isize);
                        theta = *data2.offset(BN_AB as isize);
                        phi = *data3.offset(BN_AB as isize);
                        vx = sden * sin(theta) * cos(phi);
                        vy = sden * sin(theta) * sin(phi);
                        vz = sden * cos(theta);
                        *dlist.offset(n as isize) = x;
                        *dlist.offset((n + 1 as ::core::ffi::c_int) as isize) = y;
                        *dlist.offset((n + 2 as ::core::ffi::c_int) as isize) = z;
                        *dlist.offset((n + 3 as ::core::ffi::c_int) as isize) = vx;
                        *dlist.offset((n + 4 as ::core::ffi::c_int) as isize) = vy;
                        *dlist.offset((n + 5 as ::core::ffi::c_int) as isize) = vz;
                        n += 6 as ::core::ffi::c_int;
                    }
                }
            }
            BN_AB += 1;
        }
    }
    fwrite(
        dlist as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        n as size_t,
        fp,
    );
    free(dlist as *mut ::core::ffi::c_void);
    fclose(fp);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID {
        'port_c_scope_14735: {
            sprintf(
                &raw mut operate1 as *mut ::core::ffi::c_char,
                b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                fext,
            );
            fp1 = fopen(
                &raw mut operate1 as *mut ::core::ffi::c_char,
                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp1 != NULL.cast() {
                'port_c_scope_14905: {
                    fclose(fp1);
                    remove(&raw mut operate1 as *mut ::core::ffi::c_char);
                }
            }
            'port_c_scope_14739: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_14768: {
                        sprintf(
                            &raw mut operate1 as *mut ::core::ffi::c_char,
                            b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            fext,
                        );
                        fp1 = fopen(
                            &raw mut operate1 as *mut ::core::ffi::c_char,
                            b"ab\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fseek(fp1, 0 as ::core::ffi::c_long, SEEK_END);
                        sprintf(
                            &raw mut operate2 as *mut ::core::ffi::c_char,
                            b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            fext,
                            digit,
                            ID,
                        );
                        fp2 = fopen(
                            &raw mut operate2 as *mut ::core::ffi::c_char,
                            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if fp2 != NULL.cast() {
                            'port_c_scope_14783: {
                                'port_c_scope_14784: {
                                    c = getc(fp2);
                                    while c != EOF {
                                        putc(c, fp1);
                                        c = getc(fp2);
                                    }
                                }
                                fclose(fp2);
                            }
                        }
                        fclose(fp1);
                    }
                    ID += 1;
                }
            }
            sprintf(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"rm %s%s%s_*\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                fext,
            );
            system(&raw mut operate as *mut ::core::ffi::c_char);
        }
    }
}
unsafe extern "C" fn out_OrbOpt(mut inputfile: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut natom: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut pmax: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut al1: ::core::ffi::c_int = 0;
    let mut al0: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut Max0: ::core::ffi::c_double = 0.;
    let mut tmp_coes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".oopt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut DirPAO: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut ExtPAO: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".pao\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut FN_PAO: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut EndLine: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b"<pseudo.atomic.orbitals.L=0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fname2: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut command0: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut Tmp_Vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Tmp_CntCoes: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_index2: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut sp0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    sprintf(
        &raw mut DirPAO as *mut ::core::ffi::c_char,
        b"%s/PAO/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DFT_DATA_PATH as *mut ::core::ffi::c_char,
    );
    buf = malloc(fp_bsize as size_t) as *mut ::core::ffi::c_char;
    Tmp_Vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    fnjoint(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file1 as *mut ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut file1 as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_25313: {
            setvbuf(fp, buf, _IOFBF, fp_bsize as size_t);
            Tmp_CntCoes = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            tmp_index2 = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_25325: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int
                {
                    'port_c_scope_26734: {
                        let fresh0 = &raw mut *tmp_index2.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_26736: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                                'port_c_scope_26740: {
                                    let fresh1 = &raw mut *(*tmp_index2.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(
                                                (2 as ::core::ffi::c_int
                                                    * (CGlobals::List_YOUSO
                                                        [25 as ::core::ffi::c_int as usize]
                                                        + 1 as ::core::ffi::c_int)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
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
            'port_c_scope_25326: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_25934: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        al = -(1 as ::core::ffi::c_int);
                        'port_c_scope_25938: {
                            L0 = 0 as ::core::ffi::c_int;
                            while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                'port_c_scope_26634: {
                                    'port_c_scope_26635: {
                                        Mul0 = 0 as ::core::ffi::c_int;
                                        while Mul0
                                            < *(*CGlobals::Spe_Num_CBasis.offset(wan as isize))
                                                .offset(L0 as isize)
                                        {
                                            'port_c_scope_26639: {
                                                'port_c_scope_26640: {
                                                    M0 = 0 as ::core::ffi::c_int;
                                                    while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                        'port_c_scope_26644: {
                                                            al += 1;
                                                            *(*(*tmp_index2.offset(L0 as isize))
                                                                .offset(Mul0 as isize))
                                                            .offset(M0 as isize) = al;
                                                        }
                                                        M0 += 1;
                                                    }
                                                }
                                            }
                                            Mul0 += 1;
                                        }
                                    }
                                }
                                L0 += 1;
                            }
                        }
                        'port_c_scope_25939: {
                            L0 = 0 as ::core::ffi::c_int;
                            while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                'port_c_scope_25943: {
                                    'port_c_scope_25944: {
                                        M0 = 0 as ::core::ffi::c_int;
                                        while M0 <= 2 as ::core::ffi::c_int * L0 {
                                            'port_c_scope_25948: {
                                                'port_c_scope_25949: {
                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                    while Mul0
                                                        < *(*CGlobals::Spe_Num_CBasis
                                                            .offset(wan as isize))
                                                        .offset(L0 as isize)
                                                    {
                                                        'port_c_scope_26440: {
                                                            al0 = *(*(*tmp_index2
                                                                .offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                            .offset(M0 as isize);
                                                            'port_c_scope_26442: {
                                                                Mul1 = 0 as ::core::ffi::c_int;
                                                                while Mul1
                                                                    < *(*CGlobals::Spe_Num_CBasis
                                                                        .offset(wan as isize))
                                                                    .offset(L0 as isize)
                                                                {
                                                                    'port_c_scope_26446: {
                                                                        al1 = *(*(*tmp_index2
                                                                            .offset(L0 as isize))
                                                                        .offset(Mul1 as isize))
                                                                        .offset(M0 as isize);
                                                                        if Mul1 != Mul0 {
                                                                            'port_c_scope_26450: {
                                                                                tmp0 = *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                                                    .offset(al0 as isize))
                                                                                    .offset(Mul0 as isize);
                                                                                tmp1 = *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                                                    .offset(al1 as isize))
                                                                                    .offset(Mul0 as isize);
                                                                                'port_c_scope_26453: {
                                                                                    p = 0 as ::core::ffi::c_int;
                                                                                    while p
                                                                                        < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                            .offset(al0 as isize)
                                                                                    {
                                                                                        'port_c_scope_26457: {
                                                                                            *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al1 as isize))
                                                                                                .offset(p as isize)
                                                                                                -= *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                                                                    .offset(al0 as isize))
                                                                                                    .offset(p as isize) / tmp0 * tmp1;
                                                                                        }
                                                                                        p += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    Mul1 += 1;
                                                                }
                                                            }
                                                        }
                                                        Mul0 += 1;
                                                    }
                                                }
                                                'port_c_scope_25950: {
                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                    while Mul0
                                                        < *(*CGlobals::Spe_Num_CBasis
                                                            .offset(wan as isize))
                                                        .offset(L0 as isize)
                                                    {
                                                        'port_c_scope_25954: {
                                                            al0 = *(*(*tmp_index2
                                                                .offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                            .offset(M0 as isize);
                                                            'port_c_scope_25956: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al0 as isize)
                                                                {
                                                                    'port_c_scope_26380: {
                                                                        *Tmp_CntCoes
                                                                            .offset(p as isize) =
                                                                            0.0f64;
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                            'port_c_scope_25957: {
                                                                Mul1 = 0 as ::core::ffi::c_int;
                                                                while Mul1 < Mul0 {
                                                                    'port_c_scope_26237: {
                                                                        al1 = *(*(*tmp_index2
                                                                            .offset(L0 as isize))
                                                                        .offset(Mul1 as isize))
                                                                        .offset(M0 as isize);
                                                                        sum = 0.0f64;
                                                                        'port_c_scope_26240: {
                                                                            p = 0 as ::core::ffi::c_int;
                                                                            while p
                                                                                < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                    .offset(al0 as isize)
                                                                            {
                                                                                'port_c_scope_26297: {
                                                                                    sum = sum
                                                                                        + *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al0 as isize))
                                                                                            .offset(p as isize)
                                                                                            * *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al1 as isize))
                                                                                                .offset(p as isize);
                                                                                }
                                                                                p += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_26241: {
                                                                            p = 0 as ::core::ffi::c_int;
                                                                            while p
                                                                                < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                    .offset(al0 as isize)
                                                                            {
                                                                                'port_c_scope_26245: {
                                                                                    *Tmp_CntCoes.offset(p as isize) = *Tmp_CntCoes
                                                                                        .offset(p as isize)
                                                                                        + sum
                                                                                            * *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al1 as isize))
                                                                                                .offset(p as isize);
                                                                                }
                                                                                p += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    Mul1 += 1;
                                                                }
                                                            }
                                                            'port_c_scope_25958: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al0 as isize)
                                                                {
                                                                    'port_c_scope_26181: {
                                                                        *(*(*CGlobals::CntCoes.offset(
                                                                            Mc_AN as isize,
                                                                        ))
                                                                        .offset(al0 as isize))
                                                                        .offset(p as isize) =
                                                                            *(*(*CGlobals::CntCoes.offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                            .offset(al0 as isize))
                                                                            .offset(p as isize)
                                                                                - *Tmp_CntCoes
                                                                                    .offset(
                                                                                        p as isize,
                                                                                    );
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                            sum = 0.0f64;
                                                            Max0 = -100.0f64;
                                                            pmax = 0 as ::core::ffi::c_int;
                                                            'port_c_scope_25962: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al0 as isize)
                                                                {
                                                                    'port_c_scope_26068: {
                                                                        sum = sum
                                                                            + *(*(*CGlobals::CntCoes
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                            .offset(al0 as isize))
                                                                            .offset(p as isize)
                                                                                * *(*(*CGlobals::CntCoes
                                                                                    .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    al0 as isize,
                                                                                ))
                                                                                .offset(p as isize);
                                                                        if Max0
                                                                            < fabs(
                                                                                *(*(*CGlobals::CntCoes
                                                                                    .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    al0 as isize,
                                                                                ))
                                                                                .offset(p as isize),
                                                                            )
                                                                        {
                                                                            'port_c_scope_26072: {
                                                                                Max0 = fabs(
                                                                                    *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al0 as isize))
                                                                                        .offset(p as isize),
                                                                                );
                                                                                pmax = p;
                                                                            }
                                                                        }
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                            if fabs(sum) < 1.0e-11f64 {
                                                                tmp0 = 0.0f64;
                                                            } else {
                                                                tmp0 = 1.0f64 / sqrt(sum);
                                                            }
                                                            tmp1 = sgn(*(*(*CGlobals::CntCoes
                                                                .offset(Mc_AN as isize))
                                                            .offset(al0 as isize))
                                                            .offset(pmax as isize));
                                                            'port_c_scope_25965: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al0 as isize)
                                                                {
                                                                    'port_c_scope_25969: {
                                                                        *(*(*CGlobals::CntCoes.offset(
                                                                            Mc_AN as isize,
                                                                        ))
                                                                        .offset(al0 as isize))
                                                                        .offset(p as isize) = tmp0
                                                                            * tmp1
                                                                            * *(*(*CGlobals::CntCoes
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                            .offset(al0 as isize))
                                                                            .offset(p as isize);
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                        }
                                                        Mul0 += 1;
                                                    }
                                                }
                                            }
                                            M0 += 1;
                                        }
                                    }
                                }
                                L0 += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
            'port_c_scope_25327: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int
                {
                    'port_c_scope_25874: {
                        'port_c_scope_25875: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                                'port_c_scope_25890: {
                                    free(*(*tmp_index2.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*tmp_index2.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(tmp_index2 as *mut ::core::ffi::c_void);
            free(Tmp_CntCoes as *mut ::core::ffi::c_void);
            'port_c_scope_25330: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_25340: {
                        wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                        if myid == ID {
                            'port_c_scope_25577: {
                                Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                al = -(1 as ::core::ffi::c_int);
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_25643: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                        'port_c_scope_25717: {
                                            'port_c_scope_25718: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_25722: {
                                                        'port_c_scope_25723: {
                                                            M0 = 0 as ::core::ffi::c_int;
                                                            while M0 <= 2 as ::core::ffi::c_int * L0
                                                            {
                                                                'port_c_scope_25727: {
                                                                    al += 1;
                                                                    'port_c_scope_25729: {
                                                                        p = 0 as ::core::ffi::c_int;
                                                                        while p
                                                                            < *(*CGlobals::Spe_Specified_Num
                                                                                .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                            .offset(al as isize)
                                                                        {
                                                                            'port_c_scope_25733: {
                                                                                *Tmp_Vec.offset(num as isize) = *(*(*CGlobals::CntCoes
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(al as isize))
                                                                                    .offset(p as isize);
                                                                                num += 1;
                                                                            }
                                                                            p += 1;
                                                                        }
                                                                    }
                                                                }
                                                                M0 += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        L0 += 1;
                                    }
                                }
                                if myid != Host_ID {
                                    'port_c_scope_25646: {
                                        MPI_Isend(
                                            &raw mut num as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            Host_ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                        MPI_Isend(
                                            Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            num,
                                            MPI_DOUBLE,
                                            Host_ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                            }
                        } else if ID != myid && myid == Host_ID {
                            'port_c_scope_25580: {
                                MPI_Recv(
                                    &raw mut num as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    MPI_INT,
                                    ID,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                MPI_Recv(
                                    Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    num,
                                    MPI_DOUBLE,
                                    ID,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if myid == Host_ID {
                            'port_c_scope_25346: {
                                fprintf(
                                    fp,
                                    b"\nAtom=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    Gc_AN,
                                );
                                fprintf(
                                    fp,
                                    b"Basis specification  %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *CGlobals::SpeBasis.offset(wan as isize),
                                );
                                fprintf(
                                    fp,
                                    b"Contraction coefficients  p=\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                'port_c_scope_25350: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::List_YOUSO
                                        [24 as ::core::ffi::c_int as usize]
                                    {
                                        'port_c_scope_25522: {
                                            fprintf(
                                                fp,
                                                b"       %i  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                i,
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                al = -(1 as ::core::ffi::c_int);
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_25354: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                        'port_c_scope_25358: {
                                            'port_c_scope_25359: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_25363: {
                                                        'port_c_scope_25364: {
                                                            M0 = 0 as ::core::ffi::c_int;
                                                            while M0 <= 2 as ::core::ffi::c_int * L0
                                                            {
                                                                'port_c_scope_25368: {
                                                                    al += 1;
                                                                    fprintf(
                                                                        fp,
                                                                        b"Atom=%3d  L=%2d  Mul=%2d  M=%2d  \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        Gc_AN,
                                                                        L0,
                                                                        Mul0,
                                                                        M0,
                                                                    );
                                                                    'port_c_scope_25371: {
                                                                        p = 0 as ::core::ffi::c_int;
                                                                        while p
                                                                            < *(*CGlobals::Spe_Specified_Num
                                                                                .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                            .offset(al as isize)
                                                                        {
                                                                            'port_c_scope_25416: {
                                                                                fprintf(
                                                                                    fp,
                                                                                    b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    *Tmp_Vec.offset(num as isize),
                                                                                );
                                                                                num += 1;
                                                                            }
                                                                            p += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_25372: {
                                                                        p = *(*CGlobals::Spe_Specified_Num
                                                                            .offset(wan as isize))
                                                                        .offset(al as isize);
                                                                        while p < CGlobals::List_YOUSO[24
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                        {
                                                                            'port_c_scope_25384: {
                                                                                fprintf(
                                                                                    fp,
                                                                                    b"  0.00000 \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                            }
                                                                            p += 1;
                                                                        }
                                                                    }
                                                                    fprintf(
                                                                        fp,
                                                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                                M0 += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        L0 += 1;
                                    }
                                }
                            }
                        }
                    }
                    Gc_AN += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_25314: {
            printf(
                b"Failure of saving contraction coefficients of basis orbitals\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if CGlobals::CntOrb_fileout == 1 as ::core::ffi::c_int
        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
        && CGlobals::RCnt_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_23707: {
            tmp_coes = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_23709: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int
                {
                    'port_c_scope_25209: {
                        let fresh2 = &raw mut *tmp_coes.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_25211: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                                'port_c_scope_25215: {
                                    let fresh3 =
                                        &raw mut *(*tmp_coes.offset(i as isize)).offset(j as isize);
                                    *fresh3 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [24 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_23710: {
                natom = 0 as ::core::ffi::c_int;
                while natom < CGlobals::Num_CntOrb_Atoms {
                    'port_c_scope_23785: {
                        Gc_AN = *CGlobals::CntOrb_Atoms.offset(natom as isize);
                        ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                        wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        if myid == ID {
                            'port_c_scope_24907: {
                                Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                al = -(1 as ::core::ffi::c_int);
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_24979: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                        'port_c_scope_25056: {
                                            'port_c_scope_25057: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_25061: {
                                                        'port_c_scope_25062: {
                                                            M0 = 0 as ::core::ffi::c_int;
                                                            while M0 <= 2 as ::core::ffi::c_int * L0
                                                            {
                                                                'port_c_scope_25066: {
                                                                    al += 1;
                                                                    'port_c_scope_25068: {
                                                                        p = 0 as ::core::ffi::c_int;
                                                                        while p
                                                                            < *(*CGlobals::Spe_Specified_Num
                                                                                .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                            .offset(al as isize)
                                                                        {
                                                                            'port_c_scope_25072: {
                                                                                *Tmp_Vec.offset(num as isize) = *(*(*CGlobals::CntCoes
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(al as isize))
                                                                                    .offset(p as isize);
                                                                                num += 1;
                                                                            }
                                                                            p += 1;
                                                                        }
                                                                    }
                                                                }
                                                                M0 += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        L0 += 1;
                                    }
                                }
                                if myid != Host_ID {
                                    'port_c_scope_24982: {
                                        MPI_Isend(
                                            &raw mut num as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            Host_ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                        MPI_Isend(
                                            Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            num,
                                            MPI_DOUBLE,
                                            Host_ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                            }
                        } else if ID != myid && myid == Host_ID {
                            'port_c_scope_24910: {
                                MPI_Recv(
                                    &raw mut num as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    MPI_INT,
                                    ID,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                MPI_Recv(
                                    Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    num,
                                    MPI_DOUBLE,
                                    ID,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if myid == Host_ID {
                            'port_c_scope_23792: {
                                al = -(1 as ::core::ffi::c_int);
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_23795: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                        'port_c_scope_24651: {
                                            'port_c_scope_24652: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_24730: {
                                                        'port_c_scope_24731: {
                                                            M0 = 0 as ::core::ffi::c_int;
                                                            while M0 <= 2 as ::core::ffi::c_int * L0
                                                            {
                                                                'port_c_scope_24735: {
                                                                    al += 1;
                                                                    if M0 == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_24739: {
                                                                            'port_c_scope_24765: {
                                                                                p = 0 as ::core::ffi::c_int;
                                                                                while p
                                                                                    < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                        .offset(al as isize)
                                                                                {
                                                                                    'port_c_scope_24811: {
                                                                                        *(*(*tmp_coes.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                            .offset(p as isize) = *Tmp_Vec.offset(num as isize);
                                                                                        num += 1;
                                                                                    }
                                                                                    p += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_24766: {
                                                                                p = *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                    .offset(al as isize);
                                                                                while p < *CGlobals::Spe_PAO_Mul.offset(wan as isize) {
                                                                                    'port_c_scope_24770: {
                                                                                        *(*(*tmp_coes.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                            .offset(p as isize) = 0.0f64;
                                                                                    }
                                                                                    p += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_24740: {
                                                                            'port_c_scope_24741: {
                                                                                p = 0 as ::core::ffi::c_int;
                                                                                while p
                                                                                    < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                        .offset(al as isize)
                                                                                {
                                                                                    'port_c_scope_24745: {
                                                                                        num += 1;
                                                                                    }
                                                                                    p += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                M0 += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                            'port_c_scope_24653: {
                                                Mul0 = *(*CGlobals::Spe_Num_CBasis
                                                    .offset(wan as isize))
                                                .offset(L0 as isize);
                                                while Mul0
                                                    < *CGlobals::Spe_PAO_Mul.offset(wan as isize)
                                                {
                                                    'port_c_scope_24657: {
                                                        'port_c_scope_24658: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p < *CGlobals::Spe_PAO_Mul
                                                                .offset(wan as isize)
                                                            {
                                                                *(*(*tmp_coes
                                                                    .offset(L0 as isize))
                                                                .offset(Mul0 as isize))
                                                                .offset(p as isize) = 0.0f64;
                                                                p += 1;
                                                            }
                                                        }
                                                        *(*(*tmp_coes.offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                        .offset(Mul0 as isize) = 1.0f64;
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        L0 += 1;
                                    }
                                }
                                sprintf(
                                    &raw mut fname2 as *mut ::core::ffi::c_char,
                                    b"%s%s_%i%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    *CGlobals::SpeName.offset(wan as isize),
                                    Gc_AN,
                                    &raw mut ExtPAO as *mut ::core::ffi::c_char,
                                );
                                fp2 = fopen(
                                    &raw mut fname2 as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                if fp2 != NULL.cast() {
                                    'port_c_scope_23799: {
                                        setvbuf(fp2, buf, _IOFBF, fp_bsize as size_t);
                                        fnjoint2(
                                            &raw mut DirPAO as *mut ::core::ffi::c_char,
                                            *CGlobals::SpeBasisName.offset(wan as isize)
                                                as *mut ::core::ffi::c_char,
                                            &raw mut ExtPAO as *mut ::core::ffi::c_char,
                                            &raw mut FN_PAO as *mut ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b"*****************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b"*****************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b" The numerical atomic orbitals were generated\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b" by the variational optimization.\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b" The original file of PAOs was %s.\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut FN_PAO as *mut ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b" Basis specification was %s.\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *CGlobals::SpeBasis.offset(wan as isize),
                                        );
                                        fprintf(
                                            fp2,
                                            b" The input file was %s.\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            inputfile,
                                        );
                                        fprintf(
                                            fp2,
                                            b"*****************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b"*****************************************************\n\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b"<Contraction.coefficients\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        al = -(1 as ::core::ffi::c_int);
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_23830: {
                                            L0 = 0 as ::core::ffi::c_int;
                                            while L0
                                                <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize)
                                            {
                                                'port_c_scope_24320: {
                                                    'port_c_scope_24321: {
                                                        Mul0 = 0 as ::core::ffi::c_int;
                                                        while Mul0
                                                            < *(*CGlobals::Spe_Num_CBasis
                                                                .offset(wan as isize))
                                                            .offset(L0 as isize)
                                                        {
                                                            'port_c_scope_24325: {
                                                                'port_c_scope_24326: {
                                                                    M0 = 0 as ::core::ffi::c_int;
                                                                    while M0
                                                                        <= 2 as ::core::ffi::c_int
                                                                            * L0
                                                                    {
                                                                        'port_c_scope_24330: {
                                                                            al += 1;
                                                                            if M0 == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_24334: {
                                                                                    'port_c_scope_24362: {
                                                                                        p = 0 as ::core::ffi::c_int;
                                                                                        while p
                                                                                            < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                                .offset(al as isize)
                                                                                        {
                                                                                            'port_c_scope_24409: {
                                                                                                fprintf(
                                                                                                    fp2,
                                                                                                    b"  Atom=%3d  L=%2d  Mul=%2d  p=%3d  %18.15f\n\0"
                                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                                    Gc_AN,
                                                                                                    L0,
                                                                                                    Mul0,
                                                                                                    p,
                                                                                                    *Tmp_Vec.offset(num as isize),
                                                                                                );
                                                                                                num += 1;
                                                                                            }
                                                                                            p += 1;
                                                                                        }
                                                                                    }
                                                                                    'port_c_scope_24363: {
                                                                                        p = *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                            .offset(al as isize);
                                                                                        while p < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                                                                                            'port_c_scope_24367: {
                                                                                                fprintf(
                                                                                                    fp2,
                                                                                                    b"  Atom=%3d  L=%2d  Mul=%2d  p=%3d  %18.15f\n\0"
                                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                                    Gc_AN,
                                                                                                    L0,
                                                                                                    Mul0,
                                                                                                    p,
                                                                                                    0.0f64,
                                                                                                );
                                                                                            }
                                                                                            p += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            } else {
                                                                                'port_c_scope_24335: {
                                                                                    'port_c_scope_24336: {
                                                                                        p = 0 as ::core::ffi::c_int;
                                                                                        while p
                                                                                            < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                                .offset(al as isize)
                                                                                        {
                                                                                            'port_c_scope_24340: {
                                                                                                num += 1;
                                                                                            }
                                                                                            p += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        M0 += 1;
                                                                    }
                                                                }
                                                            }
                                                            Mul0 += 1;
                                                        }
                                                    }
                                                }
                                                L0 += 1;
                                            }
                                        }
                                        fprintf(
                                            fp2,
                                            b"Contraction.coefficients>\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b"\n*****************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp2,
                                            b"*****************************************************\n\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fp = fopen(
                                            &raw mut FN_PAO as *mut ::core::ffi::c_char,
                                            b"r\0" as *const u8 as *const ::core::ffi::c_char,
                                        ) as *mut FILE;
                                        if fp != NULL.cast() {
                                            'port_c_scope_24165: {
                                                po = 0 as ::core::ffi::c_int;
                                                loop {
                                                    'port_c_scope_24190: {
                                                        if fgets(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                            YOUSO10,
                                                            fp,
                                                        ) != NULL.cast()
                                                        {
                                                            'port_c_scope_24198: {
                                                                command0[strlen(
                                                                    &raw mut command0
                                                                        as *mut ::core::ffi::c_char,
                                                                )
                                                                .wrapping_sub(1 as size_t)
                                                                    as usize] = '\0' as i32
                                                                    as ::core::ffi::c_char;
                                                                sp0 = strstr(
                                                                    &raw mut command0
                                                                        as *mut ::core::ffi::c_char,
                                                                    &raw mut EndLine
                                                                        as *mut ::core::ffi::c_char,
                                                                );
                                                                if sp0 != NULL.cast() {
                                                                    'port_c_scope_24208: {
                                                                        po =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_24209: {
                                                                        fprintf(
                                                                            fp2,
                                                                            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            &raw mut command0 as *mut ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            'port_c_scope_24199: {
                                                                po = 1 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                    }
                                                    if !(po == 0 as ::core::ffi::c_int) {
                                                        break;
                                                    }
                                                }
                                                fclose(fp);
                                            }
                                        } else {
                                            'port_c_scope_24166: {
                                                printf(
                                                    b"Could not find %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut FN_PAO as *mut ::core::ffi::c_char,
                                                );
                                                exit(1 as ::core::ffi::c_int);
                                            }
                                        }
                                        'port_c_scope_23835: {
                                            L0 = 0 as ::core::ffi::c_int;
                                            while L0
                                                <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize)
                                            {
                                                'port_c_scope_23992: {
                                                    fprintf(
                                                        fp2,
                                                        b"<pseudo.atomic.orbitals.L=%d\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        L0,
                                                    );
                                                    'port_c_scope_23994: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Num_Mesh_PAO
                                                            .offset(wan as isize)
                                                        {
                                                            'port_c_scope_24008: {
                                                                fprintf(
                                                                    fp2,
                                                                    b"%18.15f %18.15f \0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    *(*CGlobals::Spe_PAO_XV.offset(wan as isize)).offset(i as isize),
                                                                    *(*CGlobals::Spe_PAO_RV.offset(wan as isize)).offset(i as isize),
                                                                );
                                                                'port_c_scope_24010: {
                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                    while Mul0
                                                                        < *CGlobals::Spe_PAO_Mul
                                                                            .offset(wan as isize)
                                                                    {
                                                                        'port_c_scope_24022: {
                                                                            sum = 0.0f64;
                                                                            'port_c_scope_24024: {
                                                                                p = 0 as ::core::ffi::c_int;
                                                                                while p < *CGlobals::Spe_PAO_Mul.offset(wan as isize) {
                                                                                    'port_c_scope_24039: {
                                                                                        sum
                                                                                            += *(*(*tmp_coes.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset(p as isize)
                                                                                                * *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                    .offset(L0 as isize))
                                                                                                    .offset(p as isize))
                                                                                                    .offset(i as isize);
                                                                                    }
                                                                                    p += 1;
                                                                                }
                                                                            }
                                                                            fprintf(
                                                                                fp2,
                                                                                b"%18.15f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                sum,
                                                                            );
                                                                        }
                                                                        Mul0 += 1;
                                                                    }
                                                                }
                                                                fprintf(
                                                                    fp2,
                                                                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    fprintf(
                                                        fp2,
                                                        b"pseudo.atomic.orbitals.L=%d>\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        L0,
                                                    );
                                                }
                                                L0 += 1;
                                            }
                                        }
                                        'port_c_scope_23836: {
                                            L0 = *CGlobals::Spe_MaxL_Basis.offset(wan as isize)
                                                + 1 as ::core::ffi::c_int;
                                            while L0 <= *CGlobals::Spe_PAO_LMAX.offset(wan as isize)
                                            {
                                                'port_c_scope_23847: {
                                                    fprintf(
                                                        fp2,
                                                        b"<pseudo.atomic.orbitals.L=%d\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        L0,
                                                    );
                                                    'port_c_scope_23849: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Num_Mesh_PAO
                                                            .offset(wan as isize)
                                                        {
                                                            'port_c_scope_23865: {
                                                                fprintf(
                                                                    fp2,
                                                                    b"%18.15f %18.15f \0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    *(*CGlobals::Spe_PAO_XV.offset(wan as isize)).offset(i as isize),
                                                                    *(*CGlobals::Spe_PAO_RV.offset(wan as isize)).offset(i as isize),
                                                                );
                                                                'port_c_scope_23867: {
                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                    while Mul0
                                                                        < *CGlobals::Spe_PAO_Mul
                                                                            .offset(wan as isize)
                                                                    {
                                                                        'port_c_scope_23879: {
                                                                            fprintf(
                                                                                fp2,
                                                                                b"%18.15f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                    .offset(L0 as isize))
                                                                                    .offset(Mul0 as isize))
                                                                                    .offset(i as isize),
                                                                            );
                                                                        }
                                                                        Mul0 += 1;
                                                                    }
                                                                }
                                                                fprintf(
                                                                    fp2,
                                                                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    fprintf(
                                                        fp2,
                                                        b"pseudo.atomic.orbitals.L=%d>\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        L0,
                                                    );
                                                }
                                                L0 += 1;
                                            }
                                        }
                                        fclose(fp2);
                                    }
                                } else {
                                    'port_c_scope_23800: {
                                        printf(
                                            b"Could not open %s\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut fname2 as *mut ::core::ffi::c_char,
                                        );
                                        exit(0 as ::core::ffi::c_int);
                                    }
                                }
                            }
                        }
                    }
                    natom += 1;
                }
            }
            'port_c_scope_23711: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int
                {
                    'port_c_scope_23723: {
                        'port_c_scope_23724: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                                'port_c_scope_23740: {
                                    free(*(*tmp_coes.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*tmp_coes.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(tmp_coes as *mut ::core::ffi::c_void);
        }
    }
    free(Tmp_Vec as *mut ::core::ffi::c_void);
    free(buf as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Print_CubeData_MO(
    mut fp: *mut FILE,
    mut data: *mut ::core::ffi::c_double,
    mut data1: *mut ::core::ffi::c_double,
    mut op: *mut ::core::ffi::c_char,
) {
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut cmd: ::core::ffi::c_int = 0;
    if op == NULL.cast() {
        'port_c_scope_31078: {
            cmd = 0 as ::core::ffi::c_int;
        }
    } else if strcmp(op, b"add\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_31081: {
            cmd = 1 as ::core::ffi::c_int;
        }
    } else if strcmp(op, b"diff\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_31084: {
            cmd = 2 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_31085: {
            printf(
                b"Print_CubeData: op=%s not supported\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                op,
            );
            return;
        }
    }
    'port_c_scope_30907: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < CGlobals::Ngrid1 {
            'port_c_scope_30911: {
                'port_c_scope_30912: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < CGlobals::Ngrid2 {
                        'port_c_scope_30916: {
                            'port_c_scope_30917: {
                                i3 = 0 as ::core::ffi::c_int;
                                while i3 < CGlobals::Ngrid3 {
                                    'port_c_scope_30936: {
                                        GN = i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3
                                            + i2 * CGlobals::Ngrid3
                                            + i3;
                                        match cmd {
                                            0 => {
                                                fprintf(
                                                    fp,
                                                    b"%13.3E\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *data.offset(GN as isize),
                                                );
                                            }
                                            1 => {
                                                fprintf(
                                                    fp,
                                                    b"%13.3E\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *data.offset(GN as isize)
                                                        + *data1.offset(GN as isize),
                                                );
                                            }
                                            2 => {
                                                fprintf(
                                                    fp,
                                                    b"%13.3E\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *data.offset(GN as isize)
                                                        - *data1.offset(GN as isize),
                                                );
                                            }
                                            _ => {}
                                        }
                                        if (i3 + 1 as ::core::ffi::c_int) % 6 as ::core::ffi::c_int
                                            == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_30941: {
                                                fprintf(
                                                    fp,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                        }
                                    }
                                    i3 += 1;
                                }
                            }
                            if CGlobals::Ngrid3 % 6 as ::core::ffi::c_int != 0 as ::core::ffi::c_int
                            {
                                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                        }
                        i2 += 1;
                    }
                }
            }
            i1 += 1;
        }
    };
}
unsafe extern "C" fn out_Partial_Charge_Density() {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut vx: ::core::ffi::c_double = 0.;
    let mut vy: ::core::ffi::c_double = 0.;
    let mut vz: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut sden: ::core::ffi::c_double = 0.;
    let mut oden: ::core::ffi::c_double = 0.;
    let mut xmin: ::core::ffi::c_double = 0.;
    let mut ymin: ::core::ffi::c_double = 0.;
    let mut zmin: ::core::ffi::c_double = 0.;
    let mut xmax: ::core::ffi::c_double = 0.;
    let mut ymax: ::core::ffi::c_double = 0.;
    let mut zmax: ::core::ffi::c_double = 0.;
    let mut fname: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".pden\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file2: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".pden0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file3: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".pden1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    strcat(
        &raw mut file1 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    strcat(
        &raw mut file2 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    strcat(
        &raw mut file3 as *mut ::core::ffi::c_char,
        CUBE_EXTENSION.as_ptr(),
    );
    Set_Partial_Density_Grid(CGlobals::Partial_DM);
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file1 as *mut ::core::ffi::c_char,
        digit,
        myid,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_27150: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            if myid == Host_ID {
                Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
            }
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_27163: {
                    'port_c_scope_27188: {
                        MN = 0 as ::core::ffi::c_int;
                        while MN < CGlobals::My_NumGridB_AB {
                            'port_c_scope_27215: {
                                *(*CGlobals::Density_Grid_B
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(MN as isize) = 2.0f64
                                    * *(*CGlobals::Density_Grid_B
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(MN as isize);
                            }
                            MN += 1;
                        }
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                        NULL as *mut ::core::ffi::c_double,
                        NULL as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                'port_c_scope_27164: {
                    Print_CubeData(
                        fp,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize),
                        b"add\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    } else {
        'port_c_scope_27151: {
            printf(
                b"Failure of saving total partial electron density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_26960: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file2 as *mut ::core::ffi::c_char,
                digit,
                myid,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_27059: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    if myid == Host_ID {
                        Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file2 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(0 as ::core::ffi::c_int as isize),
                        NULL.cast::<::core::ffi::c_double>(),
                        NULL.cast::<::core::ffi::c_char>(),
                    );
                }
            } else {
                'port_c_scope_27060: {
                    printf(
                        b"Failure of saving the electron density\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file3 as *mut ::core::ffi::c_char,
                digit,
                myid,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast() {
                'port_c_scope_26966: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    if myid == Host_ID {
                        Print_CubeTitle(fp, 0 as ::core::ffi::c_int, 0.0f64);
                    }
                    Print_CubeData(
                        fp,
                        &raw mut file3 as *mut ::core::ffi::c_char,
                        *CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize),
                        NULL.cast::<::core::ffi::c_double>(),
                        NULL.cast::<::core::ffi::c_char>(),
                    );
                }
            } else {
                'port_c_scope_26967: {
                    printf(
                        b"Failure of saving the electron density\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn Set_Partial_Density_Grid(
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut al: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Max_Size: ::core::ffi::c_int = 0;
    let mut My_Max: ::core::ffi::c_int = 0;
    let mut top_num: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut Nc_0: ::core::ffi::c_int = 0;
    let mut Nc_1: ::core::ffi::c_int = 0;
    let mut Nc_2: ::core::ffi::c_int = 0;
    let mut Nc_3: ::core::ffi::c_int = 0;
    let mut Nh_0: ::core::ffi::c_int = 0;
    let mut Nh_1: ::core::ffi::c_int = 0;
    let mut Nh_2: ::core::ffi::c_int = 0;
    let mut Nh_3: ::core::ffi::c_int = 0;
    let mut LN: ::core::ffi::c_ulonglong = 0;
    let mut BN: ::core::ffi::c_ulonglong = 0;
    let mut AN: ::core::ffi::c_ulonglong = 0;
    let mut n2D: ::core::ffi::c_ulonglong = 0;
    let mut N2D: ::core::ffi::c_ulonglong = 0;
    let mut GNc: ::core::ffi::c_ulonglong = 0;
    let mut GN: ::core::ffi::c_ulonglong = 0;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut sk1: ::core::ffi::c_double = 0.;
    let mut sk2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut tot_den: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmp0_0: ::core::ffi::c_double = 0.;
    let mut tmp0_1: ::core::ffi::c_double = 0.;
    let mut tmp0_2: ::core::ffi::c_double = 0.;
    let mut tmp0_3: ::core::ffi::c_double = 0.;
    let mut sum_0: ::core::ffi::c_double = 0.;
    let mut sum_1: ::core::ffi::c_double = 0.;
    let mut sum_2: ::core::ffi::c_double = 0.;
    let mut sum_3: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Tmp_Den_Grid: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Den_Snd_Grid_A2B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Den_Rcv_Grid_A2B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut orbs0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs0_0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs0_1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs0_2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs0_3: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs1_0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs1_1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs1_2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut orbs1_3: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_CDM: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Tmp_Den_Grid = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_27344: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_30213: {
                let fresh4 = &raw mut *Tmp_Den_Grid.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                let fresh5 = &raw mut *(*Tmp_Den_Grid.offset(i as isize))
                    .offset(0 as ::core::ffi::c_int as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(1 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_30216: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_30220: {
                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                            let fresh6 =
                                &raw mut *(*Tmp_Den_Grid.offset(i as isize)).offset(Mc_AN as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        *CGlobals::GridN_Atom.offset(Gc_AN as isize) as size_t
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Den_Snd_Grid_A2B = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_27346: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_30163: {
                let fresh7 = &raw mut *Den_Snd_Grid_A2B.offset(ID as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(*CGlobals::Num_Snd_Grid_A2B.offset(ID as isize) as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            ID += 1;
        }
    }
    Den_Rcv_Grid_A2B = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_27348: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_30113: {
                let fresh8 = &raw mut *Den_Rcv_Grid_A2B.offset(ID as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(*CGlobals::Num_Rcv_Grid_A2B.offset(ID as isize) as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            ID += 1;
        }
    }
    crate::port_openmp::parallel(&|| {
        // Original C2574 private bindings; the join precedes the original continuation.
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut Cwan: ::core::ffi::c_int = 0;
        let mut NO0: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut Mh_AN: ::core::ffi::c_int = 0;
        let mut Rnh: ::core::ffi::c_int = 0;
        let mut Hwan: ::core::ffi::c_int = 0;
        let mut NO1: ::core::ffi::c_int = 0;
        let mut spin: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut tmp_CDM: *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
        let mut Nog: ::core::ffi::c_int = 0;
        let mut Nc_0: ::core::ffi::c_int = 0;
        let mut Nc_1: ::core::ffi::c_int = 0;
        let mut Nc_2: ::core::ffi::c_int = 0;
        let mut Nc_3: ::core::ffi::c_int = 0;
        let mut Nh_0: ::core::ffi::c_int = 0;
        let mut Nh_1: ::core::ffi::c_int = 0;
        let mut Nh_2: ::core::ffi::c_int = 0;
        let mut Nh_3: ::core::ffi::c_int = 0;
        let mut orbs0_0: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut orbs0_1: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut orbs0_2: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut orbs0_3: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut orbs1_0: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut orbs1_1: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut orbs1_2: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut orbs1_3: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut sum_0: ::core::ffi::c_double = 0.;
        let mut sum_1: ::core::ffi::c_double = 0.;
        let mut sum_2: ::core::ffi::c_double = 0.;
        let mut sum_3: ::core::ffi::c_double = 0.;
        let mut tmp0_0: ::core::ffi::c_double = 0.;
        let mut tmp0_1: ::core::ffi::c_double = 0.;
        let mut tmp0_2: ::core::ffi::c_double = 0.;
        let mut tmp0_3: ::core::ffi::c_double = 0.;
        let mut Nc: ::core::ffi::c_int = 0;
        let mut Nh: ::core::ffi::c_int = 0;
        let mut orbs0: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut orbs1: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut sum: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        'port_c_scope_27349: {
            let mut spinmax: ::core::ffi::c_int = 0;
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                spinmax = 0 as ::core::ffi::c_int;
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                spinmax = 1 as ::core::ffi::c_int;
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                spinmax = 1 as ::core::ffi::c_int;
            }
            orbs0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs0_0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs0_1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs0_2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs0_3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs1_0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs1_1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs1_2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            orbs1_3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            tmp_CDM = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_28312: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_29860: {
                        let fresh9 = &raw mut *tmp_CDM.offset(i as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_29862: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                'port_c_scope_29866: {
                                    let fresh10 =
                                        &raw mut *(*tmp_CDM.offset(i as isize)).offset(j as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            OMPID = omp_get_thread_num();
            Nthrds = omp_get_num_threads();
            Nprocs = omp_get_num_procs();
            'port_c_scope_28316: {
                Mc_AN = OMPID * CGlobals::Matomnum / Nthrds + 1 as ::core::ffi::c_int;
                while Mc_AN
                    < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::Matomnum / Nthrds
                        + 1 as ::core::ffi::c_int
                {
                    'port_c_scope_28467: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                        'port_c_scope_28472: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= spinmax {
                                'port_c_scope_29736: {
                                    'port_c_scope_29737: {
                                        Nc = 0 as ::core::ffi::c_int;
                                        while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize) {
                                            'port_c_scope_29741: {
                                                *(*(*Tmp_Den_Grid.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(Nc as isize) = 0.0f64;
                                            }
                                            Nc += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_28473: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_28498: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                                    Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    NO1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                    'port_c_scope_28504: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= spinmax {
                                            'port_c_scope_29599: {
                                                'port_c_scope_29600: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < NO0 {
                                                        'port_c_scope_29604: {
                                                            'port_c_scope_29605: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < NO1 {
                                                                    'port_c_scope_29609: {
                                                                        *(*(*tmp_CDM
                                                                        .offset(spin as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *(*(*(*(*CDM.offset(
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
                                            }
                                            spin += 1;
                                        }
                                    }
                                    'port_c_scope_28505: {
                                        Nog = 0 as ::core::ffi::c_int;
                                        while Nog
                                            < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                                .offset(h_AN as isize)
                                                - 3 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_28792: {
                                                Nc_0 = *(*(*CGlobals::GListTAtoms1
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(Nog as isize);
                                                Nc_1 = *(*(*CGlobals::GListTAtoms1
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset((Nog + 1 as ::core::ffi::c_int) as isize);
                                                Nc_2 = *(*(*CGlobals::GListTAtoms1
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset((Nog + 2 as ::core::ffi::c_int) as isize);
                                                Nc_3 = *(*(*CGlobals::GListTAtoms1
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset((Nog + 3 as ::core::ffi::c_int) as isize);
                                                Nh_0 = *(*(*CGlobals::GListTAtoms2
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(Nog as isize);
                                                Nh_1 = *(*(*CGlobals::GListTAtoms2
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset((Nog + 1 as ::core::ffi::c_int) as isize);
                                                Nh_2 = *(*(*CGlobals::GListTAtoms2
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset((Nog + 2 as ::core::ffi::c_int) as isize);
                                                Nh_3 = *(*(*CGlobals::GListTAtoms2
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset((Nog + 3 as ::core::ffi::c_int) as isize);
                                                'port_c_scope_28801: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < NO0 {
                                                        'port_c_scope_29340: {
                                                            *orbs0_0.offset(i as isize) =
                                                                *(*(*CGlobals::Orbs_Grid
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc_0 as isize))
                                                                .offset(i as isize)
                                                                    as ::core::ffi::c_double;
                                                            *orbs0_1.offset(i as isize) =
                                                                *(*(*CGlobals::Orbs_Grid
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc_1 as isize))
                                                                .offset(i as isize)
                                                                    as ::core::ffi::c_double;
                                                            *orbs0_2.offset(i as isize) =
                                                                *(*(*CGlobals::Orbs_Grid
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc_2 as isize))
                                                                .offset(i as isize)
                                                                    as ::core::ffi::c_double;
                                                            *orbs0_3.offset(i as isize) =
                                                                *(*(*CGlobals::Orbs_Grid
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc_3 as isize))
                                                                .offset(i as isize)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                if *CGlobals::G2ID.offset(Gh_AN as isize) == myid {
                                                    'port_c_scope_29099: {
                                                        'port_c_scope_29224: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < NO1 {
                                                                'port_c_scope_29228: {
                                                                    *orbs1_0.offset(j as isize) =
                                                                    *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mh_AN as isize))
                                                                    .offset(Nh_0 as isize))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                    *orbs1_1.offset(j as isize) =
                                                                    *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mh_AN as isize))
                                                                    .offset(Nh_1 as isize))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                    *orbs1_2.offset(j as isize) =
                                                                    *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mh_AN as isize))
                                                                    .offset(Nh_2 as isize))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                    *orbs1_3.offset(j as isize) =
                                                                    *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mh_AN as isize))
                                                                    .offset(Nh_3 as isize))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    'port_c_scope_29100: {
                                                        'port_c_scope_29101: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < NO1 {
                                                                'port_c_scope_29105: {
                                                                    *orbs1_0.offset(j as isize) =
                                                                    *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(Nog as isize))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                    *orbs1_1.offset(j as isize) =
                                                                    *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(
                                                                        (Nog + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                    *orbs1_2.offset(j as isize) =
                                                                    *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(
                                                                        (Nog + 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                    *orbs1_3.offset(j as isize) =
                                                                    *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(
                                                                        (Nog + 3
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                                'port_c_scope_28803: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= spinmax {
                                                        'port_c_scope_28807: {
                                                            sum_0 = 0.0f64;
                                                            sum_1 = 0.0f64;
                                                            sum_2 = 0.0f64;
                                                            sum_3 = 0.0f64;
                                                            'port_c_scope_28812: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < NO0 {
                                                                    'port_c_scope_28892: {
                                                                        tmp0_0 = 0.0f64;
                                                                        tmp0_1 = 0.0f64;
                                                                        tmp0_2 = 0.0f64;
                                                                        tmp0_3 = 0.0f64;
                                                                        'port_c_scope_28897: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < NO1 {
                                                                                'port_c_scope_28953: {
                                                                                    tmp0_0
                                                                                    += *orbs1_0.offset(j as isize)
                                                                                        * *(*(*tmp_CDM.offset(spin as isize)).offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                    tmp0_1
                                                                                    += *orbs1_1.offset(j as isize)
                                                                                        * *(*(*tmp_CDM.offset(spin as isize)).offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                    tmp0_2
                                                                                    += *orbs1_2.offset(j as isize)
                                                                                        * *(*(*tmp_CDM.offset(spin as isize)).offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                    tmp0_3
                                                                                    += *orbs1_3.offset(j as isize)
                                                                                        * *(*(*tmp_CDM.offset(spin as isize)).offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                        }
                                                                        sum_0 += *orbs0_0
                                                                            .offset(i as isize)
                                                                            * tmp0_0;
                                                                        sum_1 += *orbs0_1
                                                                            .offset(i as isize)
                                                                            * tmp0_1;
                                                                        sum_2 += *orbs0_2
                                                                            .offset(i as isize)
                                                                            * tmp0_2;
                                                                        sum_3 += *orbs0_3
                                                                            .offset(i as isize)
                                                                            * tmp0_3;
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            *(*(*Tmp_Den_Grid
                                                                .offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(Nc_0 as isize) += sum_0;
                                                            *(*(*Tmp_Den_Grid
                                                                .offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(Nc_1 as isize) += sum_1;
                                                            *(*(*Tmp_Den_Grid
                                                                .offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(Nc_2 as isize) += sum_2;
                                                            *(*(*Tmp_Den_Grid
                                                                .offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(Nc_3 as isize) += sum_3;
                                                        }
                                                        spin += 1;
                                                    }
                                                }
                                            }
                                            Nog += 4 as ::core::ffi::c_int;
                                        }
                                    }
                                    'port_c_scope_28506: {
                                        while Nog
                                            < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                                .offset(h_AN as isize)
                                        {
                                            'port_c_scope_28509: {
                                                Nc = *(*(*CGlobals::GListTAtoms1
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(Nog as isize);
                                                Nh = *(*(*CGlobals::GListTAtoms2
                                                    .offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(Nog as isize);
                                                'port_c_scope_28512: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < NO0 {
                                                        'port_c_scope_28713: {
                                                            *orbs0.offset(i as isize) =
                                                                *(*(*CGlobals::Orbs_Grid
                                                                    .offset(Mc_AN as isize))
                                                                .offset(Nc as isize))
                                                                .offset(i as isize)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                if *CGlobals::G2ID.offset(Gh_AN as isize) == myid {
                                                    'port_c_scope_28621: {
                                                        'port_c_scope_28664: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < NO1 {
                                                                'port_c_scope_28668: {
                                                                    *orbs1.offset(j as isize) =
                                                                    *(*(*CGlobals::Orbs_Grid
                                                                        .offset(Mh_AN as isize))
                                                                    .offset(Nh as isize))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    'port_c_scope_28622: {
                                                        'port_c_scope_28623: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < NO1 {
                                                                'port_c_scope_28627: {
                                                                    *orbs1.offset(j as isize) =
                                                                    *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(Nog as isize))
                                                                    .offset(j as isize)
                                                                        as ::core::ffi::c_double;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                                'port_c_scope_28514: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= spinmax {
                                                        'port_c_scope_28518: {
                                                            sum = 0.0f64;
                                                            'port_c_scope_28520: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < NO0 {
                                                                    'port_c_scope_28543: {
                                                                        tmp0 = 0.0f64;
                                                                        'port_c_scope_28545: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < NO1 {
                                                                                'port_c_scope_28562: {
                                                                                    tmp0
                                                                                    += *orbs1.offset(j as isize)
                                                                                        * *(*(*tmp_CDM.offset(spin as isize)).offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                        }
                                                                        sum += *orbs0
                                                                            .offset(i as isize)
                                                                            * tmp0;
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            *(*(*Tmp_Den_Grid
                                                                .offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(Nc as isize) += sum;
                                                        }
                                                        spin += 1;
                                                    }
                                                }
                                            }
                                            Nog += 1;
                                        }
                                    }
                                }
                                h_AN += 1;
                            }
                        }
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += 1;
                }
            }
            free(orbs0 as *mut ::core::ffi::c_void);
            free(orbs1 as *mut ::core::ffi::c_void);
            free(orbs0_0 as *mut ::core::ffi::c_void);
            free(orbs0_1 as *mut ::core::ffi::c_void);
            free(orbs0_2 as *mut ::core::ffi::c_void);
            free(orbs0_3 as *mut ::core::ffi::c_void);
            free(orbs1_0 as *mut ::core::ffi::c_void);
            free(orbs1_1 as *mut ::core::ffi::c_void);
            free(orbs1_2 as *mut ::core::ffi::c_void);
            free(orbs1_3 as *mut ::core::ffi::c_void);
            'port_c_scope_28327: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_28339: {
                        'port_c_scope_28340: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                'port_c_scope_28355: {
                                    free(*(*tmp_CDM.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*tmp_CDM.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(tmp_CDM as *mut ::core::ffi::c_void);

            crate::port_openmp_next::flush();
        }
    });
    let mut spinmax: ::core::ffi::c_int = 0;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spinmax = 0 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        spinmax = 1 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        spinmax = 1 as ::core::ffi::c_int;
    }
    'port_c_scope_27352: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            *CGlobals::Num_Snd_Grid_A2B.offset(ID as isize) = 0 as ::core::ffi::c_int;
            ID += 1;
        }
    }
    N2D = (CGlobals::Ngrid1 * CGlobals::Ngrid2) as ::core::ffi::c_ulonglong;
    'port_c_scope_27354: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_27967: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_27969: {
                    AN = 0 as ::core::ffi::c_ulonglong;
                    while AN
                        < *CGlobals::GridN_Atom.offset(Gc_AN as isize) as ::core::ffi::c_ulonglong
                    {
                        'port_c_scope_27973: {
                            GN = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                .offset(AN as isize)
                                as ::core::ffi::c_ulonglong;
                            GN2N(
                                GN as ::core::ffi::c_int,
                                &raw mut N3 as *mut ::core::ffi::c_int,
                            );
                            n2D = (N3[1 as ::core::ffi::c_int as usize] * CGlobals::Ngrid2
                                + N3[2 as ::core::ffi::c_int as usize])
                                as ::core::ffi::c_ulonglong;
                            ID = n2D
                                .wrapping_mul(numprocs as ::core::ffi::c_ulonglong)
                                .wrapping_div(N2D)
                                as ::core::ffi::c_int;
                            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                'port_c_scope_27987: {
                                    *(*Den_Snd_Grid_A2B.offset(ID as isize))
                                        .offset(*CGlobals::Num_Snd_Grid_A2B.offset(ID as isize)
                                            as isize) = *(*(*Tmp_Den_Grid
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(AN as isize);
                                }
                            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                                'port_c_scope_27990: {
                                    *(*Den_Snd_Grid_A2B.offset(ID as isize)).offset(
                                        (*CGlobals::Num_Snd_Grid_A2B.offset(ID as isize)
                                            * 2 as ::core::ffi::c_int
                                            + 0 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *(*(*Tmp_Den_Grid
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(AN as isize);
                                    *(*Den_Snd_Grid_A2B.offset(ID as isize)).offset(
                                        (*CGlobals::Num_Snd_Grid_A2B.offset(ID as isize)
                                            * 2 as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *(*(*Tmp_Den_Grid
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(AN as isize);
                                }
                            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                'port_c_scope_27993: {
                                    *(*Den_Snd_Grid_A2B.offset(ID as isize)).offset(
                                        (*CGlobals::Num_Snd_Grid_A2B.offset(ID as isize)
                                            * 2 as ::core::ffi::c_int
                                            + 0 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *(*(*Tmp_Den_Grid
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(AN as isize);
                                    *(*Den_Snd_Grid_A2B.offset(ID as isize)).offset(
                                        (*CGlobals::Num_Snd_Grid_A2B.offset(ID as isize)
                                            * 2 as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *(*(*Tmp_Den_Grid
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(AN as isize);
                                }
                            }
                            let fresh11 = &raw mut *CGlobals::Num_Snd_Grid_A2B.offset(ID as isize);
                            *fresh11 += 1;
                        }
                        AN = AN.wrapping_add(1);
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_27356: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_27799: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if *CGlobals::Num_Snd_Grid_A2B.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                    'port_c_scope_27878: {
                        MPI_Isend(
                            (*Den_Snd_Grid_A2B.offset(IDS as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            *CGlobals::Num_Snd_Grid_A2B.offset(IDS as isize)
                                * (spinmax + 1 as ::core::ffi::c_int),
                            MPI_DOUBLE,
                            IDS,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut request,
                        );
                    }
                }
                if *CGlobals::Num_Rcv_Grid_A2B.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                    'port_c_scope_27825: {
                        MPI_Recv(
                            (*Den_Rcv_Grid_A2B.offset(IDR as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            *CGlobals::Num_Rcv_Grid_A2B.offset(IDR as isize)
                                * (spinmax + 1 as ::core::ffi::c_int),
                            MPI_DOUBLE,
                            IDR,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut stat,
                        );
                    }
                }
                if *CGlobals::Num_Snd_Grid_A2B.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            ID += 1;
        }
    }
    'port_c_scope_27357: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax + 1 as ::core::ffi::c_int {
            'port_c_scope_27755: {
                'port_c_scope_27756: {
                    BN = 0 as ::core::ffi::c_ulonglong;
                    while BN < CGlobals::My_NumGridB_AB as ::core::ffi::c_ulonglong {
                        'port_c_scope_27760: {
                            *(*CGlobals::Density_Grid_B.offset(spin as isize))
                                .offset(BN as isize) = 0.0f64;
                        }
                        BN = BN.wrapping_add(1);
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_27358: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_27502: {
                'port_c_scope_27503: {
                    LN = 0 as ::core::ffi::c_ulonglong;
                    while LN
                        < *CGlobals::Num_Rcv_Grid_A2B.offset(ID as isize)
                            as ::core::ffi::c_ulonglong
                    {
                        'port_c_scope_27507: {
                            BN = *(*CGlobals::Index_Rcv_Grid_A2B.offset(ID as isize)).offset(
                                (3 as ::core::ffi::c_ulonglong)
                                    .wrapping_mul(LN)
                                    .wrapping_add(0 as ::core::ffi::c_ulonglong)
                                    as isize,
                            ) as ::core::ffi::c_ulonglong;
                            Gc_AN = *(*CGlobals::Index_Rcv_Grid_A2B.offset(ID as isize)).offset(
                                (3 as ::core::ffi::c_ulonglong)
                                    .wrapping_mul(LN)
                                    .wrapping_add(1 as ::core::ffi::c_ulonglong)
                                    as isize,
                            );
                            GRc = *(*CGlobals::Index_Rcv_Grid_A2B.offset(ID as isize)).offset(
                                (3 as ::core::ffi::c_ulonglong)
                                    .wrapping_mul(LN)
                                    .wrapping_add(2 as ::core::ffi::c_ulonglong)
                                    as isize,
                            );
                            if CGlobals::Solver != 4 as ::core::ffi::c_int
                                || CGlobals::Solver == 4 as ::core::ffi::c_int
                                    && *(*CGlobals::atv_ijk.offset(GRc as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_27513: {
                                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_27516: {
                                            *(*CGlobals::Density_Grid_B
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(BN as isize) += *(*Den_Rcv_Grid_A2B
                                                .offset(ID as isize))
                                            .offset(LN as isize);
                                        }
                                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                                        'port_c_scope_27519: {
                                            *(*CGlobals::Density_Grid_B
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(BN as isize) += *(*Den_Rcv_Grid_A2B
                                                .offset(ID as isize))
                                            .offset(LN.wrapping_mul(2 as ::core::ffi::c_ulonglong)
                                                as isize);
                                            *(*CGlobals::Density_Grid_B
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(BN as isize) +=
                                                *(*Den_Rcv_Grid_A2B.offset(ID as isize)).offset(
                                                    LN.wrapping_mul(2 as ::core::ffi::c_ulonglong)
                                                        .wrapping_add(1 as ::core::ffi::c_ulonglong)
                                                        as isize,
                                                );
                                        }
                                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                        'port_c_scope_27522: {
                                            *(*CGlobals::Density_Grid_B
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(BN as isize) += *(*Den_Rcv_Grid_A2B
                                                .offset(ID as isize))
                                            .offset(LN.wrapping_mul(2 as ::core::ffi::c_ulonglong)
                                                as isize);
                                            *(*CGlobals::Density_Grid_B
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(BN as isize) +=
                                                *(*Den_Rcv_Grid_A2B.offset(ID as isize)).offset(
                                                    LN.wrapping_mul(2 as ::core::ffi::c_ulonglong)
                                                        .wrapping_add(1 as ::core::ffi::c_ulonglong)
                                                        as isize,
                                                );
                                        }
                                    }
                                }
                            }
                        }
                        LN = LN.wrapping_add(1);
                    }
                }
            }
            ID += 1;
        }
    }
    Data_Grid_Copy_B2C_2(CGlobals::Density_Grid_B, CGlobals::Density_Grid);
    'port_c_scope_27360: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_27438: {
                'port_c_scope_27439: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_27455: {
                            free(*(*Tmp_Den_Grid.offset(i as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*Tmp_Den_Grid.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Tmp_Den_Grid as *mut ::core::ffi::c_void);
    'port_c_scope_27362: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_27408: {
                free(*Den_Snd_Grid_A2B.offset(ID as isize) as *mut ::core::ffi::c_void);
            }
            ID += 1;
        }
    }
    free(Den_Snd_Grid_A2B as *mut ::core::ffi::c_void);
    'port_c_scope_27364: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_27376: {
                free(*Den_Rcv_Grid_A2B.offset(ID as isize) as *mut ::core::ffi::c_void);
            }
            ID += 1;
        }
    }
    free(Den_Rcv_Grid_A2B as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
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
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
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
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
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
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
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
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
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
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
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
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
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
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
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
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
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
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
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
        pub(super) static mut atomnum: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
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
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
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
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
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
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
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
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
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
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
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
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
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
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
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
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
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
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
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
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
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
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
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

// Rust-only optional test access (feature port-test-probes): a C symbol
// Port_<module>_<function> for each original external function, which keeps
// Rust module linkage above.
#[cfg(feature = "port-test-probes")]
pub mod Port_test_probe {
    use super::*;
    #[no_mangle]
    pub unsafe extern "C" fn Port_OutData_Binary_OutData_Binary(
        inputfile: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_double {
        super::OutData_Binary(inputfile)
    }
}
