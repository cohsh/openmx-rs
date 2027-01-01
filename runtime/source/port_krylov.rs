// Shared products of source/Krylov.c, including the SSE2 and scalar remainder loops.
// The caller supplies the original dimensions and row pointers for each block.
use super::{_mm_add_pd, _mm_loadu_pd, _mm_mul_pd, _mm_setzero_pd, _mm_storeu_pd, CGlobals};

pub(super) type Matrix = *mut *mut f64;

pub(super) unsafe fn size(Mc_AN: i32) -> i32 {
    *CGlobals::EKC_core_size.offset(Mc_AN as isize)
}

unsafe fn row(a: Matrix, m: i32) -> *mut f64 {
    *a.offset(m as isize)
}

// The first part of each group of four columns goes into one register and
// the second part into another. Only the basis rotation carries these sums
// across several layers and adds the scalar remainders before the reduction.
unsafe fn products(
    rows: i32,
    cols: i32,
    triangle: bool,
    length: i32,
    layers: Option<i32>,
    operands: impl Fn(i32, i32, i32) -> (*const f64, *const f64),
    mut store: impl FnMut(i32, i32, f64),
) {
    let mut m = 0;
    while m < rows {
        let lanes = if rows - m >= 4 { 4 } else { 1 };
        for n in (if triangle { m } else { 0 })..cols {
            let mut mm_sum = [[_mm_setzero_pd(); 2]; 4];
            let mut sums = [0.0; 4];
            for rl in 0..layers.unwrap_or(1) {
                let mut k = 0;
                if lanes == 4 {
                    while k < length - 3 {
                        let right = operands(m, n, rl).1.offset(k as isize);
                        let mmTmp0 = _mm_loadu_pd(right);
                        let mmTmp1 = _mm_loadu_pd(right.add(2));
                        for (r, pair) in mm_sum.iter_mut().enumerate() {
                            let left = operands(m + r as i32, n, rl).0.offset(k as isize);
                            for (half, value) in [mmTmp0, mmTmp1].into_iter().enumerate() {
                                let term = _mm_mul_pd(_mm_loadu_pd(left.add(2 * half)), value);
                                pair[half] = _mm_add_pd(pair[half], term);
                            }
                        }
                        k += 4;
                    }
                    if layers.is_none() {
                        for (sum, pair) in sums.iter_mut().zip(mm_sum) {
                            *sum = horizontal(pair);
                        }
                    }
                }
                while k < length {
                    for r in 0..lanes {
                        let (left, right) = operands(m + r, n, rl);
                        let (a, b) = (*left.offset(k as isize), *right.offset(k as isize));
                        sums[r as usize] += if layers.is_some() { b * a } else { a * b };
                    }
                    k += 1;
                }
            }
            for r in 0..lanes {
                let mut sum = sums[r as usize];
                if lanes == 4 && layers.is_some() {
                    sum += horizontal(mm_sum[r as usize]);
                }
                store(m + r, n, sum);
            }
        }
        m += lanes;
    }
}

unsafe fn horizontal(pair: [super::__m128d; 2]) -> f64 {
    let mut mmArr = [0.0; 2];
    _mm_storeu_pd(mmArr.as_mut_ptr(), _mm_add_pd(pair[0], pair[1]));
    mmArr[0] + mmArr[1]
}

pub(super) enum Input {
    Rows(Matrix),
    Strided(*mut f64, i32),
}

impl Input {
    unsafe fn at(&self, n: i32, k: i32) -> *mut f64 {
        match *self {
            Self::Rows(a) => row(a, n).offset(k as isize),
            Self::Strided(a, stride) => a.offset((n * stride + k) as isize),
        }
    }
}

pub(super) unsafe fn orbital(
    Krylov_U: *mut Matrix,
    spin: i32,
    Mc_AN: i32,
    rl: i32,
    KU_d1: i32,
    KU_d2: i32,
) -> Input {
    Input::Strided(
        row(*Krylov_U.offset(spin as isize), Mc_AN).offset((rl * KU_d1) as isize),
        KU_d2,
    )
}

