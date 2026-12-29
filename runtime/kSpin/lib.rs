//! BandDispersion, FermiLoop, GridCalc and MulPOnly link SigmaEK.o when run
//! separately. kSpin links their BD.o, FL.o, GC.o and MO.o with -DSIGMAEK.
//! Tools_Search and the observer's Circular_Search use the ordinary C flags.
//!
//! # Safety
//! Entries require the original valid inputs, live allocations and MPI state.
//! Original allocation requests and non-reentrant global ownership are retained.
#![allow(
    dead_code,
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_imports,
    unused_mut,
    unused_assignments,
    unused_variables,
    unused_labels,
    clashing_extern_declarations,
    unpredictable_function_pointer_comparisons,
    clippy::all
)]

// The C preprocessor selects the function header. Both headers take the same body.
macro_rules! Port_SIGMAEK_definition {
    (
        #[cfg(SIGMAEK)] #[no_mangle] pub unsafe extern "C" fn $Port_other:ident() -> $Port_value:ty;
        #[cfg(not(SIGMAEK))] pub unsafe fn $Port_name:ident($($Port_parameters:tt)*) -> $Port_result:ty
        $Port_body:block
    ) => {
        #[cfg(SIGMAEK)]
        #[no_mangle]
        pub unsafe extern "C" fn $Port_other() -> $Port_value $Port_body
        #[cfg(not(SIGMAEK))]
        pub unsafe fn $Port_name($($Port_parameters)*) -> $Port_result $Port_body
    };
}

#[cfg(not(port_kspin_link))]
pub mod ADenBand;
pub mod BandDispersion;
#[cfg(port_kspin_link)]
pub mod Circular_Search;
pub mod EigenValue_Problem;
pub mod Eigen_HH;
pub mod FermiLoop;
pub mod GetOrbital;
pub mod GridCalc;
// Inputtools_kSpin.c and Inputtools.c differ only in comments and whitespace.
#[path = "../source/program/Inputtools.rs"]
pub mod Inputtools_kSpin;
#[cfg(not(port_kspin_link))]
pub mod MulPCalc;
pub mod MulPOnly;
#[cfg(not(port_kspin_link))]
pub mod SigmaEK;
pub mod Tools_BandCalc;
#[cfg(port_kspin_link)]
pub mod Tools_Search;
#[cfg(port_kspin_link)]
pub mod kSpin;
#[path = "../postprocess/read_scfout.rs"]
pub mod read_scfout;

// Only the older library entry needs a failure boundary for invalid path indices.
#[cfg(all(port_kspin_link, feature = "port-test-probes"))]
#[path = "../source/port_boundary.rs"]
mod port_boundary;

// This unit has no rule in the original makefile.
/// The older Band_Dispersion uses the same kSpin link set as its former caller.
#[cfg(all(port_kspin_link, feature = "port-test-probes"))]
pub mod Band_Dispersion;
