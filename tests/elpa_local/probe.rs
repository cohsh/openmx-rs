//! C entries for the local observer. Keep the library bindings private in normal builds.
use super::{c_int, c_void, free, posix_memalign};
use crate::elpa2018::precision_kinds::Port_test_probe::Port_values;

#[unsafe(no_mangle)]
unsafe extern "C" fn Port_elpa_allocate(
    memptr: *mut *mut c_void,
    alignment: isize,
    size: isize,
) -> c_int {
    posix_memalign(memptr, alignment, size)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn Port_elpa_release(ptr: *mut c_void) {
    free(ptr)
}

// Same order and bit patterns as the elpa_precision_fixture example.
#[unsafe(no_mangle)]
unsafe extern "C" fn Port_elpa_precision(
    profile: c_int,
    words: *mut i64,
    capacity: c_int,
) -> c_int {
    if !(0..4).contains(&profile) {
        return 0;
    }
    let values = Port_values(profile as usize);
    let count = values.len() as c_int;
    if count <= capacity {
        for (i, (_, bits)) in values.into_iter().enumerate() {
            words.add(i).write(bits as i64);
        }
    }
    count
}