// An embedding block visits only the outer columns. Its packed orbitals
// reserve the leading element, unlike the other row arrays.
pub(super) unsafe fn patch(
    Mc_AN: i32,
    ct_AN: i32,
    MP: *mut i32,
    can: i32,
    Msize2: *mut i32,
    shell: Option<(i32, bool)>,
    block: *mut *mut Matrix,
    source: Input,
    dest: Matrix,
    clock: Option<*mut f64>,
) {
    for n in 0..size(Mc_AN) {
        row(dest, n).write_bytes(0, *Msize2.offset(Mc_AN as isize) as usize);
    }
    let (first, last, start) = match shell {
        None => (0, can, 0),
        Some((fan, false)) => (0, fan, fan + 1),
        Some((fan, true)) => (fan + 1, can, fan + 1),
    };
    let neighbor = |i: i32| *(*CGlobals::natn.offset(ct_AN as isize)).offset(i as isize);
    let orbitals = |ig: i32| {
        *CGlobals::Spe_Total_CNO.offset(*CGlobals::WhatSpecies.offset(ig as isize) as isize)
    };
    for i in first..=last {
        let ig = neighbor(i);
        let ian = orbitals(ig);
        let Anum = *MP.offset(i as isize) - 1;
        let ih = *CGlobals::S_G2M.offset(ig as isize);
        for j in start..=can {
            let kl =
                *(*(*CGlobals::RMI1.offset(Mc_AN as isize)).offset(i as isize)).offset(j as isize);
            let jg = neighbor(j);
            let jan = orbitals(jg);
            let Bnum = *MP.offset(j as isize) - i32::from(shell.is_none());
            if kl < 0 {
                continue;
            }
            let (mut stime, mut etime) = (0.0, 0.0);
            if clock.is_some() {
                super::dtime(&raw mut stime);
            }
            products(
                ian,
                size(Mc_AN),
                false,
                jan,
                None,
                |m, n, _| {
                    (
                        row(*(*block.offset(ih as isize)).offset(kl as isize), m),
                        source.at(n, Bnum),
                    )
                },
                |m, n, sum| *row(dest, n).offset((Anum + m) as isize) += sum,
            );
            if let Some(t) = clock {
                super::dtime(&raw mut etime);
                *t += etime - stime;
            }
        }
    }
}

pub(super) unsafe fn inverse(
    Mc_AN: i32,
    Msize2: *mut i32,
    invS: Matrix,
    tmpvec1: Matrix,
    tmpvec0: Matrix,
) {
    let count = *Msize2.offset(Mc_AN as isize);
    products(
        count,
        size(Mc_AN),
        false,
        count,
        None,
        |i, n, _| (row(invS, i), row(tmpvec1, n)),
        |i, n, sum| *row(tmpvec0, n).offset(i as isize) = sum,
    );
}

pub(super) unsafe fn project(
    Mc_AN: i32,
    Msize2: *mut i32,
    left: Matrix,
    right: Matrix,
    dest: Matrix,
    symmetry: Option<(i32, i32)>,
    triangle: bool,
) {
    let width = size(Mc_AN);
    products(
        width,
        width,
        triangle,
        *Msize2.offset(Mc_AN as isize),
        None,
        |m, n, _| (row(left, m), row(right, n)),
        |m, n, sum| {
            let (i, j) = match symmetry {
                Some((rl0, rl)) => (rl0 * width + m + 1, rl * width + n + 1),
                None => (m, n),
            };
            *row(dest, i).offset(j as isize) = sum;
            if symmetry.is_some() {
                *row(dest, j).offset(i as isize) = sum;
            }
        },
    );
}

pub(super) unsafe fn embedding(
    Mc_AN: i32,
    rl0: i32,
    rl: i32,
    start: Option<*mut i32>,
    end: *mut i32,
    source: Input,
    tmpvec1: Matrix,
    dest: Matrix,
) {
    let width = size(Mc_AN);
    let first = start.map_or(0, |p| *p.offset(Mc_AN as isize));
    products(
        width,
        width,
        false,
        *end.offset(Mc_AN as isize) - first,
        None,
        |m, n, _| {
            (
                source.at(m, first + 1),
                row(tmpvec1, n).offset(first as isize),
            )
        },
        |m, n, sum| {
            let value = row(dest, rl0 * width + m + 1).offset((rl * width + n + 1) as isize);
            if start.is_some() {
                *value += sum;
            } else {
                *value = sum;
            }
        },
    );
}

