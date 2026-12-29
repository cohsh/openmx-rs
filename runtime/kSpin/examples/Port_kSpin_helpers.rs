//! Link the finite-input observer to each original owner of func_Newton.
#![allow(non_snake_case)]
#[path = "../../Port_observer.rs"]
mod Port_observer;
#[path = "../../../src/Port_utility_main.rs"]
mod Port_utility_main;

use core::ffi::{c_char, c_int};
#[cfg(not(port_kspin_link))]
use openmx_kspin::{self as Port_link_set, SigmaEK};
#[cfg(port_kspin_link)]
use openmx_kspin_sigmaek::{self as Port_link_set, Circular_Search, Tools_Search};
use Port_link_set::{
    read_scfout, EigenValue_Problem, Eigen_HH, FermiLoop, GetOrbital, Inputtools_kSpin,
    Tools_BandCalc,
};

unsafe extern "C" {
    fn Port_kSpin_helpers(Port_argc: c_int, Port_argv: *mut *mut c_char) -> c_int;
    fn MPI_Init(Port_argc: *mut c_int, Port_argv: *mut *mut *mut c_char) -> c_int;
    fn MPI_Finalize() -> c_int;
}

fn main() {
    // Retain every product entry and storage owner used by the observer.
    Port_observer::Port_retain! {
        read_scfout::{read_scfout, free_scfout},
        Tools_BandCalc::{
            kgrid_dist, Print_kxyzEig, name_Nband, k_inversion, sgn, xyz2spherical,
            EulerAngle_Spin,
        },
        Eigen_HH::{Eigen_HH, lapack_dstevx2},
        EigenValue_Problem::{EigenValue_Problem},
        GetOrbital::{Classify_OrbNum},
        FermiLoop::{scaleVector, vectorize, func_Brent},
        Inputtools_kSpin::{
            input_open, input_close, input_errorCount, input_cmpstring, input_logical, input_int,
            input_double, input_string, input_string2int, input_stringv, input_doublev,
            input_intv, input_find, input_last,
        },
    }
    #[cfg(not(port_kspin_link))]
    Port_observer::Port_retain! {
        FermiLoop::{func_Newton},
        SigmaEK::{BandDispersion, GridCalc, FermiLoop, MulPOnly},
    }
    #[cfg(port_kspin_link)]
    Port_observer::Port_retain! {
        Tools_Search::{func_Newton},
        Circular_Search::{kgrid_dotprod, Circular_Search},
    }
    std::hint::black_box(&raw const Tools_BandCalc::CGlobals::TNO_MAX);
    std::hint::black_box(&raw const read_scfout::CGlobals::atomnum);
    unsafe {
        Port_utility_main::Port_run(|mut Port_argc, mut Port_argv| {
            MPI_Init(&raw mut Port_argc, &raw mut Port_argv);
            let Port_code = Port_kSpin_helpers(Port_argc, Port_argv);
            MPI_Finalize();
            Port_code
        })
    }
}
