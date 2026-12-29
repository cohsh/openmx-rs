//! Test-only original-ABI fixture entry. Its C object supplies inputs and an
//! independent dense model, and calls the actual Rust ELPA2 and ELPA1 numerical bodies.
unsafe extern "C" {
    fn Port_elpa2_fixture() -> i32;
}
fn main() {
    std::hint::black_box(openmx_source::elpa2018::elpa_solve_evp_real_2stage_double_impl::Port_elpa_solve_evp_real_2stage_double_impl as unsafe extern "C" fn(*const i32,*mut i32,*mut f64,*const i32,*mut f64,*mut f64,*const i32,*const i32,*const i32,*const i32,*const i32,*const i32));
    std::hint::black_box(openmx_source::elpa2018::elpa_solve_evp_complex_2stage_double_impl::Port_elpa_solve_evp_complex_2stage_double_impl as unsafe extern "C" fn(*const i32,*mut i32,*mut f64,*const i32,*mut f64,*mut f64,*const i32,*const i32,*const i32,*const i32,*const i32,*const i32));
    std::hint::black_box(
        openmx_source::solve_evp_real::Port_solve_evp_real
            as unsafe extern "C" fn(
                *const i32,
                *const i32,
                *mut f64,
                *const i32,
                *mut f64,
                *mut f64,
                *const i32,
                *const i32,
                *const i32,
                *const i32,
            ),
    );
    std::hint::black_box(
        openmx_source::solve_evp_complex::Port_solve_evp_complex
            as unsafe extern "C" fn(
                *const i32,
                *const i32,
                *mut f64,
                *const i32,
                *mut f64,
                *mut f64,
                *const i32,
                *const i32,
                *const i32,
                *const i32,
            ),
    );
    std::process::exit(unsafe { Port_elpa2_fixture() });
}