pub(super) unsafe fn rotate(Mc_AN: i32, i: i32, Utmp: Matrix, FS: Matrix, U0: *mut Matrix) {
    let width = size(Mc_AN);
    let layers = depth(Mc_AN);
    for rl in 0..layers {
        for n in 0..width {
            *row(Utmp, rl).offset(n as isize) = *row(*U0.offset(rl as isize), n).offset(i as isize);
        }
    }
    products(
        layers * width,
        1,
        false,
        width,
        Some(layers),
        |m1, _, rl| {
            (
                row(FS, m1 + 1).offset((rl * width + 1) as isize),
                row(Utmp, rl),
            )
        },
        |m1, _, sum| *row(*U0.offset((m1 / width) as isize), m1 % width).offset(i as isize) = sum,
    );
}

// Each worker rotates independent columns, with its own array of saved inputs.
unsafe fn matrix(rows: i32, cols: i32) -> Matrix {
    let data = super::malloc((rows as usize * core::mem::size_of::<*mut f64>()) as super::size_t)
        as Matrix;
    for i in 0..rows {
        *data.offset(i as isize) =
            super::malloc((cols as usize * core::mem::size_of::<f64>()) as super::size_t)
                as *mut f64;
    }
    data
}

pub(super) unsafe fn square(n: i32) -> Matrix {
    matrix(n, n)
}

pub(super) unsafe fn free_matrix(data: Matrix, rows: i32) {
    for i in 0..rows {
        super::free(row(data, i).cast());
    }
    super::free(data.cast());
}

unsafe fn depth(Mc_AN: i32) -> i32 {
    *CGlobals::rlmax_EC.offset(Mc_AN as isize)
}

pub(super) unsafe fn allocate(Mc_AN: i32) -> Matrix {
    matrix(depth(Mc_AN), size(Mc_AN))
}

pub(super) unsafe fn release(Mc_AN: i32, data: Matrix) {
    free_matrix(data, depth(Mc_AN))
}

pub(super) unsafe fn parallel(rows: i32, cols: i32, count: i32, action: impl Fn(i32, Matrix)) {
    crate::port_openmp::parallel(&|| {
        let scratch = matrix(rows, cols);
        let OMPID = super::omp_get_thread_num();
        let Nthrds = super::omp_get_num_threads();
        let _ = super::omp_get_num_procs();
        let mut i = OMPID;
        while i < count {
            action(i, scratch);
            i += Nthrds;
        }
        free_matrix(scratch, rows);
    });
}

pub(super) unsafe fn parallel_rotation(Mc_AN: i32, Msize2: *mut i32, FS: Matrix, U0: *mut Matrix) {
    parallel(
        depth(Mc_AN),
        size(Mc_AN),
        *Msize2.offset(Mc_AN as isize),
        |i, Utmp| rotate(Mc_AN, i, Utmp, FS, U0),
    );
}

pub(super) unsafe fn solve_core(
    threaded: bool,
    Mc_AN: i32,
    tmpmat0: Matrix,
    ko: *mut f64,
    iko: *mut f64,
    cutoff_value: f64,
    report: Option<i32>,
) -> i32 {
    let n = size(Mc_AN);
    if n == 1 {
        let value = row(tmpmat0, 1).add(1);
        *ko.add(1) = *value;
        *value = 1.0;
    } else {
        diagonalize(threaded, tmpmat0, ko, n, n);
    }
    weights(ko, iko, n, cutoff_value, Report::Core(report))
}

pub(super) enum Report {
    Core(Option<i32>),
    Basis(i32, Option<i32>),
}

