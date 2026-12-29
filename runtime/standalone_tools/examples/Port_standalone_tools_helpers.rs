//! Link the shared finite-input observer to the actual Rust standalone-tool units.
#![allow(non_snake_case)]
use openmx_standalone_tools::{
    check_lead::port_test_probe as Port_check_lead,
    chi_symmetry::port_test_probe as Port_chi_symmetry, dc::port_test_probe as Port_dc,
    find_Emin::port_test_probe as Port_find_Emin, find_Emin0::port_test_probe as Port_find_Emin0,
    find_Emin2::port_test_probe as Port_find_Emin2,
    find_Emin_withS::port_test_probe as Port_find_Emin_withS, read_scfout,
    TRAN_Read::port_test_probe as Port_TRAN_Read,
};

#[path = "../../Port_observer.rs"]
mod Port_observer;
#[path = "../../../src/Port_utility_main.rs"]
mod Port_utility_main;

fn main() {
    Port_observer::Port_retain! {
        @run Port_standalone_tools_helpers;
        read_scfout::{read_scfout},
        Port_find_Emin::{port_test_find_Emin_rnd},
        Port_find_Emin0::{port_test_find_Emin0_find_Emin},
        Port_find_Emin2::{port_test_find_Emin2_rnd},
        Port_chi_symmetry::{
            port_test_chi_symmetry_generate_combinations,
            port_test_chi_symmetry_init_independent_components,
            port_test_chi_symmetry_equal_indices, port_test_chi_symmetry_map_to_independent,
        },
        Port_find_Emin_withS::{
            port_test_find_Emin_withS_rnd, port_test_find_Emin_withS_find_Emin,
        },
        Port_TRAN_Read::{
            port_test_TRAN_Read_TRAN_Read_double, port_test_TRAN_Read_TRAN_Read_dcomplex,
            port_test_TRAN_Read_TRAN_FRead2_binary_double,
        },
        Port_check_lead::{port_test_check_lead_DFT_DATA_PATH, port_test_check_lead_main},
        Port_dc::{
            port_test_dc_allocate_free_arrays, port_test_dc_Calc_Hk_Sk,
            port_test_dc_lapack_zhegvx, port_test_dc_Calc_Scissor_Matrix,
            port_test_dc_Calc_r_VNL_Matrix, port_test_dc_Csub, port_test_dc_sgn,
            port_test_dc_find_index, port_test_dc_test, port_test_dc_generate_combinations,
            port_test_dc_init_independent_components, port_test_dc_map_to_independent,
            port_test_dc_MatDim,
        },
    }
}
