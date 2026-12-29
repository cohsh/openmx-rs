// Original source: source/exx_file_eri.c.
// /*----------------------------------------------------------------------
//   exx_file_eri.c
//
//   Coded by M. Toyoda, 25/NOV/2009
// ----------------------------------------------------------------------*/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    #[link_name = "port_fread"]
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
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
    fn EXX_Error(
        msg: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    );
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;

    fn EXX_CacheDir(self_0: *const EXX_t) -> *const ::core::ffi::c_char;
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
pub type EXX_t = EXX_Struct;
pub type MPI_Comm = *mut ompi_communicator_t;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SEEK_CUR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
pub const EXX_PATHLEN: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
unsafe extern "C" fn cachefile_path(
    mut path: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut cachedir: *const ::core::ffi::c_char,
) {
    let mut rank: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::g_exx_mpicomm, &raw mut rank);
    snprintf(
        path,
        len,
        b"%s/eri%03d.dat\0" as *const u8 as *const ::core::ffi::c_char,
        cachedir,
        rank,
    );
}
#[no_mangle]
pub unsafe extern "C" fn EXX_File_ERI_Create(mut exx: *const EXX_t) {
    let mut n: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut path: [::core::ffi::c_char; EXX_PATHLEN as usize] = [0; EXX_PATHLEN as usize];
    let mut sz: size_t = 0;
    cachefile_path(
        &raw mut path as *mut ::core::ffi::c_char,
        EXX_PATHLEN as size_t,
        EXX_CacheDir(exx),
    );
    fp = fopen(
        &raw mut path as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    n = 0 as ::core::ffi::c_int;
    sz = fwrite(
        &raw mut n as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_File_ERI_Write(
    mut exx: *const EXX_t,
    mut eri: *const ::core::ffi::c_double,
    mut iop1: ::core::ffi::c_int,
    mut iop2: ::core::ffi::c_int,
    mut nb1: ::core::ffi::c_int,
    mut nb2: ::core::ffi::c_int,
    mut nb3: ::core::ffi::c_int,
    mut nb4: ::core::ffi::c_int,
    mut nrn: ::core::ffi::c_int,
    mut iRd: *const ::core::ffi::c_int,
) {
    let mut neri: ::core::ffi::c_int = 0;
    let mut nr: ::core::ffi::c_int = 0;
    let mut stat: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut path: [::core::ffi::c_char; EXX_PATHLEN as usize] = [0; EXX_PATHLEN as usize];
    let mut sz: size_t = 0;
    cachefile_path(
        &raw mut path as *mut ::core::ffi::c_char,
        EXX_PATHLEN as size_t,
        EXX_CacheDir(exx),
    );
    fp = fopen(
        &raw mut path as *mut ::core::ffi::c_char,
        b"ab\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    sz = fwrite(
        &raw mut iop1 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fwrite(
        &raw mut iop2 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fwrite(
        &raw mut nb1 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fwrite(
        &raw mut nb2 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fwrite(
        &raw mut nb3 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fwrite(
        &raw mut nb4 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fwrite(
        &raw mut nrn as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fwrite(
        iRd as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        nrn as size_t,
        fp,
    ) as size_t;
    neri = nb1 * nb2 * nb3 * nb4 * nrn;
    sz = fwrite(
        eri as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        neri as size_t,
        fp,
    ) as size_t;
    fclose(fp);
    fp = fopen(
        &raw mut path as *mut ::core::ffi::c_char,
        b"r+b\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    fseek(fp, 0 as ::core::ffi::c_long, SEEK_SET);
    sz = fread(
        &raw mut nr as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    nr += 1;
    fseek(fp, 0 as ::core::ffi::c_long, SEEK_SET);
    sz = fwrite(
        &raw mut nr as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_File_ERI_Read_NRecord(mut exx: *const EXX_t) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut path: [::core::ffi::c_char; EXX_PATHLEN as usize] = [0; EXX_PATHLEN as usize];
    let mut sz: size_t = 0;
    cachefile_path(
        &raw mut path as *mut ::core::ffi::c_char,
        EXX_PATHLEN as size_t,
        EXX_CacheDir(exx),
    );
    fp = fopen(
        &raw mut path as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    sz = fread(
        &raw mut n as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    fclose(fp);
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_File_ERI_Read_Data_Head(
    mut exx: *const EXX_t,
    mut record: ::core::ffi::c_int,
    mut out_iop1: *mut ::core::ffi::c_int,
    mut out_iop2: *mut ::core::ffi::c_int,
    mut out_nb1: *mut ::core::ffi::c_int,
    mut out_nb2: *mut ::core::ffi::c_int,
    mut out_nb3: *mut ::core::ffi::c_int,
    mut out_nb4: *mut ::core::ffi::c_int,
    mut out_nrn: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut nr: ::core::ffi::c_int = 0;
    let mut iop1: ::core::ffi::c_int = 0;
    let mut iop2: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nb2: ::core::ffi::c_int = 0;
    let mut nb3: ::core::ffi::c_int = 0;
    let mut nb4: ::core::ffi::c_int = 0;
    let mut nrn: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut path: [::core::ffi::c_char; EXX_PATHLEN as usize] = [0; EXX_PATHLEN as usize];
    let mut cb: size_t = 0;
    let mut sz: size_t = 0;
    cachefile_path(
        &raw mut path as *mut ::core::ffi::c_char,
        EXX_PATHLEN as size_t,
        EXX_CacheDir(exx),
    );
    fp = fopen(
        &raw mut path as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    sz = fread(
        &raw mut nr as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    if nr < record {
        'port_c_scope_8052: {
            fprintf(
                CGlobals::stderr,
                b"  record= %d nr= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                record,
                nr,
            );
            EXX_Error(
                b"record number is too large\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx_file_eri.c\0" as *const u8 as *const ::core::ffi::c_char,
                150 as ::core::ffi::c_int,
            );
        }
    }
    'port_c_scope_7772: {
        i = 0 as ::core::ffi::c_int;
        while i < record {
            'port_c_scope_7882: {
                sz = fread(
                    &raw mut iop1 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut iop2 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nb1 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nb2 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nb3 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nb4 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nrn as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                cb = (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(nrn as usize) as size_t;
                fseek(fp, cb as ::core::ffi::c_long, SEEK_CUR);
                cb = (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(nb1 as usize)
                    .wrapping_mul(nb2 as usize)
                    .wrapping_mul(nb3 as usize)
                    .wrapping_mul(nb4 as usize)
                    .wrapping_mul(nrn as usize) as size_t;
                fseek(fp, cb as ::core::ffi::c_long, SEEK_CUR);
            }
            i += 1;
        }
    }
    sz = fread(
        out_iop1 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        out_iop2 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        out_nb1 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        out_nb2 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        out_nb3 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        out_nb4 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        out_nrn as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_File_ERI_Read(
    mut exx: *const EXX_t,
    mut record: ::core::ffi::c_int,
    mut out_eri: *mut ::core::ffi::c_double,
    mut out_iRd: *mut ::core::ffi::c_int,
    mut in_iop1: ::core::ffi::c_int,
    mut in_iop2: ::core::ffi::c_int,
    mut in_nrn: ::core::ffi::c_int,
    mut in_neri: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut neri: ::core::ffi::c_int = 0;
    let mut nr: ::core::ffi::c_int = 0;
    let mut iop1: ::core::ffi::c_int = 0;
    let mut iop2: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nb2: ::core::ffi::c_int = 0;
    let mut nb3: ::core::ffi::c_int = 0;
    let mut nb4: ::core::ffi::c_int = 0;
    let mut nrn: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut path: [::core::ffi::c_char; EXX_PATHLEN as usize] = [0; EXX_PATHLEN as usize];
    let mut sz: size_t = 0;
    let mut cb: size_t = 0;
    cachefile_path(
        &raw mut path as *mut ::core::ffi::c_char,
        EXX_PATHLEN as size_t,
        EXX_CacheDir(exx),
    );
    fp = fopen(
        &raw mut path as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    sz = fread(
        &raw mut nr as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    if nr < record {
        'port_c_scope_8512: {
            fprintf(
                CGlobals::stderr,
                b"  record= %d nr= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                record,
                nr,
            );
            EXX_Error(
                b"record number is too large\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx_file_eri.c\0" as *const u8 as *const ::core::ffi::c_char,
                211 as ::core::ffi::c_int,
            );
        }
    }
    'port_c_scope_8141: {
        i = 0 as ::core::ffi::c_int;
        while i < record {
            'port_c_scope_8350: {
                sz = fread(
                    &raw mut iop1 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut iop2 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nb1 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nb2 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nb3 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nb4 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                sz = fread(
                    &raw mut nrn as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    1 as size_t,
                    fp,
                ) as size_t;
                cb = (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(nrn as usize) as size_t;
                fseek(fp, cb as ::core::ffi::c_long, SEEK_CUR);
                cb = (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(nb1 as usize)
                    .wrapping_mul(nb2 as usize)
                    .wrapping_mul(nb3 as usize)
                    .wrapping_mul(nb4 as usize)
                    .wrapping_mul(nrn as usize) as size_t;
                fseek(fp, cb as ::core::ffi::c_long, SEEK_CUR);
            }
            i += 1;
        }
    }
    sz = fread(
        &raw mut iop1 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        &raw mut iop2 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        &raw mut nb1 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        &raw mut nb2 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        &raw mut nb3 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        &raw mut nb4 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    sz = fread(
        &raw mut nrn as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) as size_t;
    neri = nb1 * nb2 * nb3 * nb4 * nrn;
    if neri != in_neri || nrn != in_nrn {
        'port_c_scope_8214: {
            EXX_Error(
                b"file is broken\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx_file_eri.c\0" as *const u8 as *const ::core::ffi::c_char,
                246 as ::core::ffi::c_int,
            );
        }
    }
    if !out_iRd.is_null() {
        'port_c_scope_8181: {
            sz = fread(
                out_iRd as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                nrn as size_t,
                fp,
            ) as size_t;
        }
    } else {
        'port_c_scope_8182: {
            fseek(
                fp,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(nrn as usize)
                    as ::core::ffi::c_long,
                SEEK_CUR,
            );
        }
    }
    if !out_eri.is_null() {
        'port_c_scope_8161: {
            sz = fread(
                out_eri as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                neri as size_t,
                fp,
            ) as size_t;
        }
    }
    fclose(fp);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{MPI_Comm, FILE};
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_mpicomm: MPI_Comm;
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
pub struct EXX_Struct {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