pub(super) unsafe fn weights(
    ko: *mut f64,
    iko: *mut f64,
    n: i32,
    cutoff_value: f64,
    mode: Report,
) -> i32 {
    const EIGENVALUE_WIDTH: i32 = 18;
    let mut ZeroNum = 0;
    for i in 1..=n {
        let x = ko.offset(i as isize);
        let y = iko.offset(i as isize);
        if super::error_check == 1 {
            if let Report::Basis(Mc_AN, spin) = mode {
                if let Some(spin) = spin {
                    super::printf(
                        c"spin=%2d Mc_AN=%2d i=%3d ko[i]=%*.15f\n".as_ptr(),
                        spin,
                        Mc_AN,
                        i,
                        EIGENVALUE_WIDTH,
                        *x,
                    );
                } else {
                    super::printf(
                        c"Mc_AN=%2d i=%3d ko[i]=%*.15f\n".as_ptr(),
                        Mc_AN,
                        i,
                        EIGENVALUE_WIDTH,
                        *x,
                    );
                }
            }
        }
        if cutoff_value < *x {
            if !matches!(mode, Report::Basis(_, None)) {
                *x = super::sqrt(super::fabs(*x));
            }
            *y = 1.0 / *x;
        } else {
            ZeroNum += 1;
            *x = 0.0;
            *y = 0.0;
        }
        if let Report::Core(Some(rl)) = mode {
            super::printf(c"rl=%3d ko=%*.15f\n".as_ptr(), rl, EIGENVALUE_WIDTH, *x);
        }
    }
    if super::error_check == 1 {
        if let Report::Basis(Mc_AN, Some(spin)) = mode {
            super::printf(
                c"spin=%2d Mc_AN=%2d ZeroNum=%2d\n".as_ptr(),
                spin,
                Mc_AN,
                ZeroNum,
            );
        }
    }
    ZeroNum
}

// The threaded variants try three local solvers. The serial variants use
// the common driver, which has its own selection and retry logic.
pub(super) unsafe fn diagonalize(threaded: bool, a: Matrix, ko: *mut f64, n: i32, EVmax: i32) {
    if !threaded {
        super::Eigen_lapack(a, ko, n, EVmax);
    } else if super::Eigen_lapack_d(a, ko, n, EVmax) != 0
        && super::Eigen_lapack_x(a, ko, n, EVmax) != 0
    {
        super::Eigen_lapack_r(a, ko, n, EVmax);
    }
}

unsafe fn basis(
    Mc_AN: i32,
    ct_AN: i32,
    MP: *mut i32,
    can: i32,
    Msize2: *mut i32,
    OLP0: *mut *mut Matrix,
    U0: *mut Matrix,
    tmpvec1: Matrix,
    FS: Matrix,
    rl: i32,
) {
    patch(
        Mc_AN,
        ct_AN,
        MP,
        can,
        Msize2,
        None,
        OLP0,
        Input::Rows(*U0.offset(rl as isize)),
        tmpvec1,
        None,
    );
    for rl0 in rl..depth(Mc_AN) {
        project(
            Mc_AN,
            Msize2,
            *U0.offset(rl0 as isize),
            tmpvec1,
            FS,
            Some((rl0, rl)),
            false,
        );
    }
}

pub(super) unsafe fn shell(
    Mc_AN: i32,
    ct_AN: i32,
    MP: *mut i32,
    fan: i32,
    can: i32,
    outer: bool,
    spin: i32,
    rl: i32,
    KU_d1: i32,
    KU_d2: i32,
    Hks: *mut *mut *mut Matrix,
    Krylov_U: *mut Matrix,
    Msize: *mut i32,
    Msize2: *mut i32,
    tmpvec1: Matrix,
    EC_matrix: *mut *mut Matrix,
    clocks: Option<(*mut f64, *mut f64)>,
) {
    let vector = |layer| orbital(Krylov_U, spin, Mc_AN, layer, KU_d1, KU_d2);
    patch(
        Mc_AN,
        ct_AN,
        MP,
        can,
        Msize2,
        Some((fan, outer)),
        *Hks.offset(spin as isize),
        vector(rl),
        tmpvec1,
        clocks.map(|t| t.0),
    );
    let (mut stime, mut etime) = (0.0, 0.0);
    if clocks.is_some() {
        super::dtime(&raw mut stime);
    }
    let (first, end) = if outer {
        (Some(Msize), Msize2)
    } else {
        (None, Msize)
    };
    for rl0 in 0..depth(Mc_AN) {
        embedding(
            Mc_AN,
            rl0,
            rl,
            first,
            end,
            vector(rl0),
            tmpvec1,
            *(*EC_matrix.offset(spin as isize)).offset(Mc_AN as isize),
        );
    }
    if let Some((_, clock)) = clocks {
        super::dtime(&raw mut etime);
        *clock += etime - stime;
    }
}

