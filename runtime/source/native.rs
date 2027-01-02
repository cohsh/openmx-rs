//! Native system connection for the original-source raw ABI.
//!
//! This module contains no OpenMX numerical formula. Original numerical
//! callees remain Rust functions in their original source modules.
#![deny(unsafe_op_in_unsafe_fn)]
use crate::port_boundary::{Port_unported, Port_unported_after};
use crate::src::FT_VNA::{MPI_Comm, MPI_Datatype, FILE};
use core::ffi::{c_char, c_double, c_int, c_long, c_ulong, c_void};
use core::mem::size_of;

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(pointer: *mut c_void);
    fn rand() -> c_int;
    fn pow(Port_x: c_double, Port_y: c_double) -> c_double;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut FILE;
    fn fclose(file: *mut FILE) -> c_int;
    fn fread(pointer: *mut c_void, size: c_ulong, count: c_ulong, file: *mut FILE) -> c_ulong;
    fn fwrite(pointer: *const c_void, size: c_ulong, count: c_ulong, file: *mut FILE) -> c_ulong;
    fn MPI_Init_thread(
        argc: *mut c_int,
        argv: *mut *mut *mut c_char,
        Port_required: c_int,
        Port_provided: *mut c_int,
    ) -> c_int;
    fn MPI_Abort(comm: MPI_Comm, Port_errorcode: c_int) -> c_int;
    #[link_name = "ompi_mpi_comm_world"]
    static mut PORT_MPI_COMM_WORLD: c_void;
    static mut ompi_mpi_double: c_void;
    fn MPI_Barrier(comm: MPI_Comm) -> c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut c_int) -> c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut c_int) -> c_int;
    fn MPI_Bcast(
        pointer: *mut c_void,
        count: c_int,
        datatype: MPI_Datatype,
        root: c_int,
        comm: MPI_Comm,
    ) -> c_int;
}

/// Initialize native MPI for the original ELPA OpenMP worker calls.
/// Communication uses single/master regions, while MPI_Wtime may run concurrently.
/// # Safety
/// MPI has not been initialized; argc/argv satisfy the native MPI_Init contract.
#[no_mangle]
pub unsafe extern "C" fn port_MPI_Init(argc: *mut c_int, argv: *mut *mut *mut c_char) -> c_int {
    // This native ABI is Open MPI, whose mpi.h assigns MULTIPLE the value 3.
    const PORT_MPI_THREAD_MULTIPLE: c_int = 3;
    let mut Port_provided = 0;
    let Port_ierr =
        unsafe { MPI_Init_thread(argc, argv, PORT_MPI_THREAD_MULTIPLE, &mut Port_provided) };
    if Port_ierr != 0 {
        Port_unported(&format!("MPI_Init_thread failed: {Port_ierr}"));
    }
    if Port_provided < PORT_MPI_THREAD_MULTIPLE {
        Port_unported_after(
            &format!("MPI thread support {Port_provided} is below MPI_THREAD_MULTIPLE"),
            |Port_status| unsafe {
                MPI_Abort((&raw mut PORT_MPI_COMM_WORLD).cast(), Port_status);
            },
        );
    }
    Port_ierr
}

/// The same start for an original Fortran main program, whose MPI_Init has no
/// argument but the error code. Open MPI's own binding passes these to C.
/// # Safety
/// MPI has not been initialized; ierr is null or points to writable storage.
#[no_mangle]
pub unsafe extern "C" fn port_MPI_Init_f08(ierr: *mut c_int) {
    let (mut argc, mut argv) = (0, core::ptr::null_mut());
    let Port_ierr = unsafe { port_MPI_Init(&mut argc, &mut argv) };
    if !ierr.is_null() {
        unsafe { *ierr = Port_ierr };
    }
}

/// # Safety
/// The allocator request and every later use/free obey the native C contract.
#[no_mangle]
pub unsafe extern "C" fn port_malloc(size: usize) -> *mut c_void {
    unsafe { malloc(size) }
}
/// # Safety
/// The pointer is null or a still-live allocation from the matching allocator.
#[no_mangle]
pub unsafe extern "C" fn port_free(pointer: *mut c_void) {
    unsafe { free(pointer) }
}

