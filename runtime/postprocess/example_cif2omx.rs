// Original source: source/example_cif2omx.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;

}
pub type size_t = usize;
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
pub use crate::cif2omx::FILE;

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub unsafe fn main() -> ::core::ffi::c_int {
    let mut fp_cif: *mut FILE = fopen(
        b"Si_mp149.cif\0" as *const u8 as *const ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    let mut fp_out: *mut FILE = fopen(
        b"Si.dat\0" as *const u8 as *const ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    let mut opt: CIF2OMX_Options = CIF2OMX_Options {
        system_name: ::core::ptr::null::<::core::ffi::c_char>(),
        coord_mode: COORD_XYZ,
        basis_mode: BASIS_QUICK,
        has_kspacing: 0,
        kspacing: 0.,
        has_energycutoff: 0,
        energycutoff: 0.,
    };
    if fp_cif == NULL.cast::<FILE>() {
        'port_c_scope_918: {
            fprintf(
                CGlobals::stderr,
                b"Failed to open Si_mp149.cif.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
    }
    if fp_out == NULL.cast::<FILE>() {
        'port_c_scope_893: {
            fprintf(
                CGlobals::stderr,
                b"Failed to open Si.dat.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fclose(fp_cif);
            return 1 as ::core::ffi::c_int;
        }
    }
    cif2omx_options_init(&raw mut opt);
    opt.system_name = b"Si\0" as *const u8 as *const ::core::ffi::c_char;
    opt.coord_mode = COORD_XYZ;
    opt.basis_mode = BASIS_STANDARD;
    opt.has_kspacing = 1 as ::core::ffi::c_int;
    opt.kspacing = 0.20f64;
    opt.has_energycutoff = 1 as ::core::ffi::c_int;
    opt.energycutoff = 300.0f64;
    if cif_fp_to_openmx_opt(fp_cif, fp_out, NULL.cast::<CIF_Result>(), &raw mut opt) == 0 {
        'port_c_scope_811: {
            fprintf(
                CGlobals::stderr,
                b"cif2omx failed.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fclose(fp_cif);
            fclose(fp_out);
            return 1 as ::core::ffi::c_int;
        }
    }
    fclose(fp_cif);
    fclose(fp_out);
    return 0 as ::core::ffi::c_int;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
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

pub use crate::cif2omx::{
    cif2omx_options_init, cif_fp_to_openmx_opt, AtomOut, BasisMode, CIF2OMX_Options, CIF_Result,
    CoordMode, BASIS_PRECISE, BASIS_QUICK, BASIS_STANDARD, COORD_FRAC, COORD_XYZ,
};
