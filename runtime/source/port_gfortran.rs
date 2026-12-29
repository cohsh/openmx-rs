//! The GNU Fortran run-time library behind `print`, `write`, `stop` and allocation diagnostics of
//! the Fortran sources (the bundled ELPA and the Fortran 2008 example). The original program links
//! the same library, so the text of a statement, its buffer and the exit status of a stop are those
//! of the original.
#![allow(dead_code)]
use core::ffi::{c_char, c_int, c_ulong, c_void};

/// `iso_fortran_env`: the unit of `print` and the unit of the error messages.
pub(crate) const output_unit: c_int = 6;
pub(crate) const error_unit: c_int = 0;

/// `st_parameter_dt` of libgfortran.so.5 (libgfortran/io/io.h) up to the format of the statement.
/// The library sets and uses the rest, which is shorter than the space kept here.
#[repr(C)]
struct Port_st_parameter_dt {
    Port_flags: i32,
    Port_unit: i32,
    Port_filename: *const c_char,
    Port_line: i32,
    Port_iomsg_len: usize,
    Port_iomsg: *mut c_char,
    Port_iostat: *mut i32,
    Port_rec: isize,
    Port_size: *mut isize,
    Port_iolength: *mut isize,
    Port_internal_unit_desc: *mut c_void,
    Port_format: *const c_char,
    Port_format_len: usize,
    Port_rest: [usize; 128],
}
const PORT_IOPARM_DT_LIST_FORMAT: i32 = 1 << 7;
const PORT_IOPARM_DT_HAS_FORMAT: i32 = 1 << 12;

// Linux x86_64 ELF: an undefined weak reference resolves to zero when the
// linked libgfortran lacks os_error_at. Keep the relocation in a pointer
// slot so Rust never assumes the optional function has a non-null address.
::core::arch::global_asm!(
    ".weak _gfortran_os_error_at",
    ".type _gfortran_os_error_at, @function",
    ".pushsection .data.rel.ro, \"aw\", @progbits",
    ".balign 8",
    ".globl PORT_GFORTRAN_OS_ERROR_AT",
    ".hidden PORT_GFORTRAN_OS_ERROR_AT",
    ".type PORT_GFORTRAN_OS_ERROR_AT, @object",
    "PORT_GFORTRAN_OS_ERROR_AT:",
    ".quad _gfortran_os_error_at",
    ".size PORT_GFORTRAN_OS_ERROR_AT, .-PORT_GFORTRAN_OS_ERROR_AT",
    ".popsection",
);

unsafe extern "C" {
    #[link_name = "_gfortran_st_write"]
    fn Port_st_write(Port_dt: *mut Port_st_parameter_dt);
    #[link_name = "_gfortran_transfer_character_write"]
    fn Port_transfer_character(
        Port_dt: *mut Port_st_parameter_dt,
        Port_value: *const u8,
        Port_len: usize,
    );
    #[link_name = "_gfortran_transfer_integer_write"]
    fn Port_transfer_integer(
        Port_dt: *mut Port_st_parameter_dt,
        Port_value: *const i32,
        Port_kind: c_int,
    );
    #[link_name = "_gfortran_transfer_real_write"]
    fn Port_transfer_real(
        Port_dt: *mut Port_st_parameter_dt,
        Port_value: *const f64,
        Port_kind: c_int,
    );
    #[link_name = "_gfortran_st_write_done"]
    fn Port_st_write_done(Port_dt: *mut Port_st_parameter_dt);
    #[link_name = "_gfortran_stop_numeric"]
    fn Port_gfortran_stop_numeric(Port_code: c_int, Port_quiet: bool) -> !;
    #[link_name = "_gfortran_stop_string"]
    fn Port_gfortran_stop_string(Port_text: *const u8, Port_len: usize, Port_quiet: bool) -> !;
    static PORT_GFORTRAN_OS_ERROR_AT:
        Option<unsafe extern "C" fn(*const c_char, *const c_char, ...) -> !>;
    #[link_name = "_gfortran_os_error"]
    fn Port_os_error(Port_message: *const c_char) -> !;
    #[link_name = "_gfortran_runtime_error"]
    fn Port_runtime_error(Port_format: *const c_char, ...) -> !;
    #[link_name = "__errno_location"]
    fn Port_errno_location() -> *mut c_int;
}

// GNU Fortran 13.3, trans-stmt.cc: ERRMSG for DEALLOCATE with STAT=.
pub(crate) const PORT_UNALLOCATED: &str = "Attempt to deallocate an unallocated object";

/// GNU Fortran's checked array size overflow, before calling malloc
/// (trans-array.cc, gfc_array_allocate).
pub(crate) fn Port_size_overflow() -> ! {
    // SAFETY: this is a constant C format with no arguments.
    unsafe {
        Port_runtime_error(
            c"Integer overflow when calculating the amount of memory to allocate".as_ptr(),
        )
    }
}