/// # Safety
/// The requested extent fits the allocator. The caller initializes each
/// element before reading it and releases the allocation with port_free.
pub(crate) unsafe fn port_array<T>(len: usize) -> *mut T {
    unsafe { port_malloc(len * size_of::<T>()).cast() }
}

/// # Safety
/// The extent satisfies port_array for each allocation.
pub(crate) unsafe fn port_arrays<T, const N: usize>(len: usize) -> [*mut T; N] {
    [(); N].map(|_| unsafe { port_array(len) })
}

/// # Safety
/// All non-null pointers are distinct allocations releasable by port_free.
pub(crate) unsafe fn port_free_arrays<T, const N: usize>(arrays: [*mut T; N]) {
    for array in arrays {
        unsafe { port_free(array.cast()) }
    }
}

/// # Safety
/// The rank count is nonnegative. Each side owns a separate count array.
pub(crate) unsafe fn port_counts(ranks: c_int) -> [*mut c_int; 2] {
    unsafe { port_arrays(ranks as usize) }
}

/// Transfer the length first, then exactly that many doubles on the same tag.
///
/// # Safety
/// Both ranks use the same communicator and tag. The outgoing count must
/// fit the readable source and the writable destination on the peer.
pub(crate) unsafe fn port_transfer_doubles(
    comm: crate::port_elpa::MPI_Comm,
    peer: c_int,
    tag: c_int,
    sending: bool,
    count: &mut c_int,
    data: *mut f64,
) {
    use crate::port_elpa::{MPI_Isend, MPI_Recv, MPI_Wait};
    unsafe extern "C" {
        static mut ompi_mpi_int: c_void;
    }
    unsafe {
        let mut status = core::mem::zeroed();
        for payload in [false, true] {
            let (address, length, datatype) = if payload {
                (
                    data.cast::<c_void>(),
                    *count,
                    (&raw mut ompi_mpi_double).cast(),
                )
            } else {
                ((&raw mut *count).cast(), 1, (&raw mut ompi_mpi_int).cast())
            };
            if sending {
                let mut request = core::ptr::null_mut();
                MPI_Isend(address, length, datatype, peer, tag, comm, &raw mut request);
                MPI_Wait(&raw mut request, &raw mut status);
            } else {
                MPI_Recv(address, length, datatype, peer, tag, comm, &raw mut status);
            }
        }
    }
}

/// Allocate a table of separately allocated rows using the C allocator.
/// # Safety
/// All extents are nonnegative and fit the allocator. The caller initializes
/// each element before reading it and releases the table with port_free_matrix.
pub(crate) unsafe fn port_matrix<T>(rows: c_int, cols: impl Fn(c_int) -> usize) -> *mut *mut T {
    unsafe { port_matrix_init(rows, cols, |_, _| {}) }
}

/// Initialize each allocated row before the next allocation.
///
/// # Safety
/// The extents satisfy port_matrix. The callback may only initialize
/// the supplied row within its extent and must leave ownership unchanged.
pub(crate) unsafe fn port_matrix_init<T>(
    rows: c_int,
    cols: impl Fn(c_int) -> usize,
    init: impl Fn(*mut T, usize),
) -> *mut *mut T {
    unsafe {
        let data: *mut *mut T = port_array(rows as usize);
        for i in 0..rows {
            let count = cols(i);
            let row = port_array(count);
            *data.offset(i as isize) = row;
            init(row, count);
        }
        data
    }
}

/// Copy the active block of a one-based matrix without reading either
/// padding axis. A caller need not even provide a pointer in slot zero.
///
/// # Safety
/// For indices 1 through n, the two tables contain valid, disjoint rows
/// with readable source and writable destination elements 1 through n.
pub(crate) unsafe fn port_copy_square<T: Copy>(src: *mut *mut T, dest: *mut *mut T, n: c_int) {
    for row in 1..=n {
        let row = row as usize;
        unsafe {
            let from = (*src.add(row)).add(1);
            let to = (*dest.add(row)).add(1);
            core::ptr::copy_nonoverlapping(from, to, n as usize);
        }
    }
}