pub(super) unsafe fn solve_basis(
    threaded: bool,
    FS: Matrix,
    ko: *mut f64,
    Mc_AN: i32,
    sizes: *mut i32,
) {
    let n = *sizes.offset(Mc_AN as isize);
    diagonalize(threaded, FS, ko, n, n);
}

pub(super) unsafe fn workspace(
    Mc_AN: i32,
    Msize: *mut i32,
    Msize2: *mut i32,
    Msize3: *mut i32,
) -> (i32, i32, i32, Matrix, *mut Matrix) {
    let csize = (*Msize.offset(Mc_AN as isize)).max(*Msize3.offset(Mc_AN as isize)) + 40;
    let KU_d2 = *Msize2.offset(Mc_AN as isize);
    let width = size(Mc_AN);
    let count = depth(Mc_AN);
    let Utmp = allocate(Mc_AN);
    let U0 = super::malloc((count as usize * core::mem::size_of::<Matrix>()) as super::size_t)
        as *mut Matrix;
    for i in 0..count {
        let a = matrix(width, KU_d2 + 3);
        *U0.offset(i as isize) = a;
        for j in 0..width {
            row(a, j).write_bytes(0, (KU_d2 + 3) as usize);
        }
    }
    (csize, width * KU_d2, KU_d2, Utmp, U0)
}

pub(super) unsafe fn finish(Mc_AN: i32, Utmp: Matrix, U0: *mut Matrix) {
    release(Mc_AN, Utmp);
    for i in 0..depth(Mc_AN) {
        free_matrix(*U0.offset(i as isize), size(Mc_AN));
    }
    super::free(U0.cast());
}

pub(super) unsafe fn rotate_columns(
    Mc_AN: i32,
    Msize2: *mut i32,
    Utmp: Matrix,
    FS: Matrix,
    U0: *mut Matrix,
) {
    for i in 0..*Msize2.offset(Mc_AN as isize) {
        rotate(Mc_AN, i, Utmp, FS, U0);
    }
}

pub(super) unsafe fn build_basis(
    Mc_AN: i32,
    ct_AN: i32,
    MP: *mut i32,
    can: i32,
    Msize2: *mut i32,
    OLP0: *mut *mut Matrix,
    U0: *mut Matrix,
    tmpvec1: Matrix,
    FS: Matrix,
    scratch: Option<i32>,
) {
    let fill = |rl, workspace| basis(Mc_AN, ct_AN, MP, can, Msize2, OLP0, U0, workspace, FS, rl);
    if let Some(cols) = scratch {
        parallel(CGlobals::EKC_core_size_max, cols, depth(Mc_AN), fill);
    } else {
        for rl in 0..depth(Mc_AN) {
            fill(rl, tmpvec1);
        }
    }
}

// Only the diagnostic clock is conditional. The operation always runs.
pub(super) unsafe fn timed(total: *mut f64, operation: impl FnOnce()) {
    let (mut Stime1, mut Etime1) = (0.0, 0.0);
    if super::measure_time == 1 {
        super::dtime(&raw mut Stime1);
    }
    operation();
    if super::measure_time == 1 {
        super::dtime(&raw mut Etime1);
        *total += Etime1 - Stime1;
    }
}

pub(super) unsafe fn neighbors(Mc_AN: i32) -> (i32, i32, i32, i32, i32, i32) {
    let ct_AN = *CGlobals::M2G.offset(Mc_AN as isize);
    let fan = *CGlobals::FNAN.offset(ct_AN as isize);
    let san = *CGlobals::SNAN.offset(ct_AN as isize);
    let can = fan + san;
    let wan = *CGlobals::WhatSpecies.offset(ct_AN as isize);
    let ct_on = *CGlobals::Spe_Total_CNO.offset(wan as isize);
    (ct_AN, fan, san, can, wan, ct_on)
}

