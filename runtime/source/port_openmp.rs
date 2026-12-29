//! System-only libgomp boundary; the numerical block stays in its source function.
use core::ffi::{c_long, c_void};
// The build script links libgomp: runtime/Port_link.rs.
unsafe extern "C" {
    fn GOMP_parallel(
        function: Option<unsafe extern "C" fn(*mut c_void)>,
        data: *mut c_void,
        threads: u32,
        flags: u32,
    );
    fn GOMP_loop_static_start(
        start: c_long,
        end: c_long,
        increment: c_long,
        chunk_size: c_long,
        first: *mut c_long,
        last: *mut c_long,
    ) -> bool;
    fn GOMP_loop_static_next(first: *mut c_long, last: *mut c_long) -> bool;
    fn GOMP_loop_end();
    fn GOMP_loop_end_nowait();
    fn GOMP_barrier();
    fn GOMP_critical_start();
    fn GOMP_critical_end();
    fn GOMP_single_start() -> bool;
}

/// Complete the original explicit barrier in the current OpenMP team.
///
/// # Safety
/// Every worker in the current team must encounter this barrier in the same
/// order, with the original shared/private access contract satisfied.
pub unsafe fn port_barrier() {
    unsafe {
        GOMP_barrier();
    }
}
/// Run the original shared parallel region and join before returning.
///
/// # Safety
/// The caller must satisfy the original OpenMP sharing/data-race conditions.
/// Captures remain alive through the synchronous libgomp join. The body must
/// not unwind across the external C callback boundary.
///
/// The shared F and captures are live and legal for all real workers. The
/// caller proves the original shared/private access contract without relying
/// on a Sync bound. Every worker joins before F expires; no worker may unwind.
pub unsafe fn parallel<F: Fn()>(body: &F) {
    unsafe {
        port_parallel_if(true, body);
    }
}

/// Enter the original conditional parallel region, including its serial team.
///
/// # Safety
/// The same sharing, lifetime, and unwinding contract as `parallel` applies.
/// A false condition still enters libgomp with one thread, preserving the
/// original inactive parallel region and its work-sharing environment.
pub unsafe fn port_parallel_if<F: Fn()>(port_condition: bool, body: &F) {
    unsafe {
        port_parallel_num_threads(if port_condition { 0 } else { 1 }, body);
    }
}

/// Run the original parallel region with its explicit `num_threads` value.
/// A zero value retains the runtime's default team size.
///
/// # Safety
/// The same sharing, lifetime, and unwinding contract as `parallel` applies.
pub unsafe fn port_parallel_num_threads<F: Fn()>(port_threads: u32, body: &F) {
    unsafe extern "C" fn trampoline<F: Fn()>(data: *mut c_void) {
        unsafe {
            (&*data.cast::<F>())();
        }
    }
    unsafe {
        GOMP_parallel(
            Some(trampoline::<F>),
            (body as *const F).cast_mut().cast(),
            port_threads,
            0,
        );
    }
}

/// Execute the original single region on the worker selected by libgomp,
/// followed by its implicit barrier on every worker.
///
/// # Safety
/// Every worker must encounter this construct in the same order. The selected
/// worker must satisfy the original shared access contract and must not unwind.
pub unsafe fn port_single<F: FnOnce()>(port_body: F) {
    unsafe {
        if GOMP_single_start() {
            port_body();
        }
        GOMP_barrier();
    }
}

/// Execute the reference GCC/libgomp default static work sharing and its join.
///
/// # Safety
/// Every worker in the current team must encounter the same work-sharing
/// constructs in order. The callback receives its exclusive iteration bounds,
/// must respect the original sharing contract, and must not unwind.
pub unsafe fn port_for_static<F: FnMut(c_long, c_long)>(
    port_start: c_long,
    port_end: c_long,
    port_increment: c_long,
    port_body: F,
) {
    unsafe {
        port_for_static_chunk(port_start, port_end, port_increment, 0, port_body);
    }
}

/// Execute the original static schedule with its explicit chunk size and join.
///
/// # Safety
/// The same team, iteration, sharing, and unwinding contract as
/// `port_for_static` applies. A zero chunk selects libgomp's default static
/// schedule; a positive chunk retains the original cyclic chunk assignment.
pub unsafe fn port_for_static_chunk<F: FnMut(c_long, c_long)>(
    port_start: c_long,
    port_end: c_long,
    port_increment: c_long,
    port_chunk: c_long,
    port_body: F,
) {
    unsafe {
        port_for_static_finish(
            port_start,
            port_end,
            port_increment,
            port_chunk,
            true,
            port_body,
        );
    }
}

/// Complete static work sharing without its barrier, so the original reduction
/// can be merged before the caller performs that barrier.
///
/// # Safety
/// The caller must satisfy the same iteration and team contract as
/// `port_for_static`, and preserve the original synchronization after merging
/// any private reduction values. Shared results must not be used before then.
pub unsafe fn port_for_static_nowait<F: FnMut(c_long, c_long)>(
    port_start: c_long,
    port_end: c_long,
    port_increment: c_long,
    port_body: F,
) {
    unsafe {
        port_for_static_finish(port_start, port_end, port_increment, 0, false, port_body);
    }
}

/// Shared static iteration implementation for both original synchronization modes.
unsafe fn port_for_static_finish<F: FnMut(c_long, c_long)>(
    port_start: c_long,
    port_end: c_long,
    port_increment: c_long,
    port_chunk: c_long,
    port_wait: bool,
    mut port_body: F,
) {
    let mut port_first = 0;
    let mut port_last = 0;
    unsafe {
        if GOMP_loop_static_start(
            port_start,
            port_end,
            port_increment,
            port_chunk,
            &raw mut port_first,
            &raw mut port_last,
        ) {
            loop {
                port_body(port_first, port_last);
                if !GOMP_loop_static_next(&raw mut port_first, &raw mut port_last) {
                    break;
                }
            }
        }
        if port_wait {
            GOMP_loop_end();
        } else {
            GOMP_loop_end_nowait();
        }
    }
}

/// Serialize an original shared update without a data race.
///
/// # Safety
/// The body must not unwind or recursively enter an unnamed OpenMP critical
/// region, and all concurrent accesses to the protected value must participate.
pub unsafe fn port_critical<F: FnOnce()>(port_body: F) {
    unsafe {
        GOMP_critical_start();
        port_body();
        GOMP_critical_end();
    }
}