#[test]
fn one_based_copy_preserves_the_padding() {
    use core::ptr::null_mut;

    let mut input = [[-1.0, 3.0, 4.0], [-2.0, 5.0, 6.0]];
    let mut output = [[7.0, 0.0, 0.0], [8.0, 0.0, 0.0]];
    let mut src = [null_mut(), input[1].as_mut_ptr(), input[0].as_mut_ptr()];
    let mut dest = [null_mut(), output[0].as_mut_ptr(), output[1].as_mut_ptr()];
    unsafe {
        port_copy_square(src.as_mut_ptr(), dest.as_mut_ptr(), 2);
        port_copy_square::<f64>(null_mut(), null_mut(), 0);
    }
    assert_eq!(output, [[7.0, 5.0, 6.0], [8.0, 3.0, 4.0]]);
}

/// Release the separately allocated rows in order, followed by their table.
/// # Safety
/// The table owns `rows` distinct row allocations. All pointers are freeable by C.
pub(crate) unsafe fn port_free_matrix<T>(data: *mut *mut T, rows: c_int) {
    unsafe {
        for i in 0..rows {
            port_free((*data.offset(i as isize)).cast());
        }
        port_free(data.cast());
    }
}

/// Release the send and receive counts in that order.
/// # Safety
/// The arrays have separate C allocations and no pending MPI requests.
pub(crate) unsafe fn port_free_counts(counts: [*mut c_int; 2]) {
    unsafe { port_free_arrays(counts) }
}

/// # Safety
/// The send and receive tables own one row per rank. The two counts and
/// all four tables have separate allocations and no pending MPI requests.
pub(crate) unsafe fn port_free_exchange(
    numprocs: c_int,
    counts: [*mut c_int; 2],
    indices: [*mut *mut c_int; 2],
    values: [*mut *mut c_double; 2],
) {
    unsafe {
        port_free_counts(counts);
        for table in indices {
            port_free_matrix(table, numprocs);
        }
        for table in values {
            port_free_matrix(table, numprocs);
        }
    }
}

/// # Safety
/// No external code concurrently changes the process C random generator state.
#[no_mangle]
pub unsafe extern "C" fn port_rand() -> c_int {
    unsafe { rand() }
}
/// Preserve Set_XC_Grid's native libm calls, including integer exponents.
/// LLVM otherwise folds some calls to multiplication after loop unrolling;
/// that changes the interpolation matrix by one ULP on the GaAs RFC path.
/// The volatile function-pointer load prevents that intrinsic substitution.
/// # Safety
/// The arguments meet the original source's native libm pow contract.
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn port_Set_XC_Grid_pow(Port_x: c_double, Port_y: c_double) -> c_double {
    let Port_function: unsafe extern "C" fn(c_double, c_double) -> c_double = pow;
    let Port_function = unsafe { core::ptr::read_volatile(&Port_function) };
    unsafe { Port_function(Port_x, Port_y) }
}
/// # Safety
/// Both pointers are live NUL-terminated C strings accepted by native fopen.
#[no_mangle]
pub unsafe extern "C" fn port_fopen(path: *const c_char, mode: *const c_char) -> *mut FILE {
    unsafe { fopen(path, mode) }
}
/// # Safety
/// The FILE pointer is live and closing it obeys all outstanding-use contracts.
#[no_mangle]
pub unsafe extern "C" fn port_fclose(file: *mut FILE) -> c_int {
    unsafe { fclose(file) }
}
/// # Safety
/// FILE and the full writable pointer extent meet the native fread contract.
#[no_mangle]
pub unsafe extern "C" fn port_fread(
    pointer: *mut c_void,
    size: c_ulong,
    count: c_ulong,
    file: *mut FILE,
) -> c_ulong {
    unsafe { fread(pointer, size, count, file) }
}
/// # Safety
/// FILE and every read byte in the pointer extent meet native fwrite's contract.
#[no_mangle]
pub unsafe extern "C" fn port_fwrite(
    pointer: *const c_void,
    size: c_ulong,
    count: c_ulong,
    file: *mut FILE,
) -> c_ulong {
    unsafe { fwrite(pointer, size, count, file) }
}
/// # Safety
/// MPI is live, the communicator is valid, and all ranks follow a compatible protocol.
#[no_mangle]
pub unsafe extern "C" fn port_MPI_Barrier(comm: MPI_Comm) -> c_int {
    unsafe { MPI_Barrier(comm) }
}
/// # Safety
/// MPI/communicator are live; rank points to writable aligned C int storage.
#[no_mangle]
pub unsafe extern "C" fn port_MPI_Comm_rank(comm: MPI_Comm, rank: *mut c_int) -> c_int {
    unsafe { MPI_Comm_rank(comm, rank) }
}
/// # Safety
/// MPI/communicator are live; size points to writable aligned C int storage.
#[no_mangle]
pub unsafe extern "C" fn port_MPI_Comm_size(comm: MPI_Comm, size: *mut c_int) -> c_int {
    unsafe { MPI_Comm_size(comm, size) }
}
/// # Safety
/// MPI is live and comm is a valid process grid communicator.
pub(crate) unsafe fn port_comm_info(comm: MPI_Comm) -> (c_int, c_int) {
    let (mut size, mut rank) = (0, 0);
    unsafe {
        port_MPI_Comm_size(comm, &mut size);
        port_MPI_Comm_rank(comm, &mut rank);
    }
    (size, rank)
}

