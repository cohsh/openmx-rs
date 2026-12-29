//! Test-only shared C observer calling the actual Rust body and raw globals.
#![allow(non_snake_case)]
unsafe extern "C" {
    fn Port_TRAN_Check_Region_fixture(
        Port_entry: unsafe extern "C" fn(i32, *mut i32, *mut f64, *mut *mut f64) -> i32,
        Port_regions: *mut *mut i32,
        Port_lattice: *mut [[[f64; 4]; 4]; 2],
    ) -> i32;
}

fn main() {
    std::process::exit(unsafe {
        Port_TRAN_Check_Region_fixture(
            openmx_source::src::TRAN_Check_Region::TRAN_Check_Region,
            &raw mut openmx_source::src::openmx::CGlobals::TRAN_region,
            &raw mut openmx_source::src::openmx::CGlobals::tv_e,
        )
    });
}
