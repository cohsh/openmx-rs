// Original source: source/TRAN_Output_Trans_HS.c.
// /**********************************************************************
//   TRAN_Output_Trans_HS.c:
//
//   TRAN_Output_Trans_HS.c is a subroutine to save the SCF result by the NEGF
//   for calculation of transmission and current by the TranMain.
//
//   Log of TRAN_Output_Trans_HS.c:
//
//      11/Dec/2005  Released by H. Kino
//      04/Aug/2015  Modified by T. Ozaki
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
    fn exit(__status: ::core::ffi::c_int) -> !;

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
    fn MPI_Wait(request: *mut MPI_Request, status: *mut MPI_Status) -> ::core::ffi::c_int;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn TRAN_Output_Trans_HS(
    mut comm1: MPI_Comm,
    mut Solver: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP: ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut SpeciesNum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut G2ID: *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut Max_FSNAN: ::core::ffi::c_int,
    mut ScaleSize: ::core::ffi::c_double,
    mut F_G2M: *mut ::core::ffi::c_int,
    mut TCpyCell: ::core::ffi::c_int,
    mut List_YOUSO: *mut ::core::ffi::c_int,
    mut filepath: *mut ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
    mut fname: *mut ::core::ffi::c_char,
) {
    if Solver == 4 as ::core::ffi::c_int {
        'port_c_scope_7513: {
            TRAN_Output_Trans_HS_Normal(
                comm1,
                SpinP_switch,
                ChemP,
                H,
                iHNL,
                OLP,
                H0,
                atomnum,
                SpeciesNum,
                WhatSpecies,
                Spe_Total_CNO,
                FNAN,
                natn,
                ncn,
                G2ID,
                atv_ijk,
                Max_FSNAN,
                ScaleSize,
                F_G2M,
                TCpyCell,
                List_YOUSO,
                filepath,
                filename,
                fname,
            );
        }
    } else if CGlobals::TRAN_output_TranMain == 1 as ::core::ffi::c_int {
        'port_c_scope_7516: {
            TRAN_Output_Trans_HS_Direct(
                comm1,
                SpinP_switch,
                ChemP,
                H,
                iHNL,
                OLP,
                H0,
                atomnum,
                SpeciesNum,
                WhatSpecies,
                Spe_Total_CNO,
                FNAN,
                natn,
                ncn,
                G2ID,
                atv_ijk,
                Max_FSNAN,
                ScaleSize,
                F_G2M,
                TCpyCell,
                List_YOUSO,
                filepath,
                filename,
                fname,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Output_Trans_HS_Normal(
    mut comm1: MPI_Comm,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP: ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut SpeciesNum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut G2ID: *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut Max_FSNAN: ::core::ffi::c_int,
    mut ScaleSize: ::core::ffi::c_double,
    mut F_G2M: *mut ::core::ffi::c_int,
    mut TCpyCell: ::core::ffi::c_int,
    mut List_YOUSO: *mut ::core::ffi::c_int,
    mut filepath: *mut ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
    mut fname: *mut ::core::ffi::c_char,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut v: [::core::ffi::c_double; 20] = [0.; 20];
    let mut iv: [::core::ffi::c_int; 20] = [0; 20];
    let mut ia_vec: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut vsize: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut v1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut name: [::core::ffi::c_char; 100] = [0; 100];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut status: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_14498: {
            printf(b"<TRAN_Output_Trans_HS>\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    if myid == Host_ID {
        'port_c_scope_14428: {
            sprintf(
                &raw mut name as *mut ::core::ffi::c_char,
                b"%s%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
                fname,
            );
            fp = fopen(
                &raw mut name as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp.is_null() {
                'port_c_scope_14432: {
                    printf(
                        b"cannot open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut name as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"in TRAN_Output_Trans_HS\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if myid == Host_ID {
        'port_c_scope_14108: {
            i = 0 as ::core::ffi::c_int;
            let fresh18 = i;
            i = i + 1;
            iv[fresh18 as usize] = SpinP_switch;
            let fresh19 = i;
            i = i + 1;
            iv[fresh19 as usize] = CGlobals::NUM_c;
            let fresh20 = i;
            i = i + 1;
            iv[fresh20 as usize] = CGlobals::NUM_e[0 as ::core::ffi::c_int as usize];
            let fresh21 = i;
            i = i + 1;
            iv[fresh21 as usize] = CGlobals::NUM_e[1 as ::core::ffi::c_int as usize];
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                i as size_t,
                fp,
            );
            i = 0 as ::core::ffi::c_int;
            let fresh22 = i;
            i = i + 1;
            v[fresh22 as usize] = ChemP;
            let fresh23 = i;
            i = i + 1;
            v[fresh23 as usize] = CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize];
            let fresh24 = i;
            i = i + 1;
            v[fresh24 as usize] = CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize];
            fwrite(
                &raw mut v as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                i as size_t,
                fp,
            );
            iv[0 as ::core::ffi::c_int as usize] = CGlobals::tran_bias_apply;
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            i = 0 as ::core::ffi::c_int;
            let fresh25 = i;
            i = i + 1;
            iv[fresh25 as usize] = atomnum;
            let fresh26 = i;
            i = i + 1;
            iv[fresh26 as usize] = CGlobals::atomnum_e[0 as ::core::ffi::c_int as usize];
            let fresh27 = i;
            i = i + 1;
            iv[fresh27 as usize] = CGlobals::atomnum_e[1 as ::core::ffi::c_int as usize];
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                i as size_t,
                fp,
            );
            i = 0 as ::core::ffi::c_int;
            let fresh28 = i;
            i = i + 1;
            iv[fresh28 as usize] = SpeciesNum;
            let fresh29 = i;
            i = i + 1;
            iv[fresh29 as usize] = CGlobals::SpeciesNum_e[0 as ::core::ffi::c_int as usize];
            let fresh30 = i;
            i = i + 1;
            iv[fresh30 as usize] = CGlobals::SpeciesNum_e[1 as ::core::ffi::c_int as usize];
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                i as size_t,
                fp,
            );
            i = 0 as ::core::ffi::c_int;
            let fresh31 = i;
            i = i + 1;
            iv[fresh31 as usize] = TCpyCell;
            let fresh32 = i;
            i = i + 1;
            iv[fresh32 as usize] = CGlobals::TCpyCell_e[0 as ::core::ffi::c_int as usize];
            let fresh33 = i;
            i = i + 1;
            iv[fresh33 as usize] = CGlobals::TCpyCell_e[1 as ::core::ffi::c_int as usize];
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                i as size_t,
                fp,
            );
            fwrite(
                CGlobals::TRAN_region as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            fwrite(
                CGlobals::TRAN_Original_Id as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
        }
    }
    if myid == Host_ID {
        'port_c_scope_13872: {
            fwrite(
                WhatSpecies as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            fwrite(
                Spe_Total_CNO as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                SpeciesNum as size_t,
                fp,
            );
            fwrite(
                FNAN as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            fwrite(
                &raw mut Max_FSNAN as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            fwrite(
                &raw mut ScaleSize as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp,
            );
            size1 = (Max_FSNAN as ::core::ffi::c_double * ScaleSize
                + 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            'port_c_scope_13879: {
                i = 0 as ::core::ffi::c_int;
                while i <= atomnum {
                    'port_c_scope_14003: {
                        fwrite(
                            *natn.offset(i as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_13880: {
                i = 0 as ::core::ffi::c_int;
                while i <= atomnum {
                    'port_c_scope_13974: {
                        fwrite(
                            *ncn.offset(i as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                    }
                    i += 1;
                }
            }
            size1 = (TCpyCell + 1 as ::core::ffi::c_int) * 4 as ::core::ffi::c_int;
            ia_vec = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(size1 as size_t),
            ) as *mut ::core::ffi::c_int;
            id = 0 as ::core::ffi::c_int;
            'port_c_scope_13884: {
                i = 0 as ::core::ffi::c_int;
                while i < TCpyCell + 1 as ::core::ffi::c_int {
                    'port_c_scope_13908: {
                        'port_c_scope_13909: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_13913: {
                                    let fresh34 = id;
                                    id = id + 1;
                                    *ia_vec.offset(fresh34 as isize) =
                                        *(*atv_ijk.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fwrite(
                ia_vec as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                size1 as size_t,
                fp,
            );
            free(ia_vec as *mut ::core::ffi::c_void);
        }
    }
    v1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(*List_YOUSO.offset(8 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*List_YOUSO.offset(7 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*List_YOUSO.offset(7 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_11458: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_13474: {
                let mut m: ::core::ffi::c_int = 0;
                let mut ID: ::core::ffi::c_int = 0;
                'port_c_scope_13476: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= atomnum {
                        'port_c_scope_13480: {
                            Mc_AN = *F_G2M.offset(Gc_AN as isize);
                            ID = *G2ID.offset(Gc_AN as isize);
                            Cwan = *WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                            if myid == ID {
                                'port_c_scope_13493: {
                                    vsize = 0 as ::core::ffi::c_int;
                                    'port_c_scope_13579: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_13675: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_13736: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_13737: {
                                                        Gh_AN = *(*natn.offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                        Hwan = *WhatSpecies.offset(Gh_AN as isize);
                                                        tno1 = *Spe_Total_CNO.offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_13677: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_13681: {
                                                            'port_c_scope_13682: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_13686: {
                                                                        *v1.offset(
                                                                            vsize as isize,
                                                                        ) = *(*(*(*(*OLP
                                                                            .offset(k as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        vsize += 1;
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
                                    if myid != Host_ID {
                                        'port_c_scope_13582: {
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                &raw mut vsize as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                v1.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                vsize,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                        }
                                    } else {
                                        'port_c_scope_13583: {
                                            fwrite(
                                                v1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                vsize as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_13496: {
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        &raw mut vsize as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        v1.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        vsize,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    fwrite(
                                        v1 as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        vsize as size_t,
                                        fp,
                                    );
                                }
                            }
                            MPI_Barrier(comm1);
                        }
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_11459: {
        k = 0 as ::core::ffi::c_int;
        while k <= SpinP_switch {
            'port_c_scope_13102: {
                let mut ID: ::core::ffi::c_int = 0;
                'port_c_scope_13104: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= atomnum {
                        'port_c_scope_13108: {
                            ID = *G2ID.offset(Gc_AN as isize);
                            Mc_AN = *F_G2M.offset(Gc_AN as isize);
                            Cwan = *WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                            if myid == ID {
                                'port_c_scope_13121: {
                                    vsize = 0 as ::core::ffi::c_int;
                                    'port_c_scope_13207: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_13303: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_13364: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_13365: {
                                                        Gh_AN = *(*natn.offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                        Hwan = *WhatSpecies.offset(Gh_AN as isize);
                                                        tno1 = *Spe_Total_CNO.offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_13305: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_13309: {
                                                            'port_c_scope_13310: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_13314: {
                                                                        *v1.offset(
                                                                            vsize as isize,
                                                                        ) = *(*(*(*(*H
                                                                            .offset(k as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        vsize += 1;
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
                                    if myid != Host_ID {
                                        'port_c_scope_13210: {
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                &raw mut vsize as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                v1.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                vsize,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                        }
                                    } else {
                                        'port_c_scope_13211: {
                                            fwrite(
                                                v1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                vsize as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_13124: {
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        &raw mut vsize as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        v1.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        vsize,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    fwrite(
                                        v1 as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        vsize as size_t,
                                        fp,
                                    );
                                }
                            }
                            MPI_Barrier(comm1);
                        }
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_12723: {
            'port_c_scope_12724: {
                k = 0 as ::core::ffi::c_int;
                while k <= 2 as ::core::ffi::c_int {
                    'port_c_scope_12728: {
                        let mut ID: ::core::ffi::c_int = 0;
                        'port_c_scope_12730: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= atomnum {
                                'port_c_scope_12734: {
                                    ID = *G2ID.offset(Gc_AN as isize);
                                    Mc_AN = *F_G2M.offset(Gc_AN as isize);
                                    Cwan = *WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                                    if myid == ID {
                                        'port_c_scope_12747: {
                                            vsize = 0 as ::core::ffi::c_int;
                                            'port_c_scope_12833: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                                    'port_c_scope_12929: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_12990: {
                                                                tno1 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_12991: {
                                                                Gh_AN = *(*natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno1 = *Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_12931: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_12935: {
                                                                    'port_c_scope_12936: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno1 {
                                                                            'port_c_scope_12940: {
                                                                                *v1.offset(vsize as isize) = *(*(*(*(*iHNL
                                                                                    .offset(k as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                                vsize += 1;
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
                                            if myid != Host_ID {
                                                'port_c_scope_12836: {
                                                    tag = 999 as ::core::ffi::c_int;
                                                    MPI_Isend(
                                                        &raw mut vsize
                                                            as *const ::core::ffi::c_void,
                                                        1 as ::core::ffi::c_int,
                                                        &raw mut CGlobals::ompi_mpi_int
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        Host_ID,
                                                        tag,
                                                        comm1,
                                                        &raw mut request,
                                                    );
                                                    MPI_Wait(&raw mut request, &raw mut status);
                                                    tag = 999 as ::core::ffi::c_int;
                                                    MPI_Isend(
                                                        v1.offset(0 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double
                                                            as *const ::core::ffi::c_void,
                                                        vsize,
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        Host_ID,
                                                        tag,
                                                        comm1,
                                                        &raw mut request,
                                                    );
                                                    MPI_Wait(&raw mut request, &raw mut status);
                                                }
                                            } else {
                                                'port_c_scope_12837: {
                                                    fwrite(
                                                        v1 as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        )
                                                            as size_t,
                                                        vsize as size_t,
                                                        fp,
                                                    );
                                                }
                                            }
                                        }
                                    } else if ID != myid && myid == Host_ID {
                                        'port_c_scope_12750: {
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Recv(
                                                &raw mut vsize as *mut ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                ID,
                                                tag,
                                                comm1,
                                                &raw mut status,
                                            );
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Recv(
                                                v1.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *mut ::core::ffi::c_void,
                                                vsize,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                ID,
                                                tag,
                                                comm1,
                                                &raw mut status,
                                            );
                                            fwrite(
                                                v1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                vsize as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                    MPI_Barrier(comm1);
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
    'port_c_scope_11461: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_12340: {
                let mut m: ::core::ffi::c_int = 0;
                let mut ID: ::core::ffi::c_int = 0;
                'port_c_scope_12342: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= atomnum {
                        'port_c_scope_12346: {
                            Mc_AN = *F_G2M.offset(Gc_AN as isize);
                            ID = *G2ID.offset(Gc_AN as isize);
                            Cwan = *WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                            if myid == ID {
                                'port_c_scope_12359: {
                                    vsize = 0 as ::core::ffi::c_int;
                                    'port_c_scope_12449: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_12546: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_12611: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_12612: {
                                                        Gh_AN = *(*natn.offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                        Hwan = *WhatSpecies.offset(Gh_AN as isize);
                                                        tno1 = *Spe_Total_CNO.offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_12548: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_12552: {
                                                            'port_c_scope_12553: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_12557: {
                                                                        *v1.offset(
                                                                            vsize as isize,
                                                                        ) = *(*(*(*(*H0
                                                                            .offset(k as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        vsize += 1;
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
                                    if myid != Host_ID {
                                        'port_c_scope_12452: {
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                &raw mut vsize as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                v1.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                vsize,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                        }
                                    } else {
                                        'port_c_scope_12453: {
                                            fwrite(
                                                v1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                vsize as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_12362: {
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        &raw mut vsize as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        v1.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        vsize,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    fwrite(
                                        v1 as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        vsize as size_t,
                                        fp,
                                    );
                                }
                            }
                            MPI_Barrier(comm1);
                        }
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    free(v1 as *mut ::core::ffi::c_void);
    if myid == Host_ID {
        'port_c_scope_11479: {
            'port_c_scope_11480: {
                iside = 0 as ::core::ffi::c_int;
                while iside <= 1 as ::core::ffi::c_int {
                    'port_c_scope_11484: {
                        fwrite(
                            CGlobals::WhatSpecies_e[iside as usize] as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int)
                                as size_t,
                            fp,
                        );
                        fwrite(
                            CGlobals::Spe_Total_CNO_e[iside as usize] as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            CGlobals::SpeciesNum_e[iside as usize] as size_t,
                            fp,
                        );
                        fwrite(
                            CGlobals::FNAN_e[iside as usize] as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int)
                                as size_t,
                            fp,
                        );
                        fwrite(
                            (&raw mut CGlobals::Max_FSNAN_e as *mut ::core::ffi::c_int)
                                .offset(iside as isize)
                                as *mut ::core::ffi::c_int
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            1 as size_t,
                            fp,
                        );
                        fwrite(
                            (&raw mut CGlobals::ScaleSize_e as *mut ::core::ffi::c_double)
                                .offset(iside as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            1 as size_t,
                            fp,
                        );
                        size1 = (CGlobals::Max_FSNAN_e[iside as usize] as ::core::ffi::c_double
                            * CGlobals::ScaleSize_e[iside as usize]
                            + 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                        'port_c_scope_11491: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_12167: {
                                    fwrite(
                                        *CGlobals::natn_e[iside as usize].offset(i as isize)
                                            as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        size1 as size_t,
                                        fp,
                                    );
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_11492: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum_e[iside as usize] {
                                'port_c_scope_12129: {
                                    fwrite(
                                        *CGlobals::ncn_e[iside as usize].offset(i as isize)
                                            as *const ::core::ffi::c_void,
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
                        id = 0 as ::core::ffi::c_int;
                        'port_c_scope_11496: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TCpyCell_e[iside as usize] + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_12047: {
                                    'port_c_scope_12048: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_12052: {
                                                let fresh35 = id;
                                                id = id + 1;
                                                *ia_vec.offset(fresh35 as isize) =
                                                    *(*CGlobals::atv_ijk_e[iside as usize]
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
                        fwrite(
                            ia_vec as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                        free(ia_vec as *mut ::core::ffi::c_void);
                        'port_c_scope_11499: {
                            k = 0 as ::core::ffi::c_int;
                            while k < 4 as ::core::ffi::c_int {
                                'port_c_scope_11862: {
                                    'port_c_scope_11863: {
                                        GA_AN = 1 as ::core::ffi::c_int;
                                        while GA_AN <= CGlobals::atomnum_e[iside as usize] {
                                            'port_c_scope_11867: {
                                                wanA = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(GA_AN as isize);
                                                tnoA = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(wanA as isize);
                                                'port_c_scope_11870: {
                                                    LB_AN = 0 as ::core::ffi::c_int;
                                                    while LB_AN
                                                        <= *CGlobals::FNAN_e[iside as usize]
                                                            .offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_11874: {
                                                            GB_AN = *(*CGlobals::natn_e
                                                                [iside as usize]
                                                                .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize);
                                                            wanB = *CGlobals::WhatSpecies_e
                                                                [iside as usize]
                                                                .offset(GB_AN as isize);
                                                            tnoB = *CGlobals::Spe_Total_CNO_e
                                                                [iside as usize]
                                                                .offset(wanB as isize);
                                                            'port_c_scope_11878: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tnoA {
                                                                    'port_c_scope_11882: {
                                                                        fwrite(
                                                                            *(*(*(*CGlobals::OLP_e[iside as usize].offset(k as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize) as *const ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            tnoB as size_t,
                                                                            fp,
                                                                        );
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
                                k += 1;
                            }
                        }
                        'port_c_scope_11500: {
                            k = 0 as ::core::ffi::c_int;
                            while k <= SpinP_switch {
                                'port_c_scope_11696: {
                                    'port_c_scope_11697: {
                                        GA_AN = 1 as ::core::ffi::c_int;
                                        while GA_AN <= CGlobals::atomnum_e[iside as usize] {
                                            'port_c_scope_11701: {
                                                wanA = *CGlobals::WhatSpecies_e[iside as usize]
                                                    .offset(GA_AN as isize);
                                                tnoA = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                    .offset(wanA as isize);
                                                'port_c_scope_11704: {
                                                    LB_AN = 0 as ::core::ffi::c_int;
                                                    while LB_AN
                                                        <= *CGlobals::FNAN_e[iside as usize]
                                                            .offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_11708: {
                                                            GB_AN = *(*CGlobals::natn_e
                                                                [iside as usize]
                                                                .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize);
                                                            wanB = *CGlobals::WhatSpecies_e
                                                                [iside as usize]
                                                                .offset(GB_AN as isize);
                                                            tnoB = *CGlobals::Spe_Total_CNO_e
                                                                [iside as usize]
                                                                .offset(wanB as isize);
                                                            'port_c_scope_11712: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tnoA {
                                                                    'port_c_scope_11716: {
                                                                        fwrite(
                                                                            *(*(*(*CGlobals::H_e[iside as usize].offset(k as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize) as *const ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            tnoB as size_t,
                                                                            fp,
                                                                        );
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
                                k += 1;
                            }
                        }
                        if SpinP_switch == 3 as ::core::ffi::c_int {
                            'port_c_scope_11503: {
                                'port_c_scope_11504: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= 2 as ::core::ffi::c_int {
                                        'port_c_scope_11508: {
                                            'port_c_scope_11509: {
                                                GA_AN = 1 as ::core::ffi::c_int;
                                                while GA_AN <= CGlobals::atomnum_e[iside as usize] {
                                                    'port_c_scope_11513: {
                                                        wanA = *CGlobals::WhatSpecies_e
                                                            [iside as usize]
                                                            .offset(GA_AN as isize);
                                                        tnoA = *CGlobals::Spe_Total_CNO_e
                                                            [iside as usize]
                                                            .offset(wanA as isize);
                                                        'port_c_scope_11516: {
                                                            LB_AN = 0 as ::core::ffi::c_int;
                                                            while LB_AN
                                                                <= *CGlobals::FNAN_e[iside as usize]
                                                                    .offset(GA_AN as isize)
                                                            {
                                                                'port_c_scope_11520: {
                                                                    GB_AN = *(*CGlobals::natn_e
                                                                        [iside as usize]
                                                                        .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize);
                                                                    wanB = *CGlobals::WhatSpecies_e
                                                                        [iside as usize]
                                                                        .offset(GB_AN as isize);
                                                                    tnoB =
                                                                        *CGlobals::Spe_Total_CNO_e
                                                                            [iside as usize]
                                                                            .offset(wanB as isize);
                                                                    'port_c_scope_11524: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tnoA {
                                                                            'port_c_scope_11528: {
                                                                                fwrite(
                                                                                    *(*(*(*CGlobals::iHNL_e[iside as usize].offset(k as isize))
                                                                                        .offset(GA_AN as isize))
                                                                                        .offset(LB_AN as isize))
                                                                                        .offset(i as isize) as *const ::core::ffi::c_void,
                                                                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                    tnoB as size_t,
                                                                                    fp,
                                                                                );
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
                                        k += 1;
                                    }
                                }
                            }
                        }
                    }
                    iside += 1;
                }
            }
        }
    }
    if myid == Host_ID {
        'port_c_scope_11466: {
            fclose(fp);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Output_Trans_HS_Direct(
    mut comm1: MPI_Comm,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP: ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut SpeciesNum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut G2ID: *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut Max_FSNAN: ::core::ffi::c_int,
    mut ScaleSize: ::core::ffi::c_double,
    mut F_G2M: *mut ::core::ffi::c_int,
    mut TCpyCell: ::core::ffi::c_int,
    mut List_YOUSO: *mut ::core::ffi::c_int,
    mut filepath: *mut ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
    mut fname: *mut ::core::ffi::c_char,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut v: [::core::ffi::c_double; 20] = [0.; 20];
    let mut iv: [::core::ffi::c_int; 20] = [0; 20];
    let mut ia_vec: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut vsize: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut v1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut name: [::core::ffi::c_char; 100] = [0; 100];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut status: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_11320: {
            printf(b"<TRAN_Output_Trans_HS>\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    if myid == Host_ID {
        'port_c_scope_11253: {
            sprintf(
                &raw mut name as *mut ::core::ffi::c_char,
                b"%s%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
                fname,
            );
            fp = fopen(
                &raw mut name as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp.is_null() {
                'port_c_scope_11257: {
                    printf(
                        b"cannot open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut name as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"in TRAN_Output_Trans_HS\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if myid == Host_ID {
        'port_c_scope_10845: {
            CGlobals::NUM_c = 0 as ::core::ffi::c_int;
            'port_c_scope_10847: {
                k = 1 as ::core::ffi::c_int;
                while k <= atomnum {
                    'port_c_scope_11218: {
                        wanA = *WhatSpecies.offset(k as isize);
                        CGlobals::NUM_c += *Spe_Total_CNO.offset(wanA as isize);
                    }
                    k += 1;
                }
            }
            if SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_11204: {
                    CGlobals::NUM_c = CGlobals::NUM_c * 2 as ::core::ffi::c_int;
                }
            }
            i = 0 as ::core::ffi::c_int;
            let fresh0 = i;
            i = i + 1;
            iv[fresh0 as usize] = SpinP_switch;
            let fresh1 = i;
            i = i + 1;
            iv[fresh1 as usize] = CGlobals::NUM_c;
            let fresh2 = i;
            i = i + 1;
            iv[fresh2 as usize] = CGlobals::NUM_c;
            let fresh3 = i;
            i = i + 1;
            iv[fresh3 as usize] = CGlobals::NUM_c;
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                i as size_t,
                fp,
            );
            i = 0 as ::core::ffi::c_int;
            let fresh4 = i;
            i = i + 1;
            v[fresh4 as usize] = ChemP;
            let fresh5 = i;
            i = i + 1;
            v[fresh5 as usize] = ChemP;
            let fresh6 = i;
            i = i + 1;
            v[fresh6 as usize] = ChemP;
            fwrite(
                &raw mut v as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                i as size_t,
                fp,
            );
            CGlobals::tran_bias_apply = 1 as ::core::ffi::c_int;
            iv[0 as ::core::ffi::c_int as usize] = CGlobals::tran_bias_apply;
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            i = 0 as ::core::ffi::c_int;
            let fresh7 = i;
            i = i + 1;
            iv[fresh7 as usize] = atomnum;
            let fresh8 = i;
            i = i + 1;
            iv[fresh8 as usize] = atomnum;
            let fresh9 = i;
            i = i + 1;
            iv[fresh9 as usize] = atomnum;
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                i as size_t,
                fp,
            );
            i = 0 as ::core::ffi::c_int;
            let fresh10 = i;
            i = i + 1;
            iv[fresh10 as usize] = SpeciesNum;
            let fresh11 = i;
            i = i + 1;
            iv[fresh11 as usize] = SpeciesNum;
            let fresh12 = i;
            i = i + 1;
            iv[fresh12 as usize] = SpeciesNum;
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                i as size_t,
                fp,
            );
            i = 0 as ::core::ffi::c_int;
            let fresh13 = i;
            i = i + 1;
            iv[fresh13 as usize] = TCpyCell;
            let fresh14 = i;
            i = i + 1;
            iv[fresh14 as usize] = TCpyCell;
            let fresh15 = i;
            i = i + 1;
            iv[fresh15 as usize] = TCpyCell;
            fwrite(
                &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                i as size_t,
                fp,
            );
            ia_vec = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_10879: {
                k = 1 as ::core::ffi::c_int;
                while k <= atomnum {
                    'port_c_scope_10942: {
                        *ia_vec.offset(k as isize) = 6 as ::core::ffi::c_int;
                    }
                    k += 1;
                }
            }
            fwrite(
                ia_vec as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            'port_c_scope_10881: {
                k = 1 as ::core::ffi::c_int;
                while k <= atomnum {
                    'port_c_scope_10907: {
                        *ia_vec.offset(k as isize) = k;
                    }
                    k += 1;
                }
            }
            fwrite(
                ia_vec as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            free(ia_vec as *mut ::core::ffi::c_void);
        }
    }
    if myid == Host_ID {
        'port_c_scope_10609: {
            fwrite(
                WhatSpecies as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            fwrite(
                Spe_Total_CNO as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                SpeciesNum as size_t,
                fp,
            );
            fwrite(
                FNAN as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                (atomnum + 1 as ::core::ffi::c_int) as size_t,
                fp,
            );
            fwrite(
                &raw mut Max_FSNAN as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            fwrite(
                &raw mut ScaleSize as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp,
            );
            size1 = (Max_FSNAN as ::core::ffi::c_double * ScaleSize
                + 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            'port_c_scope_10616: {
                i = 0 as ::core::ffi::c_int;
                while i <= atomnum {
                    'port_c_scope_10740: {
                        fwrite(
                            *natn.offset(i as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_10617: {
                i = 0 as ::core::ffi::c_int;
                while i <= atomnum {
                    'port_c_scope_10711: {
                        fwrite(
                            *ncn.offset(i as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                    }
                    i += 1;
                }
            }
            size1 = (TCpyCell + 1 as ::core::ffi::c_int) * 4 as ::core::ffi::c_int;
            ia_vec = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(size1 as size_t),
            ) as *mut ::core::ffi::c_int;
            id = 0 as ::core::ffi::c_int;
            'port_c_scope_10621: {
                i = 0 as ::core::ffi::c_int;
                while i < TCpyCell + 1 as ::core::ffi::c_int {
                    'port_c_scope_10645: {
                        'port_c_scope_10646: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_10650: {
                                    let fresh16 = id;
                                    id = id + 1;
                                    *ia_vec.offset(fresh16 as isize) =
                                        *(*atv_ijk.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fwrite(
                ia_vec as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                size1 as size_t,
                fp,
            );
            free(ia_vec as *mut ::core::ffi::c_void);
        }
    }
    v1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(*List_YOUSO.offset(8 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*List_YOUSO.offset(7 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*List_YOUSO.offset(7 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_7619: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_10211: {
                let mut m: ::core::ffi::c_int = 0;
                let mut ID: ::core::ffi::c_int = 0;
                'port_c_scope_10213: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= atomnum {
                        'port_c_scope_10217: {
                            Mc_AN = *F_G2M.offset(Gc_AN as isize);
                            ID = *G2ID.offset(Gc_AN as isize);
                            Cwan = *WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                            if myid == ID {
                                'port_c_scope_10230: {
                                    vsize = 0 as ::core::ffi::c_int;
                                    'port_c_scope_10316: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_10412: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_10473: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_10474: {
                                                        Gh_AN = *(*natn.offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                        Hwan = *WhatSpecies.offset(Gh_AN as isize);
                                                        tno1 = *Spe_Total_CNO.offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_10414: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_10418: {
                                                            'port_c_scope_10419: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_10423: {
                                                                        *v1.offset(
                                                                            vsize as isize,
                                                                        ) = *(*(*(*(*OLP
                                                                            .offset(k as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        vsize += 1;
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
                                    if myid != Host_ID {
                                        'port_c_scope_10319: {
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                &raw mut vsize as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                v1.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                vsize,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                        }
                                    } else {
                                        'port_c_scope_10320: {
                                            fwrite(
                                                v1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                vsize as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_10233: {
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        &raw mut vsize as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        v1.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        vsize,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    fwrite(
                                        v1 as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        vsize as size_t,
                                        fp,
                                    );
                                }
                            }
                            MPI_Barrier(comm1);
                        }
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_7620: {
        k = 0 as ::core::ffi::c_int;
        while k <= SpinP_switch {
            'port_c_scope_9839: {
                let mut ID: ::core::ffi::c_int = 0;
                'port_c_scope_9841: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= atomnum {
                        'port_c_scope_9845: {
                            ID = *G2ID.offset(Gc_AN as isize);
                            Mc_AN = *F_G2M.offset(Gc_AN as isize);
                            Cwan = *WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                            if myid == ID {
                                'port_c_scope_9858: {
                                    vsize = 0 as ::core::ffi::c_int;
                                    'port_c_scope_9944: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_10040: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_10101: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_10102: {
                                                        Gh_AN = *(*natn.offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                        Hwan = *WhatSpecies.offset(Gh_AN as isize);
                                                        tno1 = *Spe_Total_CNO.offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_10042: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_10046: {
                                                            'port_c_scope_10047: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_10051: {
                                                                        *v1.offset(
                                                                            vsize as isize,
                                                                        ) = *(*(*(*(*H
                                                                            .offset(k as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        vsize += 1;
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
                                    if myid != Host_ID {
                                        'port_c_scope_9947: {
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                &raw mut vsize as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                v1.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                vsize,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                        }
                                    } else {
                                        'port_c_scope_9948: {
                                            fwrite(
                                                v1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                vsize as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_9861: {
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        &raw mut vsize as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        v1.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        vsize,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    fwrite(
                                        v1 as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        vsize as size_t,
                                        fp,
                                    );
                                }
                            }
                            MPI_Barrier(comm1);
                        }
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_9460: {
            'port_c_scope_9461: {
                k = 0 as ::core::ffi::c_int;
                while k <= 2 as ::core::ffi::c_int {
                    'port_c_scope_9465: {
                        let mut ID: ::core::ffi::c_int = 0;
                        'port_c_scope_9467: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= atomnum {
                                'port_c_scope_9471: {
                                    ID = *G2ID.offset(Gc_AN as isize);
                                    Mc_AN = *F_G2M.offset(Gc_AN as isize);
                                    Cwan = *WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                                    if myid == ID {
                                        'port_c_scope_9484: {
                                            vsize = 0 as ::core::ffi::c_int;
                                            'port_c_scope_9570: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                                    'port_c_scope_9666: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_9727: {
                                                                tno1 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_9728: {
                                                                Gh_AN = *(*natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno1 = *Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_9668: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_9672: {
                                                                    'port_c_scope_9673: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno1 {
                                                                            'port_c_scope_9677: {
                                                                                *v1.offset(vsize as isize) = *(*(*(*(*iHNL
                                                                                    .offset(k as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                                vsize += 1;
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
                                            if myid != Host_ID {
                                                'port_c_scope_9573: {
                                                    tag = 999 as ::core::ffi::c_int;
                                                    MPI_Isend(
                                                        &raw mut vsize
                                                            as *const ::core::ffi::c_void,
                                                        1 as ::core::ffi::c_int,
                                                        &raw mut CGlobals::ompi_mpi_int
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        Host_ID,
                                                        tag,
                                                        comm1,
                                                        &raw mut request,
                                                    );
                                                    MPI_Wait(&raw mut request, &raw mut status);
                                                    tag = 999 as ::core::ffi::c_int;
                                                    MPI_Isend(
                                                        v1.offset(0 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double
                                                            as *const ::core::ffi::c_void,
                                                        vsize,
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        Host_ID,
                                                        tag,
                                                        comm1,
                                                        &raw mut request,
                                                    );
                                                    MPI_Wait(&raw mut request, &raw mut status);
                                                }
                                            } else {
                                                'port_c_scope_9574: {
                                                    fwrite(
                                                        v1 as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        )
                                                            as size_t,
                                                        vsize as size_t,
                                                        fp,
                                                    );
                                                }
                                            }
                                        }
                                    } else if ID != myid && myid == Host_ID {
                                        'port_c_scope_9487: {
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Recv(
                                                &raw mut vsize as *mut ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                ID,
                                                tag,
                                                comm1,
                                                &raw mut status,
                                            );
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Recv(
                                                v1.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *mut ::core::ffi::c_void,
                                                vsize,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                ID,
                                                tag,
                                                comm1,
                                                &raw mut status,
                                            );
                                            fwrite(
                                                v1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                vsize as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                    MPI_Barrier(comm1);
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
    'port_c_scope_7622: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_9090: {
                let mut m: ::core::ffi::c_int = 0;
                let mut ID: ::core::ffi::c_int = 0;
                'port_c_scope_9092: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= atomnum {
                        'port_c_scope_9096: {
                            Mc_AN = *F_G2M.offset(Gc_AN as isize);
                            ID = *G2ID.offset(Gc_AN as isize);
                            Cwan = *WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                            if myid == ID {
                                'port_c_scope_9109: {
                                    vsize = 0 as ::core::ffi::c_int;
                                    'port_c_scope_9195: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_9291: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_9352: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_9353: {
                                                        Gh_AN = *(*natn.offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                        Hwan = *WhatSpecies.offset(Gh_AN as isize);
                                                        tno1 = *Spe_Total_CNO.offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_9293: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_9297: {
                                                            'port_c_scope_9298: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_9302: {
                                                                        *v1.offset(
                                                                            vsize as isize,
                                                                        ) = *(*(*(*(*H0
                                                                            .offset(k as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        vsize += 1;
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
                                    if myid != Host_ID {
                                        'port_c_scope_9198: {
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                &raw mut vsize as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                            tag = 999 as ::core::ffi::c_int;
                                            MPI_Isend(
                                                v1.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                vsize,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                comm1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut status);
                                        }
                                    } else {
                                        'port_c_scope_9199: {
                                            fwrite(
                                                v1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                vsize as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_9112: {
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        &raw mut vsize as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    tag = 999 as ::core::ffi::c_int;
                                    MPI_Recv(
                                        v1.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        vsize,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        comm1,
                                        &raw mut status,
                                    );
                                    fwrite(
                                        v1 as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        vsize as size_t,
                                        fp,
                                    );
                                }
                            }
                            MPI_Barrier(comm1);
                        }
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    free(v1 as *mut ::core::ffi::c_void);
    'port_c_scope_7624: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_7644: {
                if myid == Host_ID {
                    'port_c_scope_8835: {
                        fwrite(
                            WhatSpecies as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (atomnum + 1 as ::core::ffi::c_int) as size_t,
                            fp,
                        );
                        fwrite(
                            Spe_Total_CNO as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            SpeciesNum as size_t,
                            fp,
                        );
                        fwrite(
                            FNAN as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (atomnum + 1 as ::core::ffi::c_int) as size_t,
                            fp,
                        );
                        fwrite(
                            &raw mut Max_FSNAN as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            1 as size_t,
                            fp,
                        );
                        fwrite(
                            &raw mut ScaleSize as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            1 as size_t,
                            fp,
                        );
                        size1 = (Max_FSNAN as ::core::ffi::c_double * ScaleSize
                            + 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                        'port_c_scope_8842: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= atomnum {
                                'port_c_scope_8969: {
                                    fwrite(
                                        *natn.offset(i as isize) as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        size1 as size_t,
                                        fp,
                                    );
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_8843: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= atomnum {
                                'port_c_scope_8940: {
                                    fwrite(
                                        *ncn.offset(i as isize) as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        size1 as size_t,
                                        fp,
                                    );
                                }
                                i += 1;
                            }
                        }
                        size1 = (TCpyCell + 1 as ::core::ffi::c_int) * 4 as ::core::ffi::c_int;
                        ia_vec = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(size1 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        id = 0 as ::core::ffi::c_int;
                        'port_c_scope_8847: {
                            i = 0 as ::core::ffi::c_int;
                            while i < TCpyCell + 1 as ::core::ffi::c_int {
                                'port_c_scope_8873: {
                                    'port_c_scope_8874: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_8878: {
                                                let fresh17 = id;
                                                id = id + 1;
                                                *ia_vec.offset(fresh17 as isize) = *(*atv_ijk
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
                        fwrite(
                            ia_vec as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            size1 as size_t,
                            fp,
                        );
                        free(ia_vec as *mut ::core::ffi::c_void);
                    }
                }
                v1 =
                    malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                *List_YOUSO.offset(8 as ::core::ffi::c_int as isize) as size_t
                            )
                            .wrapping_mul(
                                *List_YOUSO.offset(7 as ::core::ffi::c_int as isize) as size_t
                            )
                            .wrapping_mul(
                                *List_YOUSO.offset(7 as ::core::ffi::c_int as isize) as size_t
                            ),
                    ) as *mut ::core::ffi::c_double;
                'port_c_scope_7647: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 4 as ::core::ffi::c_int {
                        'port_c_scope_8436: {
                            let mut m: ::core::ffi::c_int = 0;
                            let mut ID: ::core::ffi::c_int = 0;
                            'port_c_scope_8438: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= atomnum {
                                    'port_c_scope_8442: {
                                        Mc_AN = *F_G2M.offset(Gc_AN as isize);
                                        ID = *G2ID.offset(Gc_AN as isize);
                                        Cwan = *WhatSpecies.offset(Gc_AN as isize);
                                        tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                                        if myid == ID {
                                            'port_c_scope_8455: {
                                                vsize = 0 as ::core::ffi::c_int;
                                                'port_c_scope_8541: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                                        'port_c_scope_8637: {
                                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_8698: {
                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_8699: {
                                                                    Gh_AN = *(*natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno1 = *Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                }
                                                            }
                                                            'port_c_scope_8639: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_8643: {
                                                                        'port_c_scope_8644: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno1 {
                                                                                'port_c_scope_8648: {
                                                                                    *v1.offset(vsize as isize) = *(*(*(*(*OLP
                                                                                        .offset(k as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                                    vsize += 1;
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
                                                if myid != Host_ID {
                                                    'port_c_scope_8544: {
                                                        tag = 999 as ::core::ffi::c_int;
                                                        MPI_Isend(
                                                            &raw mut vsize
                                                                as *const ::core::ffi::c_void,
                                                            1 as ::core::ffi::c_int,
                                                            &raw mut CGlobals::ompi_mpi_int
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            Host_ID,
                                                            tag,
                                                            comm1,
                                                            &raw mut request,
                                                        );
                                                        MPI_Wait(&raw mut request, &raw mut status);
                                                        tag = 999 as ::core::ffi::c_int;
                                                        MPI_Isend(
                                                            v1.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                                as *mut ::core::ffi::c_double
                                                                as *const ::core::ffi::c_void,
                                                            vsize,
                                                            &raw mut CGlobals::ompi_mpi_double
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            Host_ID,
                                                            tag,
                                                            comm1,
                                                            &raw mut request,
                                                        );
                                                        MPI_Wait(&raw mut request, &raw mut status);
                                                    }
                                                } else {
                                                    'port_c_scope_8545: {
                                                        fwrite(
                                                            v1 as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            vsize as size_t,
                                                            fp,
                                                        );
                                                    }
                                                }
                                            }
                                        } else if ID != myid && myid == Host_ID {
                                            'port_c_scope_8458: {
                                                tag = 999 as ::core::ffi::c_int;
                                                MPI_Recv(
                                                    &raw mut vsize as *mut ::core::ffi::c_void,
                                                    1 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_int
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID,
                                                    tag,
                                                    comm1,
                                                    &raw mut status,
                                                );
                                                tag = 999 as ::core::ffi::c_int;
                                                MPI_Recv(
                                                    v1.offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    vsize,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID,
                                                    tag,
                                                    comm1,
                                                    &raw mut status,
                                                );
                                                fwrite(
                                                    v1 as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_double>()
                                                        as size_t,
                                                    vsize as size_t,
                                                    fp,
                                                );
                                            }
                                        }
                                        MPI_Barrier(comm1);
                                    }
                                    Gc_AN += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
                'port_c_scope_7648: {
                    k = 0 as ::core::ffi::c_int;
                    while k <= SpinP_switch {
                        'port_c_scope_8064: {
                            let mut ID: ::core::ffi::c_int = 0;
                            'port_c_scope_8066: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= atomnum {
                                    'port_c_scope_8070: {
                                        ID = *G2ID.offset(Gc_AN as isize);
                                        Mc_AN = *F_G2M.offset(Gc_AN as isize);
                                        Cwan = *WhatSpecies.offset(Gc_AN as isize);
                                        tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                                        if myid == ID {
                                            'port_c_scope_8083: {
                                                vsize = 0 as ::core::ffi::c_int;
                                                'port_c_scope_8169: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN <= *FNAN.offset(Gc_AN as isize) {
                                                        'port_c_scope_8265: {
                                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_8326: {
                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_8327: {
                                                                    Gh_AN = *(*natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno1 = *Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                }
                                                            }
                                                            'port_c_scope_8267: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_8271: {
                                                                        'port_c_scope_8272: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno1 {
                                                                                'port_c_scope_8276: {
                                                                                    *v1.offset(vsize as isize) = *(*(*(*(*H.offset(k as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                                    vsize += 1;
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
                                                if myid != Host_ID {
                                                    'port_c_scope_8172: {
                                                        tag = 999 as ::core::ffi::c_int;
                                                        MPI_Isend(
                                                            &raw mut vsize
                                                                as *const ::core::ffi::c_void,
                                                            1 as ::core::ffi::c_int,
                                                            &raw mut CGlobals::ompi_mpi_int
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            Host_ID,
                                                            tag,
                                                            comm1,
                                                            &raw mut request,
                                                        );
                                                        MPI_Wait(&raw mut request, &raw mut status);
                                                        tag = 999 as ::core::ffi::c_int;
                                                        MPI_Isend(
                                                            v1.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                                as *mut ::core::ffi::c_double
                                                                as *const ::core::ffi::c_void,
                                                            vsize,
                                                            &raw mut CGlobals::ompi_mpi_double
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            Host_ID,
                                                            tag,
                                                            comm1,
                                                            &raw mut request,
                                                        );
                                                        MPI_Wait(&raw mut request, &raw mut status);
                                                    }
                                                } else {
                                                    'port_c_scope_8173: {
                                                        fwrite(
                                                            v1 as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            vsize as size_t,
                                                            fp,
                                                        );
                                                    }
                                                }
                                            }
                                        } else if ID != myid && myid == Host_ID {
                                            'port_c_scope_8086: {
                                                tag = 999 as ::core::ffi::c_int;
                                                MPI_Recv(
                                                    &raw mut vsize as *mut ::core::ffi::c_void,
                                                    1 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_int
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID,
                                                    tag,
                                                    comm1,
                                                    &raw mut status,
                                                );
                                                tag = 999 as ::core::ffi::c_int;
                                                MPI_Recv(
                                                    v1.offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    vsize,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID,
                                                    tag,
                                                    comm1,
                                                    &raw mut status,
                                                );
                                                fwrite(
                                                    v1 as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_double>()
                                                        as size_t,
                                                    vsize as size_t,
                                                    fp,
                                                );
                                            }
                                        }
                                        MPI_Barrier(comm1);
                                    }
                                    Gc_AN += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
                if SpinP_switch == 3 as ::core::ffi::c_int {
                    'port_c_scope_7660: {
                        'port_c_scope_7661: {
                            k = 0 as ::core::ffi::c_int;
                            while k <= 2 as ::core::ffi::c_int {
                                'port_c_scope_7665: {
                                    let mut ID: ::core::ffi::c_int = 0;
                                    'port_c_scope_7667: {
                                        Gc_AN = 1 as ::core::ffi::c_int;
                                        while Gc_AN <= atomnum {
                                            'port_c_scope_7671: {
                                                ID = *G2ID.offset(Gc_AN as isize);
                                                Mc_AN = *F_G2M.offset(Gc_AN as isize);
                                                Cwan = *WhatSpecies.offset(Gc_AN as isize);
                                                tno0 = *Spe_Total_CNO.offset(Cwan as isize);
                                                if myid == ID {
                                                    'port_c_scope_7685: {
                                                        vsize = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_7781: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *FNAN.offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_7880: {
                                                                    if Mc_AN
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_7948: {
                                                                            tno1 = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_7949: {
                                                                            Gh_AN = *(*natn
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                            .offset(h_AN as isize);
                                                                            Hwan = *WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno1 = *Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                        }
                                                                    }
                                                                    'port_c_scope_7882: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_7886: {
                                                                                'port_c_scope_7887: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno1 {
                                                                                        'port_c_scope_7891: {
                                                                                            *v1.offset(vsize as isize) = *(*(*(*(*iHNL
                                                                                                .offset(k as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            vsize += 1;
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
                                                        if myid != Host_ID {
                                                            'port_c_scope_7784: {
                                                                tag = 999 as ::core::ffi::c_int;
                                                                MPI_Isend(
                                                                    &raw mut vsize as *const ::core::ffi::c_void,
                                                                    1 as ::core::ffi::c_int,
                                                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                                                        as MPI_Datatype,
                                                                    Host_ID,
                                                                    tag,
                                                                    comm1,
                                                                    &raw mut request,
                                                                );
                                                                MPI_Wait(
                                                                    &raw mut request,
                                                                    &raw mut status,
                                                                );
                                                                tag = 999 as ::core::ffi::c_int;
                                                                MPI_Isend(
                                                                    v1.offset(0 as ::core::ffi::c_int as isize)
                                                                        as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                                                                    vsize,
                                                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                                                        as MPI_Datatype,
                                                                    Host_ID,
                                                                    tag,
                                                                    comm1,
                                                                    &raw mut request,
                                                                );
                                                                MPI_Wait(
                                                                    &raw mut request,
                                                                    &raw mut status,
                                                                );
                                                            }
                                                        } else {
                                                            'port_c_scope_7785: {
                                                                fwrite(
                                                                    v1 as *const ::core::ffi::c_void,
                                                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                    vsize as size_t,
                                                                    fp,
                                                                );
                                                            }
                                                        }
                                                    }
                                                } else if ID != myid && myid == Host_ID {
                                                    'port_c_scope_7688: {
                                                        tag = 999 as ::core::ffi::c_int;
                                                        MPI_Recv(
                                                            &raw mut vsize
                                                                as *mut ::core::ffi::c_void,
                                                            1 as ::core::ffi::c_int,
                                                            &raw mut CGlobals::ompi_mpi_int
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            ID,
                                                            tag,
                                                            comm1,
                                                            &raw mut status,
                                                        );
                                                        tag = 999 as ::core::ffi::c_int;
                                                        MPI_Recv(
                                                            v1.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                                as *mut ::core::ffi::c_double
                                                                as *mut ::core::ffi::c_void,
                                                            vsize,
                                                            &raw mut CGlobals::ompi_mpi_double
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            ID,
                                                            tag,
                                                            comm1,
                                                            &raw mut status,
                                                        );
                                                        fwrite(
                                                            v1 as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            vsize as size_t,
                                                            fp,
                                                        );
                                                    }
                                                }
                                                MPI_Barrier(comm1);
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
                free(v1 as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_7627: {
            fclose(fp);
        }
    }
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{dcomplex, ompi_predefined_datatype_t, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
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
        pub(super) static mut TRAN_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_skip: ::core::ffi::c_int;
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
        pub(super) static mut Max_FSNAN_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut atomnum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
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
        pub(super) static mut TRAN_GL_Wgt: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Abs: *mut ::core::ffi::c_double;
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
pub struct ompi_request_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}