/// # Safety
/// MPI/handles, datatype, buffer, root, rank metadata and protocol all satisfy MPI_Bcast.
#[no_mangle]
pub unsafe extern "C" fn port_MPI_Bcast(
    pointer: *mut c_void,
    count: c_int,
    datatype: MPI_Datatype,
    root: c_int,
    comm: MPI_Comm,
) -> c_int {
    unsafe { MPI_Bcast(pointer, count, datatype, root, comm) }
}

/// Collect the two transmission rows in the original channel, owner and slot order.
///
/// # Safety
/// All ranks in comm have the same ranks-by-width distribution. Each nonnegative
/// index addresses an initialized real/imaginary pair in both writable rows.
pub(crate) unsafe fn port_gather_transmission(
    comm: MPI_Comm,
    ranks: c_int,
    width: c_int,
    indices: *mut *mut c_int,
    rows: *mut *mut [c_double; 2],
) {
    if ranks < 2 {
        return;
    }
    unsafe {
        for channel in 0..2 {
            for owner in 0..ranks {
                for slot in 0..width {
                    let iw = *(*indices.add(owner as usize)).add(slot as usize);
                    port_MPI_Barrier(comm);
                    // Unused slots contain -1. Index zero stays local in OpenMX.
                    if iw > 0 {
                        let pair = (*rows.add(channel)).add(iw as usize);
                        port_MPI_Bcast(pair.cast(), 2, (&raw mut ompi_mpi_double).cast(), owner, comm);
                    }
                }
            }
        }
    }
}

/// Native connection to the original Rust clock implementation.
/// # Safety
/// t is writable/aligned for one double and no conflicting access occurs.
#[no_mangle]
pub unsafe extern "C" fn port_dtime(t: *mut c_double) {
    unsafe { crate::src::dtime::dtime(t) }
}
/// Synchronize the ranks before reading the interval end in Force and Stress.
/// # Safety
/// All participants must enter the same barrier on the live communicator.
pub(crate) unsafe fn port_elapsed_after_barrier(comm: MPI_Comm, start: c_double) -> c_double {
    unsafe {
        port_MPI_Barrier(comm);
        port_elapsed(start)
    }
}

/// # Safety
/// The same live clock source supplied the start reading.
pub(crate) unsafe fn port_elapsed(start: c_double) -> c_double {
    let mut end = 0.0;
    unsafe { port_dtime(&mut end) };
    end - start
}

/// Native connection to the original Rust PrintMemory implementation.
/// # Safety
/// The crate raw-global contract and PrintMemory's reached string/FILE accesses hold.
#[no_mangle]
pub unsafe extern "C" fn port_PrintMemory(name: *mut c_char, size0: c_long, mode: *mut c_char) {
    unsafe { crate::src::PrintMemory::PrintMemory(name, size0, mode) }
}
/// Original C symbol needed by source callers; the body remains openmx_common::rnd.
/// # Safety
/// The source RNG/global/thread contract holds for the entire call.
#[no_mangle]
pub unsafe extern "C" fn rnd(width: c_double) -> c_double {
    unsafe { crate::src::openmx_common::rnd(width) }
}
