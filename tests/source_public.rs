#![cfg(feature = "source-program")]

use openmx_rs::source;
use std::sync::Mutex;

static SOURCE_TEST_COORDINATOR: Mutex<()> = Mutex::new(());

#[test]
fn public_cross_product_preserves_sequential_same_array_alias() {
    let _owner = SOURCE_TEST_COORDINATOR.lock().unwrap();
    let mut a = [101.0, 1.0, 2.0, 3.0];
    let b = [202.0, 4.0, 5.0, 6.0];
    let pointer = a.as_mut_ptr();
    // All reached elements are initialized; the original permits this alias.
    unsafe { source::openmx_common::Cross_Product(pointer, b.as_ptr().cast_mut(), pointer) };
    assert_eq!(a, [101.0, -3.0, 30.0, -135.0]);
}

#[test]
fn fermi_arrays_apply_every_match_and_scalar_calls_read_only_the_first_slot() {
    let _owner = SOURCE_TEST_COORDINATOR.lock().unwrap();
    use source::openmx_common::{port_FermiFunc_scalar, port_globals, FermiFunc};
    let mut index = [3, 7, 7];
    let mut popn = [0.5; 3];
    // All three slots are defined. At x = 0 each matching half-filled slot halves the result.
    let values = unsafe {
        let globals = port_globals();
        let occupation = globals.empty_occupation_flag.replace(0);
        let states = globals.empty_states_flag.replace(1);
        let count = globals.empty_states_orbitals_num.replace(1);
        let values = (
            FermiFunc(0.0, 0, 7, index.as_mut_ptr(), popn.as_mut_ptr()),
            port_FermiFunc_scalar(0.0, 0, 7, index.as_mut_ptr(), popn.as_mut_ptr()),
            port_FermiFunc_scalar(0.0, 0, 3, index.as_mut_ptr(), popn.as_mut_ptr()),
        );
        globals.empty_states_orbitals_num.write(count);
        globals.empty_states_flag.write(states);
        globals.empty_occupation_flag.write(occupation);
        values
    };
    assert_eq!(values, (0.125, 0.5, 0.25));
}

#[test]
fn public_complex_functions_use_original_value_layout() {
    let _owner = SOURCE_TEST_COORDINATOR.lock().unwrap();
    // Pure original value arguments require no global payload configuration.
    let value = unsafe {
        source::openmx_common::Cmul(
            source::openmx_common::Complex(1.25, -2.0),
            source::openmx_common::Complex(3.0, 4.0),
        )
    };
    assert_eq!((value.r, value.i), (11.75, -1.0));
}

#[test]
fn public_gaunt_matches_constant_spherical_harmonic_integral() {
    let _owner = SOURCE_TEST_COORDINATOR.lock().unwrap();
    // Legal integer angular indices; this coordinator initializes its cache.
    let value = unsafe { source::Gaunt::Gaunt(0, 0, 0, 0, 0, 0) };
    let expected = (1.0 / (4.0 * std::f64::consts::PI)).sqrt();
    assert!((value - expected).abs() < 5.0e-16);
}

#[test]
fn public_bessel_zero_order_zero_argument_keeps_unwritten_tail() {
    let _owner = SOURCE_TEST_COORDINATOR.lock().unwrap();
    let mut sb = [-111.0; 3];
    let mut dsb = [222.0; 3];
    // lmax=0 at x=0 only reads/writes the documented initialized first words.
    unsafe {
        source::Spherical_Bessel::Spherical_Bessel(0.0, 0, sb.as_mut_ptr(), dsb.as_mut_ptr())
    };
    assert_eq!(sb, [1.0, -111.0, -111.0]);
    assert_eq!(dsb, [0.0, 222.0, 222.0]);
}

#[test]
fn public_vnaf_reads_the_single_owner_through_raw_address_view() {
    let _owner = SOURCE_TEST_COORDINATOR.lock().unwrap();
    struct Restore {
        globals: source::openmx_common::PortRawGlobals,
        old: (*mut i32, *mut f64, *mut *mut f64, *mut *mut f64),
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            // The coordinator still owns these globals and all saved values.
            unsafe {
                self.globals.Spe_Num_Mesh_VPS.write(self.old.0);
                self.globals.Spe_Atom_Cut1.write(self.old.1);
                self.globals.Spe_VPS_RV.write(self.old.2);
                self.globals.Spe_Vna.write(self.old.3);
            }
        }
    }
    // These are addresses only. No uninitialized payload is read by the view.
    let globals = unsafe { source::openmx_common::port_globals() };
    let old = unsafe {
        (
            globals.Spe_Num_Mesh_VPS.read(),
            globals.Spe_Atom_Cut1.read(),
            globals.Spe_VPS_RV.read(),
            globals.Spe_Vna.read(),
        )
    };
    let restore = Restore { globals, old };
    let mut mesh = [6];
    let mut cutoff = [4.2];
    let mut radii = [0.125, 0.25, 0.5, 1.0, 2.0, 4.0, 7.0];
    let mut values = [0.0; 7];
    let mut radii_rows = [radii.as_mut_ptr()];
    let mut value_rows = [values.as_mut_ptr()];
    // Every reached row, ghost point, and scalar remains live through the calls.
    unsafe {
        restore.globals.Spe_Num_Mesh_VPS.write(mesh.as_mut_ptr());
        restore.globals.Spe_Atom_Cut1.write(cutoff.as_mut_ptr());
        restore.globals.Spe_VPS_RV.write(radii_rows.as_mut_ptr());
        restore.globals.Spe_Vna.write(value_rows.as_mut_ptr());
        for radius in [-0.02, 0.0, 0.125, 0.25, 2.0, 4.0, 4.2, 4.2001] {
            assert_eq!(source::VNAF::VNAF(0, radius), 0.0);
        }
    }
    drop(restore);
}

#[test]
fn public_dtime_uses_a_real_same_thread_monotone_clock() {
    let _owner = SOURCE_TEST_COORDINATOR.lock().unwrap();
    let mut first = f64::NAN;
    let mut second = f64::NAN;
    // Both output words are live and exclusive; this routine reaches no MPI.
    unsafe {
        source::dtime::dtime(&raw mut first);
        source::dtime::dtime(&raw mut second);
    }
    assert!(first.is_finite() && first > 0.0);
    assert!(second.is_finite() && second >= first);
}
