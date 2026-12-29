// Original source: source/mimic_read_scfout.h.
//
// Declaration-only header: one typedef, one object-like macro, tentative
// global definitions and function prototypes, in the original order. No
// source of the fixed reference includes this header (no consumer), so the
// declarations below are not reached by any original executable.
//
// The object-like macro MPI_Type_Orbs_Grid keeps its name as a constant equal
// to MPI_FLOAT (the representation of MPI handle macros in the program units).
// The original preprocessor conditions keep their names as Rust cfg flags:
// `#ifndef HWF` -> `cfg(not(HWF))`, `#ifdef HWF` branch -> `cfg(HWF)`, and
// `#ifndef SOField` -> `cfg(not(SOField))`. The `#if 0` DM declaration is
// never compiled by the original and has no Rust item. Tentative definitions
// are zero-initialized; they keep their original names with Rust module
// linkage, separate from the reused reader's C symbols in this crate.
#![allow(clippy::missing_safety_doc)]

unsafe extern "C" {
    pub fn free_scfout();
}

/* Added by N. Yamaguchi ***/
pub type Type_Orbs_Grid = ::core::ffi::c_float;
pub const MPI_Type_Orbs_Grid: MPI_Datatype = MPI_FLOAT;
/* ***/

// The original macro body names the mpi.h MPI_FLOAT handle; its Open MPI ABI
// is declared here as in the generated program units.
pub type MPI_Datatype = *mut ompi_datatype_t;
#[repr(C)]
pub struct ompi_datatype_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}
pub const MPI_FLOAT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_float).cast();

// Additional Rust storage namespace for the external Open MPI handle.
pub mod CGlobals {
    use super::ompi_predefined_datatype_t;
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_float: ompi_predefined_datatype_t;
    }
}

pub static mut atomnum: ::core::ffi::c_int = 0;
pub static mut Catomnum: ::core::ffi::c_int = 0;
pub static mut Latomnum: ::core::ffi::c_int = 0;
pub static mut Ratomnum: ::core::ffi::c_int = 0;
pub static mut SpinP_switch: ::core::ffi::c_int = 0;
pub static mut TCpyCell: ::core::ffi::c_int = 0;
pub static mut Solver: ::core::ffi::c_int = 0;
pub static mut ChemP: ::core::ffi::c_double = 0.;
pub static mut Valence_Electrons: ::core::ffi::c_int = 0;
pub static mut Total_SpinS: ::core::ffi::c_double = 0.;
#[cfg(not(HWF))]
pub static mut E_Temp: ::core::ffi::c_double = 0.;
pub static mut Total_NumOrbs: *mut ::core::ffi::c_int = ::core::ptr::null_mut();
pub static mut FNAN: *mut ::core::ffi::c_int = ::core::ptr::null_mut();
pub static mut natn: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut ncn: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut atv: *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut atv_ijk: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut();
pub static mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
pub static mut rtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
pub static mut Gxyz: *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
pub static mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
pub static mut iHks: *mut *mut *mut *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut OLP: *mut *mut *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
#[cfg(HWF)]
pub static mut OLP_HWF: *mut *mut *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
pub static mut iDM: *mut *mut *mut *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut PPGrid: ::core::ffi::c_int = 0;
#[cfg(not(HWF))]
pub static mut atomicNumber: *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut Grid_Origin: [::core::ffi::c_double; 4] = [0.; 4];
#[cfg(not(HWF))]
pub static mut gtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
#[cfg(not(HWF))]
pub static mut Ngrid1: ::core::ffi::c_int = 0;
#[cfg(not(HWF))]
pub static mut Ngrid2: ::core::ffi::c_int = 0;
#[cfg(not(HWF))]
pub static mut Ngrid3: ::core::ffi::c_int = 0;
#[cfg(not(HWF))]
pub static mut TNumGrid: ::core::ffi::c_int = 0;
#[cfg(not(HWF))]
pub static mut GridN_Atom: *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut GridListAtom: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut CellListAtom: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid = ::core::ptr::null_mut();
#[cfg(HWF)]
pub static mut PPGrid: ::core::ffi::c_int = 0;
#[cfg(HWF)]
pub static mut atomicNumber: *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(HWF)]
pub static mut Grid_Origin_HWF: [::core::ffi::c_double; 4] = [0.; 4];
#[cfg(HWF)]
pub static mut gtv_HWF: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
#[cfg(HWF)]
pub static mut Ngrid1_HWF: ::core::ffi::c_int = 0;
#[cfg(HWF)]
pub static mut Ngrid2_HWF: ::core::ffi::c_int = 0;
#[cfg(HWF)]
pub static mut Ngrid3_HWF: ::core::ffi::c_int = 0;
#[cfg(HWF)]
pub static mut TNumGrid_HWF: ::core::ffi::c_int = 0;
#[cfg(HWF)]
pub static mut GridN_Atom_HWF: *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(HWF)]
pub static mut GridListAtom_HWF: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(HWF)]
pub static mut CellListAtom_HWF: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut();
#[cfg(HWF)]
pub static mut Orbs_Grid_HWF: *mut *mut *mut Type_Orbs_Grid = ::core::ptr::null_mut();
pub static mut dipole_moment_core: [::core::ffi::c_double; 4] = [0.; 4];
pub static mut version: ::core::ffi::c_int = 0;
pub static mut order_max: ::core::ffi::c_int = 0;
pub static mut cc_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut();
#[cfg(not(HWF))]
pub static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
#[cfg(HWF)]
pub static mut OLPpo_HWF: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
    ::core::ptr::null_mut();
pub static mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double = ::core::ptr::null_mut();
pub static mut dipole_moment_background: [::core::ffi::c_double; 4] = [0.; 4];

/* Added by N. Yamaguchi ***/
// The default branch repeats the line-1 free_scfout() prototype; one Rust
// foreign item represents both compatible C declarations.
#[cfg(all(not(HWF), not(SOField)))]
unsafe extern "C" {
    pub fn read_scfout(argv: *mut *mut ::core::ffi::c_char);
}
#[cfg(all(not(HWF), SOField))]
unsafe extern "C" {
    pub fn read_scfout(filename_wf: *mut ::core::ffi::c_char, Print_datFile: ::core::ffi::c_int);
    pub fn freeMemory();
}
/* ***/
