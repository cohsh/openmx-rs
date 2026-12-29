// Original source: source/exx_log.c.
// /*----------------------------------------------------------------------
//   exx_log.c
//
//   simple logging tool
//
//   Coded by M. Toyoda, 16 Dec. 2009
// ----------------------------------------------------------------------*/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: *mut __va_list_tag,
    ) -> ::core::ffi::c_int;
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn time(__timer: *mut time_t) -> time_t;
    fn ctime(__timer: *const time_t) -> *mut ::core::ffi::c_char;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn MPI_Abort(comm: MPI_Comm, errorcode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;

}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type va_list = __gnuc_va_list;
pub type time_t = __time_t;
pub type MPI_Comm = *mut ompi_communicator_t;
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_64(mut __bsx: __uint64_t) -> __uint64_t {
    return ((__bsx as ::core::ffi::c_ulonglong & 0xff00000000000000 as ::core::ffi::c_ulonglong)
        >> 56 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000000000 as ::core::ffi::c_ulonglong)
            >> 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000000000 as ::core::ffi::c_ulonglong)
            >> 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00000000 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000 as ::core::ffi::c_ulonglong)
            << 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000 as ::core::ffi::c_ulonglong)
            << 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00 as ::core::ffi::c_ulonglong)
            << 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff as ::core::ffi::c_ulonglong)
            << 56 as ::core::ffi::c_int) as __uint64_t;
}
#[inline]
unsafe extern "C" fn __uint16_identity(mut __x: __uint16_t) -> __uint16_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint32_identity(mut __x: __uint32_t) -> __uint32_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint64_identity(mut __x: __uint64_t) -> __uint64_t {
    return __x;
}
pub const __ASSERT_FUNCTION: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"EXX_Log_Open\0") };
pub const EXX_ROOT_RANK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const HOST_NAME_MAX: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
unsafe extern "C" fn my_gethostname(mut name: *mut ::core::ffi::c_char, mut length: size_t) {
    let mut env: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    env = getenv(b"HOSTNAME\0" as *const u8 as *const ::core::ffi::c_char);
    if !env.is_null() && strlen(env) != 0 {
        'port_c_scope_2509: {
            strncpy(name, env, length);
            return;
        }
    }
    strncpy(
        name,
        b"host-name-unknown\0" as *const u8 as *const ::core::ffi::c_char,
        length,
    );
}
#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_StdOut(fmt: *const ::core::ffi::c_char) {
    // C-variadic entry: GCC's va_start prologue (x86-64 SysV register save area,
    // first stack argument), then the original body in Port_EXX_Log_StdOut.
    ::core::arch::naked_asm!(
        "push rbp",
        "mov rbp, rsp",
        "sub rsp, 192",
        "mov [rsp], rdi",
        "mov [rsp+8], rsi",
        "mov [rsp+16], rdx",
        "mov [rsp+24], rcx",
        "mov [rsp+32], r8",
        "mov [rsp+40], r9",
        "test al, al",
        "je 2f",
        "movaps [rsp+48], xmm0",
        "movaps [rsp+64], xmm1",
        "movaps [rsp+80], xmm2",
        "movaps [rsp+96], xmm3",
        "movaps [rsp+112], xmm4",
        "movaps [rsp+128], xmm5",
        "movaps [rsp+144], xmm6",
        "movaps [rsp+160], xmm7",
        "2:",
        "lea rax, [rbp+16]",
        "mov [rsp+176], rax",
        "mov rsi, rsp",
        "call {body}",
        "leave",
        "ret",
        body = sym Port_EXX_Log_StdOut,
    )
}
unsafe extern "C" fn Port_EXX_Log_StdOut(
    mut fmt: *const ::core::ffi::c_char,
    Port_frame: *mut Port_va_frame,
) {
    let mut myrank: ::core::ffi::c_int = 0;
    let mut argp: va_list = [__va_list_tag {
        gp_offset: 0,
        fp_offset: 0,
        overflow_arg_area: ::core::ptr::null_mut(),
        reg_save_area: ::core::ptr::null_mut(),
    }];
    MPI_Comm_rank(CGlobals::g_exx_mpicomm, &raw mut myrank);
    if EXX_ROOT_RANK == myrank {
        'port_c_scope_2243: {
            Port_va_start(argp.as_mut_ptr(), Port_frame);
            vfprintf(CGlobals::stdout, fmt, argp.as_mut_ptr());
            fflush(CGlobals::stdout);
        }
    }
}
#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_StdErr(fmt: *const ::core::ffi::c_char) {
    // C-variadic entry: GCC's va_start prologue (x86-64 SysV register save area,
    // first stack argument), then the original body in Port_EXX_Log_StdErr.
    ::core::arch::naked_asm!(
        "push rbp",
        "mov rbp, rsp",
        "sub rsp, 192",
        "mov [rsp], rdi",
        "mov [rsp+8], rsi",
        "mov [rsp+16], rdx",
        "mov [rsp+24], rcx",
        "mov [rsp+32], r8",
        "mov [rsp+40], r9",
        "test al, al",
        "je 2f",
        "movaps [rsp+48], xmm0",
        "movaps [rsp+64], xmm1",
        "movaps [rsp+80], xmm2",
        "movaps [rsp+96], xmm3",
        "movaps [rsp+112], xmm4",
        "movaps [rsp+128], xmm5",
        "movaps [rsp+144], xmm6",
        "movaps [rsp+160], xmm7",
        "2:",
        "lea rax, [rbp+16]",
        "mov [rsp+176], rax",
        "mov rsi, rsp",
        "call {body}",
        "leave",
        "ret",
        body = sym Port_EXX_Log_StdErr,
    )
}
unsafe extern "C" fn Port_EXX_Log_StdErr(
    mut fmt: *const ::core::ffi::c_char,
    Port_frame: *mut Port_va_frame,
) {
    let mut myrank: ::core::ffi::c_int = 0;
    let mut argp: va_list = [__va_list_tag {
        gp_offset: 0,
        fp_offset: 0,
        overflow_arg_area: ::core::ptr::null_mut(),
        reg_save_area: ::core::ptr::null_mut(),
    }];
    MPI_Comm_rank(CGlobals::g_exx_mpicomm, &raw mut myrank);
    if EXX_ROOT_RANK == myrank {
        'port_c_scope_2325: {
            Port_va_start(argp.as_mut_ptr(), Port_frame);
            vfprintf(CGlobals::stderr, fmt, argp.as_mut_ptr());
            fflush(CGlobals::stderr);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Error(
    mut msg: *const ::core::ffi::c_char,
    mut file: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
) {
    fprintf(
        CGlobals::stderr,
        b"***Error in %s (%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
        file,
        line,
    );
    fprintf(
        CGlobals::stderr,
        b"   %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
    );
    MPI_Abort(CGlobals::g_exx_mpicomm, -(1 as ::core::ffi::c_int));
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Warn(
    mut msg: *const ::core::ffi::c_char,
    mut file: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
) {
    fprintf(
        CGlobals::stderr,
        b"***Warning in %s (%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
        file,
        line,
    );
    fprintf(
        CGlobals::stderr,
        b"   %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
    );
}

#[no_mangle]
pub unsafe extern "C" fn EXX_Log_Open() {
    let mut nproc: ::core::ffi::c_int = 0;
    let mut myrank: ::core::ffi::c_int = 0;
    let mut path: [::core::ffi::c_char; EXX_PATHLEN as usize] = [0; EXX_PATHLEN as usize];
    let mut host: [::core::ffi::c_char; 255] = [0; 255];
    let mut loctim: time_t = 0;
    '_port_c_scope_2639: {
        if CGlobals::fp_log.is_null() {
        } else {
            __assert_fail(
                b"NULL == fp_log\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx_log.c\0" as *const u8 as *const ::core::ffi::c_char,
                121 as ::core::ffi::c_uint,
                __ASSERT_FUNCTION.as_ptr(),
            );
        }
    };
    MPI_Comm_rank(CGlobals::g_exx_mpicomm, &raw mut myrank);
    MPI_Comm_size(CGlobals::g_exx_mpicomm, &raw mut nproc);
    sprintf(
        &raw mut path as *mut ::core::ffi::c_char,
        b"log%03d.txt\0" as *const u8 as *const ::core::ffi::c_char,
        myrank,
    );
    CGlobals::fp_log = fopen(
        &raw mut path as *mut ::core::ffi::c_char,
        b"wt\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    fprintf(
        CGlobals::fp_log,
        b"EXX-LOG OPEN\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    time(&raw mut loctim);
    fprintf(
        CGlobals::fp_log,
        b"  DATETIME= %s\0" as *const u8 as *const ::core::ffi::c_char,
        ctime(&raw mut loctim),
    );
    fprintf(
        CGlobals::fp_log,
        b"  MPI_RANK= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        myrank,
    );
    fprintf(
        CGlobals::fp_log,
        b"  MPI_NPROC= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        nproc,
    );
    my_gethostname(
        &raw mut host as *mut ::core::ffi::c_char,
        HOST_NAME_MAX as size_t,
    );
    fprintf(
        CGlobals::fp_log,
        b"  HOSTNAME= %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut host as *mut ::core::ffi::c_char,
    );
    fflush(CGlobals::fp_log);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_Close() {
    let mut loctim: time_t = 0;
    fprintf(
        CGlobals::fp_log,
        b"EXX-LOG CLOSING\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    time(&raw mut loctim);
    fprintf(
        CGlobals::fp_log,
        b"  DATETIME= %s\0" as *const u8 as *const ::core::ffi::c_char,
        ctime(&raw mut loctim),
    );
    fprintf(
        CGlobals::fp_log,
        b"  GOOD-BYE.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fclose(CGlobals::fp_log);
    CGlobals::fp_log = ::core::ptr::null_mut::<FILE>();
}
#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_Print(fmt: *const ::core::ffi::c_char) {
    // C-variadic entry: GCC's va_start prologue (x86-64 SysV register save area,
    // first stack argument), then the original body in Port_EXX_Log_Print.
    ::core::arch::naked_asm!(
        "push rbp",
        "mov rbp, rsp",
        "sub rsp, 192",
        "mov [rsp], rdi",
        "mov [rsp+8], rsi",
        "mov [rsp+16], rdx",
        "mov [rsp+24], rcx",
        "mov [rsp+32], r8",
        "mov [rsp+40], r9",
        "test al, al",
        "je 2f",
        "movaps [rsp+48], xmm0",
        "movaps [rsp+64], xmm1",
        "movaps [rsp+80], xmm2",
        "movaps [rsp+96], xmm3",
        "movaps [rsp+112], xmm4",
        "movaps [rsp+128], xmm5",
        "movaps [rsp+144], xmm6",
        "movaps [rsp+160], xmm7",
        "2:",
        "lea rax, [rbp+16]",
        "mov [rsp+176], rax",
        "mov rsi, rsp",
        "call {body}",
        "leave",
        "ret",
        body = sym Port_EXX_Log_Print,
    )
}
unsafe extern "C" fn Port_EXX_Log_Print(
    mut fmt: *const ::core::ffi::c_char,
    Port_frame: *mut Port_va_frame,
) {
    let mut argp: va_list = [__va_list_tag {
        gp_offset: 0,
        fp_offset: 0,
        overflow_arg_area: ::core::ptr::null_mut(),
        reg_save_area: ::core::ptr::null_mut(),
    }];
    Port_va_start(argp.as_mut_ptr(), Port_frame);
    vfprintf(CGlobals::fp_log, fmt, argp.as_mut_ptr());
    fflush(CGlobals::fp_log);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_Message(mut message: *const ::core::ffi::c_char) {
    Port_variadic::EXX_Log_Print(
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        message,
    );
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_Trace_Integer(
    mut key: *const ::core::ffi::c_char,
    mut val: ::core::ffi::c_int,
) {
    Port_variadic::EXX_Log_Print(
        b"TRACE: %15s= %10d\n\0" as *const u8 as *const ::core::ffi::c_char,
        key,
        val,
    );
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_Trace_Double(
    mut key: *const ::core::ffi::c_char,
    mut val: ::core::ffi::c_double,
) {
    Port_variadic::EXX_Log_Print(
        b"TRACE: %15s= %20.10f\n\0" as *const u8 as *const ::core::ffi::c_char,
        key,
        val,
    );
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_Trace_String(
    mut key: *const ::core::ffi::c_char,
    mut val: *const ::core::ffi::c_char,
) {
    Port_variadic::EXX_Log_Print(
        b"TRACE: %15s= \"%s\"\n\0" as *const u8 as *const ::core::ffi::c_char,
        key,
        val,
    );
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Log_Trace_Vector(
    mut key: *const ::core::ffi::c_char,
    mut val: *const ::core::ffi::c_double,
) {
    Port_variadic::EXX_Log_Print(
        b"TRACE %15s= ( %12.6f, %12.6f, %12.6f )\n\0" as *const u8 as *const ::core::ffi::c_char,
        key,
        *val.offset(0 as ::core::ffi::c_int as isize),
        *val.offset(1 as ::core::ffi::c_int as isize),
        *val.offset(2 as ::core::ffi::c_int as isize),
    );
}

/// Rust-only: register save area that the C-variadic entries pass on (six GP
/// registers, eight XMM registers, address of the first stack argument).
#[repr(C)]
pub struct Port_va_frame {
    Port_gp: [u64; 6],
    Port_fp: [[u64; 2]; 8],
    Port_overflow: *mut ::core::ffi::c_void,
}
/// Rust-only `va_start(argp, fmt)` for one named pointer argument (x86-64 SysV).
unsafe fn Port_va_start(Port_ap: *mut __va_list_tag, Port_frame: *mut Port_va_frame) {
    (*Port_ap).gp_offset = 8;
    (*Port_ap).fp_offset = 48;
    (*Port_ap).overflow_arg_area = (*Port_frame).Port_overflow;
    (*Port_ap).reg_save_area = Port_frame as *mut ::core::ffi::c_void;
}
/// Rust-only C-variadic call view of the original EXX_Log_Print symbol.
mod Port_variadic {
    extern "C" {
        pub fn EXX_Log_Print(fmt: *const ::core::ffi::c_char, ...);
    }
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{MPI_Comm, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_mpicomm: MPI_Comm;
    }
    pub(super) static mut fp_log: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
}

#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}

pub const EXX_PATHLEN: ::core::ffi::c_int = 256;
