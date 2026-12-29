//! Link the shared finite-input observer to the actual Rust analysis helpers.
#![allow(non_snake_case)]
use openmx_analysis::{
    calB::port_test_probe as Port_calB, esp::port_test_probe as Port_esp,
    polB::port_test_probe as Port_polB, read_scfout, Z2FH::port_test_probe as Port_Z2FH,
};

#[path = "../../Port_observer.rs"]
mod Port_observer;
#[path = "../../../src/Port_utility_main.rs"]
mod Port_utility_main;

fn main() {
    Port_observer::Port_retain! {
        @run Port_analysis_helpers;
        Port_polB::{port_test_polB_Eigen_HH, port_test_polB_LU_fact},
        Port_calB::{
            port_test_calB_Eigen_HH, port_test_calB_LU_fact, port_test_calB_Cdiv,
            port_test_calB_Hamiltonian_Band, port_test_calB_Dot_Product,
        },
        Port_Z2FH::{
            port_test_Z2FH_Eigen_HH, port_test_Z2FH_LU_fact, port_test_Z2FH_Cdiv,
            port_test_Z2FH_Hamiltonian_Band,
        },
        Port_esp::{
            port_test_esp_SEQ, port_test_esp_Species2int, port_test_esp_read_vhart,
            port_test_esp_read_vna, port_test_esp_SpeciesNum, port_test_esp_SpeName,
            port_test_esp_atomnum, port_test_esp_Grid_Origin, port_test_esp_gtv,
            port_test_esp_Ngrid1, port_test_esp_Ngrid2, port_test_esp_Ngrid3,
            port_test_esp_WhatSpecies, port_test_esp_Gxyz, port_test_esp_VNA,
        },
        read_scfout::{read_scfout},
    }
}