pub(super) unsafe fn embed(
    spin: i32,
    Mc_AN: i32,
    Hks: *mut *mut *mut Matrix,
    Krylov_U: *mut Matrix,
    EC_matrix: *mut *mut Matrix,
    MP: *mut i32,
    Msize: *mut i32,
    Msize2: *mut i32,
    Msize3: *mut i32,
    tmpvec1: Matrix,
    scratch: Option<(i32, i32)>,
) {
    let (ct_AN, fan, _, can, _, _) = neighbors(Mc_AN);
    let KU_d2 = *Msize2.offset(Mc_AN as isize);
    let KU_d1 = size(Mc_AN) * KU_d2;
    let mut times = [0.0; 4];
    for outer in [false, true] {
        if outer {
            // The contribution from the first shell is added to its transpose, including the diagonal.
            let ec = *(*EC_matrix.offset(spin as isize)).offset(Mc_AN as isize);
            let count = *Msize3.offset(Mc_AN as isize);
            for i in 1..=count {
                for j in i..=count {
                    let a = row(ec, i).offset(j as isize);
                    let b = row(ec, j).offset(i as isize);
                    let tmp3 = *a + *b;
                    *a = tmp3;
                    *b = tmp3;
                }
            }
        }
        let clocks = if scratch.is_none() && super::measure_time == 1 {
            let p = times.as_mut_ptr().add(2 * usize::from(outer));
            Some((p, p.add(1)))
        } else {
            None
        };
        let run = |rl, work| {
            shell(
                Mc_AN, ct_AN, MP, fan, can, outer, spin, rl, KU_d1, KU_d2, Hks, Krylov_U, Msize,
                Msize2, work, EC_matrix, clocks,
            )
        };
        if let Some((rows, cols)) = scratch {
            parallel(rows, cols, depth(Mc_AN), run);
        } else {
            for rl in 0..depth(Mc_AN) {
                run(rl, tmpvec1);
            }
        }
    }
    if scratch.is_none() && super::measure_time == 1 {
        super::printf(
            c"Embedding_Matrix time1=%5.3f time2=%5.3f time3=%5.3f time4=%5.3f\n".as_ptr(),
            times[0],
            times[1],
            times[2],
            times[3],
        );
    }
}

pub(super) unsafe fn scale_basis(
    Mc_AN: i32,
    Msize3: *mut i32,
    spin: i32,
    FS: Matrix,
    ko: *mut f64,
    iko: *mut f64,
) -> i32 {
    let n = *Msize3.offset(Mc_AN as isize);
    let ZeroNum = weights(
        ko,
        iko,
        n,
        super::cutoff_value,
        Report::Basis(Mc_AN, Some(spin)),
    );
    for i in 1..=n {
        for j in 1..=n {
            *row(FS, i).offset(j as isize) *= *iko.offset(j as isize);
        }
    }
    for i in 1..=n {
        for j in i + 1..=n {
            core::ptr::swap(row(FS, i).offset(j as isize), row(FS, j).offset(i as isize));
        }
    }
    ZeroNum
}

unsafe fn spectrum_size(Mc_AN: i32, levels: *mut i32) -> i32 {
    (*levels.offset(Mc_AN as isize) + 2) * size(Mc_AN)
}

pub(super) unsafe fn spectrum(Mc_AN: i32, levels: *mut i32) -> (Matrix, *mut f64, *mut f64) {
    let count = spectrum_size(Mc_AN, levels);
    let vector =
        || super::malloc((count as usize * core::mem::size_of::<f64>()) as super::size_t).cast();
    (square(count), vector(), vector())
}

pub(super) unsafe fn free_spectrum(
    Mc_AN: i32,
    levels: *mut i32,
    FS: Matrix,
    ko: *mut f64,
    iko: *mut f64,
) {
    free_matrix(FS, spectrum_size(Mc_AN, levels));
    super::free(ko.cast());
    super::free(iko.cast());
}
