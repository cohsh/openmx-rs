// Original source: source/test_pdgemm.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn rand() -> ::core::ffi::c_int;
    fn srand(__seed: ::core::ffi::c_uint);
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn time(__timer: *mut time_t) -> time_t;

    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn MPI_Wtime() -> ::core::ffi::c_double;
    fn Cblacs_pinfo(mypnum: *mut ::core::ffi::c_int, nprocs: *mut ::core::ffi::c_int);
    fn Cblacs_get(
        ConTxt: ::core::ffi::c_int,
        what: ::core::ffi::c_int,
        val: *mut ::core::ffi::c_int,
    );
    fn Cblacs_gridinit(
        context: *mut ::core::ffi::c_int,
        order: *mut ::core::ffi::c_char,
        np_row: ::core::ffi::c_int,
        np_col: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Cblacs_gridinfo(
        ConTxt: ::core::ffi::c_int,
        nprow: *mut ::core::ffi::c_int,
        npcol: *mut ::core::ffi::c_int,
        myrow: *mut ::core::ffi::c_int,
        mycol: *mut ::core::ffi::c_int,
    );
    fn numroc_(
        n: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        iproc: *mut ::core::ffi::c_int,
        isrcproc: *mut ::core::ffi::c_int,
        nprocs: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn descinit_(
        desc: *mut ::core::ffi::c_int,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        mb: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        irsrc: *mut ::core::ffi::c_int,
        icsrc: *mut ::core::ffi::c_int,
        ictxt: *mut ::core::ffi::c_int,
        lld: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn pdgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        ALPHA: *mut ::core::ffi::c_double,
        A: *mut ::core::ffi::c_double,
        IA: *mut ::core::ffi::c_int,
        JA: *mut ::core::ffi::c_int,
        DESCA: *mut ::core::ffi::c_int,
        B: *mut ::core::ffi::c_double,
        IB: *mut ::core::ffi::c_int,
        JB: *mut ::core::ffi::c_int,
        DESCB: *mut ::core::ffi::c_int,
        BETA: *mut ::core::ffi::c_double,
        C: *mut ::core::ffi::c_double,
        IC: *mut ::core::ffi::c_int,
        JC: *mut ::core::ffi::c_int,
        DESCC: *mut ::core::ffi::c_int,
    );
    fn Cblacs_gridexit(context: ::core::ffi::c_int);
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type MPI_Comm = *mut ompi_communicator_t;
pub const RAND_MAX: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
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
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut myrank_mpi: ::core::ffi::c_int = 0;
    let mut nprocs_mpi: ::core::ffi::c_int = 0;
    MPI_Init(&raw mut argc, &raw mut argv);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myrank_mpi);
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut nprocs_mpi);
    let mut ictxt: ::core::ffi::c_int = 0;
    let mut nprow: ::core::ffi::c_int = 0;
    let mut npcol: ::core::ffi::c_int = 0;
    let mut myrow: ::core::ffi::c_int = 0;
    let mut mycol: ::core::ffi::c_int = 0;
    let mut nb: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut itemp: ::core::ffi::c_int = 0;
    let mut _ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut M: ::core::ffi::c_int = 20000 as ::core::ffi::c_int;
    let mut K: ::core::ffi::c_int = 20000 as ::core::ffi::c_int;
    let mut N: ::core::ffi::c_int = 20000 as ::core::ffi::c_int;
    nprow = 2 as ::core::ffi::c_int;
    npcol = 2 as ::core::ffi::c_int;
    nb = 1200 as ::core::ffi::c_int;
    Cblacs_pinfo(&raw mut myrank_mpi, &raw mut nprocs_mpi);
    Cblacs_get(
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
        &raw mut ictxt,
    );
    Cblacs_gridinit(
        &raw mut ictxt,
        b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        nprow,
        npcol,
    );
    Cblacs_gridinfo(
        ictxt,
        &raw mut nprow,
        &raw mut npcol,
        &raw mut myrow,
        &raw mut mycol,
    );
    let mut rA: ::core::ffi::c_int = numroc_(
        &raw mut M,
        &raw mut nb,
        &raw mut myrow,
        &raw mut _ZERO,
        &raw mut nprow,
    );
    let mut cA: ::core::ffi::c_int = numroc_(
        &raw mut K,
        &raw mut nb,
        &raw mut mycol,
        &raw mut _ZERO,
        &raw mut npcol,
    );
    let mut rB: ::core::ffi::c_int = numroc_(
        &raw mut K,
        &raw mut nb,
        &raw mut myrow,
        &raw mut _ZERO,
        &raw mut nprow,
    );
    let mut cB: ::core::ffi::c_int = numroc_(
        &raw mut N,
        &raw mut nb,
        &raw mut mycol,
        &raw mut _ZERO,
        &raw mut npcol,
    );
    let mut rC: ::core::ffi::c_int = numroc_(
        &raw mut M,
        &raw mut nb,
        &raw mut myrow,
        &raw mut _ZERO,
        &raw mut nprow,
    );
    let mut cC: ::core::ffi::c_int = numroc_(
        &raw mut N,
        &raw mut nb,
        &raw mut mycol,
        &raw mut _ZERO,
        &raw mut npcol,
    );
    let mut A: *mut ::core::ffi::c_double = malloc(
        ((rA * cA) as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut B: *mut ::core::ffi::c_double = malloc(
        ((rB * cB) as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut C: *mut ::core::ffi::c_double = malloc(
        ((rC * cC) as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut descA: [::core::ffi::c_int; 9] = [0; 9];
    let mut descB: [::core::ffi::c_int; 9] = [0; 9];
    let mut descC: [::core::ffi::c_int; 9] = [0; 9];
    descinit_(
        &raw mut descA as *mut ::core::ffi::c_int,
        &raw mut M,
        &raw mut K,
        &raw mut nb,
        &raw mut nb,
        &raw mut _ZERO,
        &raw mut _ZERO,
        &raw mut ictxt,
        &raw mut rA,
        &raw mut info,
    );
    descinit_(
        &raw mut descB as *mut ::core::ffi::c_int,
        &raw mut K,
        &raw mut N,
        &raw mut nb,
        &raw mut nb,
        &raw mut _ZERO,
        &raw mut _ZERO,
        &raw mut ictxt,
        &raw mut rB,
        &raw mut info,
    );
    descinit_(
        &raw mut descC as *mut ::core::ffi::c_int,
        &raw mut M,
        &raw mut N,
        &raw mut nb,
        &raw mut nb,
        &raw mut _ZERO,
        &raw mut _ZERO,
        &raw mut ictxt,
        &raw mut rC,
        &raw mut info,
    );
    let mut alpha: ::core::ffi::c_double = 1.0f64;
    let mut beta: ::core::ffi::c_double = 1.0f64;
    let mut start: ::core::ffi::c_double = 0.;
    let mut end: ::core::ffi::c_double = 0.;
    let mut flops: ::core::ffi::c_double = 0.;
    srand((time(NULL.cast::<time_t>()) * myrow as time_t + mycol as time_t) as ::core::ffi::c_uint);
    'port_c_scope_8754: {
        j = 0 as ::core::ffi::c_int;
        while j < rA * cA {
            'port_c_scope_9154: {
                *A.offset(j as isize) = (rand() as ::core::ffi::c_double
                    - RAND_MAX as ::core::ffi::c_double * 0.5f64)
                    / RAND_MAX as ::core::ffi::c_double;
            }
            j += 1;
        }
    }
    'port_c_scope_8755: {
        j = 0 as ::core::ffi::c_int;
        while j < rB * cB {
            'port_c_scope_9117: {
                *B.offset(j as isize) = (rand() as ::core::ffi::c_double
                    - RAND_MAX as ::core::ffi::c_double * 0.5f64)
                    / RAND_MAX as ::core::ffi::c_double;
            }
            j += 1;
        }
    }
    'port_c_scope_8756: {
        j = 0 as ::core::ffi::c_int;
        while j < rC * cC {
            'port_c_scope_9078: {
                *C.offset(j as isize) = (rand() as ::core::ffi::c_double
                    - RAND_MAX as ::core::ffi::c_double * 0.5f64)
                    / RAND_MAX as ::core::ffi::c_double;
            }
            j += 1;
        }
    }
    MPI_Barrier(MPI_COMM_WORLD);
    start = MPI_Wtime();
    pdgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut M,
        &raw mut N,
        &raw mut K,
        &raw mut alpha,
        A,
        &raw mut _ONE,
        &raw mut _ONE,
        &raw mut descA as *mut ::core::ffi::c_int,
        B,
        &raw mut _ONE,
        &raw mut _ONE,
        &raw mut descB as *mut ::core::ffi::c_int,
        &raw mut beta,
        C,
        &raw mut _ONE,
        &raw mut _ONE,
        &raw mut descC as *mut ::core::ffi::c_int,
    );
    MPI_Barrier(MPI_COMM_WORLD);
    end = MPI_Wtime();
    if myrow == 0 as ::core::ffi::c_int && mycol == 0 as ::core::ffi::c_int {
        'port_c_scope_8937: {
            flops = 2 as ::core::ffi::c_int as ::core::ffi::c_double
                * M as ::core::ffi::c_double
                * N as ::core::ffi::c_double
                * K as ::core::ffi::c_double
                / (end - start)
                / 1e9f64;
            printf(
                b"%f Gflops\n\0" as *const u8 as *const ::core::ffi::c_char,
                flops,
            );
        }
    }
    Cblacs_gridexit(0 as ::core::ffi::c_int);
    MPI_Finalize();
    free(A as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(C as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::ompi_predefined_communicator_t;
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}

pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();