/// ALLOCATE without STAT=. GNU Fortran 8.5 passes a single message. In 13.3
/// the location names the compilation unit even for an included statement.
/// Format only into stack storage. libgfortran reads the allocator's errno,
/// writes its system message and terminates the process.
pub(crate) fn Port_allocation_error(Port_file: &str, Port_line: u32, Port_bytes: usize) -> ! {
    use std::io::Write;
    // SAFETY: the loader supplies a function pointer of the declared ABI or
    // null. The old entry consumes the NUL-terminated message and exits.
    let Some(Port_os_error_at) = (unsafe { PORT_GFORTRAN_OS_ERROR_AT }) else {
        unsafe { Port_os_error(c"Allocation would exceed memory limit".as_ptr()) }
    };
    // Keep the thread's value even for an interposed allocator that returns
    // null without setting errno. Formatting must not change the diagnostic.
    let Port_errno = unsafe { *Port_errno_location() };
    let mut Port_where = [0u8; 256];
    write!(
        &mut Port_where[..],
        "In file '{Port_file}', around line {}\0",
        Port_line + 1
    )
    .unwrap();
    // SAFETY: the location and format are NUL-terminated. The sole %lu
    // conversion takes the requested size, not the allocator's minimum size.
    unsafe {
        *Port_errno_location() = Port_errno;
        Port_os_error_at(
            Port_where.as_ptr().cast(),
            c"Error allocating %lu bytes".as_ptr(),
            Port_bytes as c_ulong,
        )
    }
}

/// One item of an output list.
pub(crate) enum Port_item<'a> {
    Port_character(&'a [u8]),
    Port_integer(i32),
    Port_real(f64),
}
impl<'a> From<&'a str> for Port_item<'a> {
    fn from(Port_value: &'a str) -> Self {
        Self::Port_character(Port_value.as_bytes())
    }
}
impl<'a> From<&'a [u8]> for Port_item<'a> {
    fn from(Port_value: &'a [u8]) -> Self {
        Self::Port_character(Port_value)
    }
}
impl From<i32> for Port_item<'_> {
    fn from(Port_value: i32) -> Self {
        Self::Port_integer(Port_value)
    }
}
impl From<f64> for Port_item<'_> {
    fn from(Port_value: f64) -> Self {
        Self::Port_real(Port_value)
    }
}

/// `write(Port_unit,'Port_format') Port_items`, or `write(Port_unit,*)` without a format.
pub(crate) fn Port_write_items(
    Port_unit: c_int,
    Port_format: Option<&str>,
    Port_items: &[Port_item],
) {
    // SAFETY: zero is a value of every field; the library reads and writes this object only
    // between the two calls, and the items and the format stay alive until the second one.
    unsafe {
        let mut Port_dt: Port_st_parameter_dt = core::mem::zeroed();
        Port_dt.Port_unit = Port_unit;
        Port_dt.Port_filename = concat!(file!(), "\0").as_ptr().cast();
        Port_dt.Port_line = line!() as i32;
        match Port_format {
            Some(Port_format) => {
                Port_dt.Port_flags = PORT_IOPARM_DT_HAS_FORMAT;
                Port_dt.Port_format = Port_format.as_ptr().cast();
                Port_dt.Port_format_len = Port_format.len();
            }
            None => Port_dt.Port_flags = PORT_IOPARM_DT_LIST_FORMAT,
        }
        Port_st_write(&raw mut Port_dt);
        for Port_item in Port_items {
            match Port_item {
                Port_item::Port_character(Port_value) => {
                    Port_transfer_character(&raw mut Port_dt, Port_value.as_ptr(), Port_value.len())
                }
                Port_item::Port_integer(Port_value) => {
                    Port_transfer_integer(&raw mut Port_dt, Port_value, 4)
                }
                Port_item::Port_real(Port_value) => {
                    Port_transfer_real(&raw mut Port_dt, Port_value, 8)
                }
            }
        }
        Port_st_write_done(&raw mut Port_dt);
    }
}

/// `write(unit,*) a, b` is `Port_write!(unit, None; a, b)` and `write(unit,'(…)') a, b` is
/// `Port_write!(unit, Some("(…)"); a, b)`. A `print` writes to `output_unit`.
macro_rules! Port_write {
    ($Port_unit:expr, $Port_format:expr; $($Port_value:expr),+ $(,)?) => {
        $crate::port_gfortran::Port_write_items($Port_unit, $Port_format, &[
            $($crate::port_gfortran::Port_item::from($Port_value)),+
        ])
    };
}
pub(crate) use Port_write;

/// `stop 1`.
pub(crate) fn Port_stop_numeric(Port_code: c_int) -> ! {
    // SAFETY: the library ends the process.
    unsafe { Port_gfortran_stop_numeric(Port_code, false) }
}
/// `stop 'text'`.
pub(crate) fn Port_stop_string(Port_text: &str) -> ! {
    // SAFETY: the library reads the text before it ends the process.
    unsafe { Port_gfortran_stop_string(Port_text.as_ptr(), Port_text.len(), false) }
}
