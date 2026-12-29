//! Link the shared observer tests/Port_abc_col_helpers.c to the actual Rust
//! abc_col units. The six units hold the same original names, so the observer
//! asks for a function or global by the number of its version and by its name.
#![allow(non_snake_case)]
use core::ffi::{c_char, c_int, c_void, CStr};
use openmx_abc_col::read_scfout;

#[path = "../../Port_observer.rs"]
mod Port_observer;
#[path = "../../../src/Port_utility_main.rs"]
mod Port_utility_main;

/// The names and addresses of original globals and functions of one unit.
macro_rules! Port_addresses {
    ($Port_unit:ident, [$($Port_global:ident)*], [$($Port_function:ident)*]) => {
        &[
            $((
                stringify!($Port_global),
                &raw const openmx_abc_col::$Port_unit::CGlobals::$Port_global as *const c_void,
            ),)*
            $((
                stringify!($Port_function),
                openmx_abc_col::$Port_unit::$Port_function as *const c_void,
            ),)*
        ]
    };
}

macro_rules! Port_every_version {
    ($Port_unit:ident) => {
        Port_addresses!(
            $Port_unit,
            [Nk1 Nk2 Nk3 MatDim No Nuo Nomax Nuomax PF1 PF2],
            [allocate_free_arrays Complex Calc_Hk_Sk lapack_zheevx Dispersion_Berry_Connections Polarization SHG]
        )
    };
}

macro_rules! Port_since_v2 {
    ($Port_unit:ident) => {
        Port_addresses!(
            $Port_unit,
            [job_id FR1 FR2],
            [Set_Kpoints Chern_Number Linear_Opt_Conductivity Linear_Opt_Conductivity_Berry_Connection lapack_zhegvx
             lapack_dsyevx Calc_Inverse_SVD Calc_Momentum_Matrix_CCLee Calc_Guiding_Functions_1_2 Calc_FR_1_2 Cadd Cmul]
        )
    };
}

macro_rules! Port_since_v3 {
    ($Port_unit:ident) => {
        Port_addresses!($Port_unit, [], [Calc_A11_A12_A21_A22 Check_Anti_Hermiticity])
    };
}

macro_rules! Port_since_v5 {
    ($Port_unit:ident) => {
        Port_addresses!(
            $Port_unit,
            [],
            [pth_Harmonic_Generation pth_Harmonic_Generation_chi pth_Harmonic_Generation_sigma Csub sgn fread_A
             fread_rho fwrite_rho fact init_independent_components map_to_independent find_index remove_files_in_dir]
        )
    };
}

/// Address of an original global or function in abc_col-v`Port_version`.
///
/// # Safety
/// `Port_name` is a C string.
#[no_mangle]
unsafe extern "C" fn Port_abc_col_address(
    Port_version: c_int,
    Port_name: *const c_char,
) -> *const c_void {
    let Port_name = CStr::from_ptr(Port_name).to_str().unwrap();
    let Port_find = |Port_groups: &[&[(&str, *const c_void)]]| {
        let mut Port_rows = Port_groups.iter().copied().flatten();
        Port_rows
            .find(|Port_row| Port_row.0 == Port_name)
            .map(|Port_row| Port_row.1)
    };
    match Port_version {
        1 => Port_find(&[
            Port_every_version!(abc_col_v1),
            Port_addresses!(abc_col_v1, [], [Calc_Projection_Functions]),
        ]),
        2 => Port_find(&[Port_every_version!(abc_col_v2), Port_since_v2!(abc_col_v2)]),
        3 => Port_find(&[
            Port_every_version!(abc_col_v3),
            Port_since_v2!(abc_col_v3),
            Port_since_v3!(abc_col_v3),
        ]),
        4 => Port_find(&[
            Port_every_version!(abc_col_v4),
            Port_since_v2!(abc_col_v4),
            Port_since_v3!(abc_col_v4),
        ]),
        5 => Port_find(&[
            Port_every_version!(abc_col_v5),
            Port_since_v2!(abc_col_v5),
            Port_since_v3!(abc_col_v5),
            Port_since_v5!(abc_col_v5),
        ]),
        6 => Port_find(&[
            Port_every_version!(abc_col_v6),
            Port_since_v2!(abc_col_v6),
            Port_since_v3!(abc_col_v6),
            Port_since_v5!(abc_col_v6),
            Port_addresses!(abc_col_v6, [], [func_HG_eta]),
        ]),
        _ => None,
    }
    .unwrap_or_else(|| panic!("abc_col-v{Port_version} has no {Port_name}"))
}

fn main() {
    Port_observer::Port_retain! {
        @run Port_abc_col_helpers;
        self::{Port_abc_col_address},
        read_scfout::{read_scfout},
    }
}
