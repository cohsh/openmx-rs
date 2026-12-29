//! Test inputs and output formatting shared by both helper executables.
//! This module has no dependency on either implementation of the helpers.
#![allow(non_snake_case, non_camel_case_types)]
use core::ffi::{c_char, c_int};

type Port_ATV = unsafe extern "C" fn(*mut f64, *mut f64, *mut f64, *mut f64, *mut f64, *mut f64);
type Port_Join = unsafe extern "C" fn(*mut c_char, *mut c_char, *mut c_char);
type Port_Copy = unsafe extern "C" fn(*mut c_char, *mut c_char);
type Port_Sign = unsafe extern "C" fn(f64) -> f64;
unsafe extern "C" {
    fn printf(Port_format: *const c_char, ...) -> c_int;
}
fn Port_buffer(Port_value: &[u8]) -> [c_char; 100] {
    let mut Port_buffer = [0; 100];
    for (Port_target, Port_source) in Port_buffer.iter_mut().zip(Port_value) {
        *Port_target = *Port_source as c_char;
    }
    Port_buffer
}
/// # Safety
/// The four callbacks must implement the named helpers of one source unit.
#[no_mangle]
pub unsafe extern "C" fn Port_coordinate_observe(
    Port_ATV: Port_ATV,
    Port_join: Port_Join,
    Port_copy: Port_Copy,
    Port_sign: Port_Sign,
) -> c_int {
    let mut Port_x = [123.; 15];
    let mut Port_y = [123.; 15];
    let mut Port_z = [123.; 15];
    let mut Port_tx = [0., 1.25, -2., 0.5, 0.];
    let mut Port_ty = [0., -0.25, 4., 2., 0.];
    let mut Port_tz = [0., 3., -1.5, -4., 0.];
    let Port_values = [
        -3.5,
        -0.,
        0.,
        2.25,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
    ];
    let mut Port_a = Port_buffer(b"prefix");
    let mut Port_b = Port_buffer(b"-middle-");
    let mut Port_c = Port_buffer(b"tail");
    unsafe {
        Port_ATV(
            Port_x.as_mut_ptr(),
            Port_y.as_mut_ptr(),
            Port_z.as_mut_ptr(),
            Port_tx.as_mut_ptr(),
            Port_ty.as_mut_ptr(),
            Port_tz.as_mut_ptr(),
        );
        for Port_i in 0..15 {
            printf(
                c"ATV %d %a %a %a\n".as_ptr(),
                Port_i as c_int,
                Port_x[Port_i],
                Port_y[Port_i],
                Port_z[Port_i],
            );
        }
        Port_join(
            Port_a.as_mut_ptr(),
            Port_b.as_mut_ptr(),
            Port_c.as_mut_ptr(),
        );
        printf(c"JOIN %s\n".as_ptr(), Port_c.as_ptr());
        Port_copy(Port_a.as_mut_ptr(), Port_c.as_mut_ptr());
        printf(c"COPY %s\n".as_ptr(), Port_a.as_ptr());
        Port_copy(Port_a.as_mut_ptr(), Port_a.as_mut_ptr());
        printf(c"SELF %s\n".as_ptr(), Port_a.as_ptr());
        for (Port_i, Port_value) in Port_values.iter().enumerate() {
            printf(
                c"SIGN %d %a\n".as_ptr(),
                Port_i as c_int,
                Port_sign(*Port_value),
            );
        }
    }
    0
}
