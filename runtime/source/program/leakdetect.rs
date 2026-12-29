// Original source: source/leakdetect.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);

    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn omp_init_lock(_: *mut omp_lock_t);
    fn omp_set_lock(_: *mut omp_lock_t);
    fn omp_unset_lock(_: *mut omp_lock_t);
    fn omp_destroy_lock(_: *mut omp_lock_t);
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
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
pub type uintptr_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct omp_lock_t {
    pub _lk: *mut ::core::ffi::c_void,
}
pub type LeakNode = LeakNode_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LeakNode_ {
    pub ptr: *mut ::core::ffi::c_void,
    pub info: MEM_IN_FILE,
    pub next: *mut LeakNode_,
}
pub type MEM_IN_FILE = MEM_IN_FILE_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct MEM_IN_FILE_ {
    pub size: size_t,
    pub file: *const ::core::ffi::c_char,
    pub line: ::core::ffi::c_uint,
}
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

pub const LEAK_HASH_TABLE_SIZE: ::core::ffi::c_uint = 65521 as ::core::ffi::c_uint;
unsafe extern "C" fn leak_hash_ptr(mut ptr: *const ::core::ffi::c_void) -> size_t {
    let mut x: uintptr_t = ptr as uintptr_t;
    x >>= 4 as ::core::ffi::c_int;
    x ^= x >> 7 as ::core::ffi::c_int;
    x ^= x >> 17 as ::core::ffi::c_int;
    return x.wrapping_rem(CGlobals::mem_table_size as uintptr_t) as size_t;
}
unsafe extern "C" fn leak_table_setup() -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    if !CGlobals::mem_table.is_null() {
        'port_c_scope_2318: {
            return 1 as ::core::ffi::c_int;
        }
    }
    CGlobals::mem_table_size = LEAK_HASH_TABLE_SIZE as size_t;
    CGlobals::mem_table = calloc(
        CGlobals::mem_table_size,
        ::core::mem::size_of::<*mut LeakNode>() as size_t,
    ) as *mut *mut LeakNode;
    if CGlobals::mem_table.is_null() {
        'port_c_scope_2288: {
            CGlobals::mem_table_size = 0 as size_t;
            return 0 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_2253: {
        i = 0 as size_t;
        while i < CGlobals::mem_table_size {
            'port_c_scope_2265: {
                let fresh1 = &raw mut *CGlobals::mem_table.offset(i as isize);
                *fresh1 = ::core::ptr::null_mut::<LeakNode>();
            }
            i = i.wrapping_add(1);
        }
    }
    CGlobals::leak_table_initialized = 1 as ::core::ffi::c_int;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn leak_table_clear_no_lock() {
    let mut i: size_t = 0;
    if CGlobals::mem_table.is_null() {
        'port_c_scope_2222: {
            CGlobals::num_live_mem = 0 as ::core::ffi::c_int;
            CGlobals::num_alloc_mem = 0 as ::core::ffi::c_int;
            return;
        }
    }
    'port_c_scope_2116: {
        i = 0 as size_t;
        while i < CGlobals::mem_table_size {
            'port_c_scope_2132: {
                let mut node: *mut LeakNode = *CGlobals::mem_table.offset(i as isize);
                while !node.is_null() {
                    'port_c_scope_2176: {
                        let mut next: *mut LeakNode = (*node).next as *mut LeakNode;
                        free(node as *mut ::core::ffi::c_void);
                        node = next;
                    }
                }
                let fresh0 = &raw mut *CGlobals::mem_table.offset(i as isize);
                *fresh0 = ::core::ptr::null_mut::<LeakNode>();
            }
            i = i.wrapping_add(1);
        }
    }
    CGlobals::num_live_mem = 0 as ::core::ffi::c_int;
    CGlobals::num_alloc_mem = 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn leak_table_finalize_no_lock() {
    leak_table_clear_no_lock();
    if !CGlobals::mem_table.is_null() {
        'port_c_scope_2996: {
            free(CGlobals::mem_table as *mut ::core::ffi::c_void);
            CGlobals::mem_table = ::core::ptr::null_mut::<*mut LeakNode>();
        }
    }
    CGlobals::mem_table_size = 0 as size_t;
    CGlobals::leak_table_initialized = 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn leak_table_insert_no_lock(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut file: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_uint,
) {
    let mut idx: size_t = 0;
    let mut node: *mut LeakNode = ::core::ptr::null_mut::<LeakNode>();
    if ptr.is_null() {
        'port_c_scope_2597: {
            return;
        }
    }
    if CGlobals::leak_table_initialized == 0 && leak_table_setup() == 0 {
        'port_c_scope_2587: {
            return;
        }
    }
    idx = leak_hash_ptr(ptr);
    node = malloc(::core::mem::size_of::<LeakNode>() as size_t) as *mut LeakNode;
    if node.is_null() {
        'port_c_scope_2522: {
            return;
        }
    }
    (*node).ptr = ptr;
    (*node).info.size = size;
    (*node).info.file = file;
    (*node).info.line = line;
    (*node).next = *CGlobals::mem_table.offset(idx as isize) as *mut LeakNode_;
    let fresh2 = &raw mut *CGlobals::mem_table.offset(idx as isize);
    *fresh2 = node;
    CGlobals::num_alloc_mem += 1;
    CGlobals::num_live_mem += 1;
}
unsafe extern "C" fn leak_table_erase_no_lock(mut ptr: *mut ::core::ffi::c_void) {
    let mut idx: size_t = 0;
    let mut node: *mut LeakNode = ::core::ptr::null_mut::<LeakNode>();
    let mut prev: *mut LeakNode = ::core::ptr::null_mut::<LeakNode>();
    if ptr.is_null() || CGlobals::mem_table.is_null() {
        'port_c_scope_2767: {
            return;
        }
    }
    idx = leak_hash_ptr(ptr);
    node = *CGlobals::mem_table.offset(idx as isize);
    prev = ::core::ptr::null_mut::<LeakNode>();
    while !node.is_null() {
        'port_c_scope_2672: {
            if (*node).ptr == ptr {
                'port_c_scope_2689: {
                    if prev.is_null() {
                        'port_c_scope_2703: {
                            let fresh3 = &raw mut *CGlobals::mem_table.offset(idx as isize);
                            *fresh3 = (*node).next as *mut LeakNode;
                        }
                    } else {
                        'port_c_scope_2704: {
                            (*prev).next = (*node).next;
                        }
                    }
                    free(node as *mut ::core::ffi::c_void);
                    CGlobals::num_live_mem -= 1;
                    return;
                }
            }
            prev = node;
            node = (*node).next as *mut LeakNode;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn leak_detect_init() {
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut myid,
    );
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_2355: {
            printf(
                b"LEAK_DETECT init---------------------------\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    if CGlobals::lock_initialized == 0 {
        'port_c_scope_2337: {
            omp_init_lock(&raw mut CGlobals::lock);
            CGlobals::lock_initialized = 1 as ::core::ffi::c_int;
        }
    }
    omp_set_lock(&raw mut CGlobals::lock);
    if CGlobals::leak_table_initialized == 0 {
        'port_c_scope_2239: {
            leak_table_setup();
        }
    }
    leak_table_clear_no_lock();
    omp_unset_lock(&raw mut CGlobals::lock);
}
#[no_mangle]
pub unsafe extern "C" fn leak_detect_malloc(
    mut size: size_t,
    mut file: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = malloc(size);
    if ptr.is_null() {
        'port_c_scope_2624: {
            return NULL;
        }
    }
    if CGlobals::lock_initialized == 0 {
        'port_c_scope_2610: {
            omp_init_lock(&raw mut CGlobals::lock);
            CGlobals::lock_initialized = 1 as ::core::ffi::c_int;
        }
    }
    omp_set_lock(&raw mut CGlobals::lock);
    leak_table_insert_no_lock(ptr, size, file, line);
    omp_unset_lock(&raw mut CGlobals::lock);
    return ptr;
}
#[no_mangle]
pub unsafe extern "C" fn leak_detect_free(mut ptr: *mut ::core::ffi::c_void) {
    if CGlobals::lock_initialized != 0 {
        'port_c_scope_2646: {
            omp_set_lock(&raw mut CGlobals::lock);
            leak_table_erase_no_lock(ptr);
            omp_unset_lock(&raw mut CGlobals::lock);
        }
    }
    free(ptr);
}
#[no_mangle]
pub unsafe extern "C" fn leak_detect_check() {
    let mut myid: ::core::ffi::c_int = 0;
    let mut i: size_t = 0;
    MPI_Comm_rank(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut myid,
    );
    if CGlobals::lock_initialized == 0 {
        'port_c_scope_2931: {
            omp_init_lock(&raw mut CGlobals::lock);
            CGlobals::lock_initialized = 1 as ::core::ffi::c_int;
        }
    }
    omp_set_lock(&raw mut CGlobals::lock);
    printf(
        b"ID=%2d LEAK_DETECT result (%d / %d)-----------------------\n\0" as *const u8
            as *const ::core::ffi::c_char,
        myid,
        CGlobals::num_live_mem,
        CGlobals::num_alloc_mem,
    );
    fflush(CGlobals::stdout);
    if !CGlobals::mem_table.is_null() {
        'port_c_scope_2805: {
            'port_c_scope_2806: {
                i = 0 as size_t;
                while i < CGlobals::mem_table_size {
                    'port_c_scope_2810: {
                        let mut node: *mut LeakNode = *CGlobals::mem_table.offset(i as isize);
                        while !node.is_null() {
                            'port_c_scope_2814: {
                                printf(
                                    b"ID=%2d memory leak!, addr:%p\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    myid,
                                    (*node).ptr,
                                );
                                printf(
                                    b" size:%u\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*node).info.size as ::core::ffi::c_uint,
                                );
                                printf(
                                    b" file,line:%s:%u\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*node).info.file,
                                    (*node).info.line,
                                );
                                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                fflush(CGlobals::stdout);
                                node = (*node).next as *mut LeakNode;
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
    }
    omp_unset_lock(&raw mut CGlobals::lock);
}
#[no_mangle]
pub unsafe extern "C" fn leak_detect_finalize() {
    if CGlobals::lock_initialized == 0 {
        'port_c_scope_3026: {
            return;
        }
    }
    omp_set_lock(&raw mut CGlobals::lock);
    leak_table_finalize_no_lock();
    omp_unset_lock(&raw mut CGlobals::lock);
    omp_destroy_lock(&raw mut CGlobals::lock);
    CGlobals::lock_initialized = 0 as ::core::ffi::c_int;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{omp_lock_t, ompi_predefined_communicator_t, size_t, LeakNode, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    pub(super) static mut num_alloc_mem: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    pub(super) static mut num_live_mem: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    pub(super) static mut mem_table: *mut *mut LeakNode =
        ::core::ptr::null::<*mut LeakNode>() as *mut *mut LeakNode;
    pub(super) static mut mem_table_size: size_t = 0 as size_t;
    pub(super) static mut leak_table_initialized: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    pub(super) static mut lock_initialized: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    pub(super) static mut lock: omp_lock_t = omp_lock_t {
        _lk: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    };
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
#[repr(C)]
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}
