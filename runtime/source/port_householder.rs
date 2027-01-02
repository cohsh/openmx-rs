// The scalar remainder, four-row loop and QR solver use the same symmetric
// rank-two update. The vectors and the active matrix rows are disjoint.
unsafe fn port_update_rows<const ROWS: usize>(
    ac: *mut *mut f64,
    u: *mut f64,
    q: *mut f64,
    i: i32,
    i1: i32,
    n: i32,
) {
    let start = i1 as usize;
    let tmp1 = core::array::from_fn::<_, ROWS, _>(|r| unsafe { *u.add(start + r) });
    let tmp2 = core::array::from_fn::<_, ROWS, _>(|r| unsafe { *q.add(start + r) });
    for j in (i + 1) as usize..=n as usize {
        for r in 0..ROWS {
            unsafe {
                *(*ac.add(start + r)).add(j) -= tmp1[r] * *q.add(j) + tmp2[r] * *u.add(j);
            }
        }
    }
}

// The first QR pass and the shifted solves use only the three live diagonals.
// The corners in columns zero and n + 1 have no entries in the saved matrix.
pub(super) unsafe fn port_initialize_band(src: *mut *mut f64, dest: *mut *mut f64, n: i32) {
    // Only the initial pass writes the two off-band neighbors. The rotation
    // at the last column and the final deflation step use these zeros.
    if n > 0 {
        unsafe {
            *(*dest.add(1)) = 0.0;
            *(*dest.add(n as usize)).add(n as usize + 1) = 0.0;
        }
    }
    unsafe { port_restore_band(src, dest, n) }
}

pub(super) unsafe fn port_restore_band(src: *mut *mut f64, dest: *mut *mut f64, n: i32) {
    for i in 1..=n {
        let first = (i - 1).max(1) as usize;
        let last = (i + 1).min(n) as usize;
        unsafe {
            core::ptr::copy_nonoverlapping(
                (*src.add(i as usize)).add(first),
                (*dest.add(i as usize)).add(first),
                last - first + 1,
            );
        }
    }
}

// Both reductions have already computed r, with their own summation order.
pub(super) unsafe fn port_reduce<const ROWS: usize>(
    ac: *mut *mut f64,
    u: *mut f64,
    p: *mut f64,
    q: *mut f64,
    r: f64,
    i: i32,
    n: i32,
) {
    for k in (i + 1) as usize..=n as usize {
        unsafe { *q.add(k) = *p.add(k) - r * *u.add(k) }
    }
    let mut row = i + 1;
    while row <= n - (ROWS as i32 - 1) {
        unsafe { port_update_rows::<ROWS>(ac, u, q, i, row, n) }
        row += ROWS as i32;
    }
    for k in row..=n {
        unsafe { port_update_rows::<1>(ac, u, q, i, k, n) }
    }
}
