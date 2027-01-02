// CPU SCF mixing. Included once in the module with the original MPI,
// FFT, OpenMP, LAPACK and C string declarations. No work array is owned
// across calls. The separate first-use flags stay in their C entries.
use super::{
    dtime, fabs, largest, omp_get_num_threads, omp_get_thread_num, sgn, sprintf, sqrt,
    strstr, CGlobals as G, Density_Grid_Copy_B2D, Get_Value_inReal, Get_Value_inReal2D,
    Kerker_Mixing_Rhok, MPI_Allreduce, PrintMemory,
};
use crate::native::{
    port_array, port_arrays, port_comm_info, port_free, port_free_arrays, port_free_matrix,
    port_matrix, port_matrix_init, port_MPI_Barrier,
};
use core::mem::size_of;
use core::ptr::null_mut;

type Row = *mut f64;
type Rows = *mut Row;
type Bank = *mut Rows;
type Pair<T> = [T; 2];
type Invert = unsafe extern "C" fn(i32, Rows, Rows);
type StartPotential = unsafe extern "C" fn(i32, f64);

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Field {
    Density,
    Transport,
    Potential,
}

use self::Field::{Density, Potential, Transport};

pub(crate) unsafe fn ordinary() -> bool {
    unsafe { G::Solver != 4 || G::TRAN_Poisson_flag == 2 }
}

#[derive(Clone, Copy)]
pub(crate) struct Waves {
    field: Field,
    parts: Pair<Bank>,
    residual: Pair<Rows>,
    scratch: Pair<Row>,
    atoms: Pair<Row>,
}

// Raw views preserve the original C accesses. A row is fetched only by
// an operation using it. Never create overlapping mutable Rust slices.
impl Waves {
    pub(crate) fn charge(
        field: Field,
        parts: Pair<Bank>,
        residual: Pair<Rows>,
        scratch: Pair<Row>,
        atoms: Pair<Row>,
    ) -> Self {
        Self { field, parts, residual, scratch, atoms }
    }

    pub(crate) unsafe fn potential() -> Self {
        unsafe {
            Self {
                field: Potential,
                parts: [G::ReVKSk, G::ImVKSk],
                residual: [G::Residual_ReVKSk, G::Residual_ImVKSk],
                scratch: [null_mut(); 2],
                atoms: [null_mut(); 2],
            }
        }
    }

    unsafe fn cell(&self, part: usize, age: usize, spin: usize, k: usize) -> Row {
        unsafe { (*(*self.parts[part].add(age)).add(spin)).add(k) }
    }

    unsafe fn delta(&self, part: usize, spin: usize, k: usize, w: f64) -> f64 {
        unsafe { (*self.cell(part, 0, spin, k) - *self.cell(part, 1, spin, k)) * w }
    }
}

unsafe fn reduce(local: *const f64, result: Row, count: i32) {
    unsafe {
        MPI_Allreduce(
            local.cast(),
            result.cast(),
            count,
            (&raw mut G::ompi_mpi_double).cast(),
            (&raw mut G::ompi_mpi_op_sum).cast(),
            G::mpi_comm_level1,
        );
    }
}

pub(crate) unsafe fn sum(local: f64) -> f64 {
    let mut total = 0.0;
    unsafe { reduce(&local, &mut total, 1) };
    total
}

pub(crate) unsafe fn remember(norm: f64) {
    unsafe {
        for i in (1..=4).rev() {
            G::NormRD[i] = G::NormRD[i - 1];
            G::History_Uele[i] = G::History_Uele[i - 1];
        }
        G::NormRD[0] = norm;
        G::History_Uele[0] = G::Uele;
    }
}

unsafe fn limits() -> (f64, f64) {
    unsafe {
        let lower = G::Min_Mixing_weight;
        match G::SCF_RENZOKU {
            -1 => G::Max_Mixing_weight2 = G::Max_Mixing_weight,
            1000 => {
                G::Max_Mixing_weight2 = 2.0 * G::Max_Mixing_weight2;
                if 0.7 < G::Max_Mixing_weight2 {
                    G::Max_Mixing_weight2 = 0.7;
                }
                G::SCF_RENZOKU = 0;
            }
            _ => {}
        }
        (lower, G::Max_Mixing_weight2)
    }
}

pub(crate) unsafe fn local_limits() -> (f64, f64) {
    unsafe {
        port_comm_info(G::mpi_comm_level1.cast());
        limits()
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Rule {
    Ratio,
    PotentialKerker,
}

pub(crate) unsafe fn update((lower, upper): (f64, f64), rule: Rule) {
    unsafe {
        let same = || {
            sgn(G::History_Uele[0] - G::History_Uele[1]) as i32
                == sgn(G::History_Uele[1] - G::History_Uele[2]) as i32
        };
        let now = G::NormRD[0];
        let last = G::NormRD[1];
        let (down, steady) = if same() && now < last {
            (true, true)
        } else if same() && last < now {
            (false, true)
        } else if !same() && now < last {
            (true, false)
        } else if !same() && last < now {
            (false, false)
        } else {
            return;
        };
        let old = G::Mixing_weight;
        let trial = match rule {
            Rule::Ratio => last / largest(if down { last - now } else { last + now }, 10e-10) * old,
            Rule::PotentialKerker => match (down, steady) {
                (true, true) => 1.6 * old,
                (false, true) => old / 1.6,
                (true, false) => 1.2 * old,
                (false, false) => old / 2.0,
            },
        };
        if trial < upper {
            G::Mixing_weight = if lower < trial { trial } else { lower };
        } else {
            G::Mixing_weight = upper;
            if down {
                G::SCF_RENZOKU += 1;
            }
        }
        if !down {
            G::SCF_RENZOKU = -1;
        }
    }
}

// A DIIS grid always uses the reciprocal scale. A first Kerker step
// disables it, including for the special transverse initial expression.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Diis,
    First,
    Kerker,
}

struct Grid {
    field: Field,
    stage: Stage,
    channels: usize,
    rows: usize,
    weights: Row,
    g02: f64,
    g02p: f64,
}

fn norm2([x, y, z]: [f64; 3]) -> f64 {
    x * x + y * y + z * z
}

unsafe fn length(axis: usize) -> f64 {
    norm2([1, 2, 3].map(|i| unsafe { G::rtv[axis][i] }))
}

fn signed(k: i32, n: i32) -> f64 {
    (if k < n / 2 { k } else { k - n }) as f64
}

unsafe fn timed<T>(enabled: bool, elapsed: &mut f64, action: impl FnOnce() -> T) -> T {
    let mut start = 0.0;
    if enabled {
        unsafe { dtime(&mut start) };
    }
    let result = action();
    if enabled {
        *elapsed = unsafe { crate::native::port_elapsed(start) };
    }
    result
}

impl Grid {
    unsafe fn parameters(field: Field, stage: Stage) -> Self {
        unsafe {
            let shortest = if field == Transport {
                let (y, z) = (length(2), length(3));
                if y < z { y } else { z }
            } else {
                let (x, y, z) = (length(1), length(2), length(3));
                let xy = if x < y { x } else { y };
                if z < xy { z } else { xy }
            };
            let g = if stage == Stage::First { 0.0 } else { sqrt(shortest) };
            let factor = G::Kerker_factor;
            let g02 = factor * factor * g * g;
            let c = if field == Density && stage != Stage::Diis { 0.2 } else { 0.1 };
            let g02p = (c * factor * g) * (c * factor * g);
            let channels = match G::SpinP_switch {
                0 => 1,
                1 => 2,
                3 => 3,
                _ => 0,
            };
            Self {
                field, stage, channels, rows: G::My_NumGridB_CB as usize,
                weights: null_mut(), g02, g02p,
            }
        }
    }

    unsafe fn start(rank: i32, ranks: i32) -> i32 {
        unsafe { (rank * (G::Ngrid3 * G::Ngrid2) + ranks - 1) / ranks * G::Ngrid1 }
    }

    unsafe fn fill(&self, start: i32, waves: &Waves) {
        unsafe {
            let [nx, ny, nz] = [G::Ngrid1, G::Ngrid2, G::Ngrid3];
            let mut k = 0;
            while k < G::My_NumGridB_CB {
                let gn = k + start;
                let z = gn / (ny * nx);
                let plane = gn - z * ny * nx;
                let y = plane / nx;
                let (sy, sz) = (signed(y, ny), signed(z, nz));
                if self.field == Transport {
                    let vector = [1, 2, 3].map(|j| sy * G::rtv[2][j] + sz * G::rtv[3][j]);
                    let g2 = norm2(vector);
                    for x in 0..nx {
                        let w = if self.stage == Stage::First {
                            (g2 + self.g02 + 0.1) / (g2 + 0.01)
                        } else {
                            let q = if y == 0 && z == 0 {
                                let charge = |i: i32| {
                                    let at = (k + i) as usize;
                                    let up = *waves.cell(0, 0, 0, at);
                                    if self.channels == 1 { 2.0 * up } else { up + *waves.cell(0, 0, 1, at) }
                                };
                                let (mut left, mut right) = (0.0, 0.0);
                                for i in 0..x {
                                    left += charge(i);
                                }
                                for i in x + 1..nx {
                                    right += charge(i);
                                }
                                4.0 * fabs(left - right) * G::GridVol + 1.0
                            } else {
                                1.0
                            };
                            (g2 + self.g02) / (g2 + self.g02p) * q
                        };
                        *self.weights.add((k + x) as usize) = sqrt(w);
                    }
                    k += nx;
                } else {
                    let x = plane - y * nx;
                    let sx = signed(x, nx);
                    let vector = [1, 2, 3].map(|j| {
                        sx * G::rtv[1][j] + sy * G::rtv[2][j] + sz * G::rtv[3][j]
                    });
                    let g2 = norm2(vector);
                    let w = if x == 0 && y == 0 && z == 0 {
                        if self.field == Density && self.stage == Stage::Diis { 0.5 } else { 1.0 }
                    } else {
                        (g2 + self.g02) / (g2 + self.g02p)
                    };
                    *self.weights.add(k as usize) = sqrt(w);
                    k += 1;
                }
            }
        }
    }
}

// The rule for the inverse and the decision to clip are independent.
#[derive(Clone, Copy)]
enum Linear {
    Old,
    New,
    Weighted,
    Fallback,
}

impl Waves {
    unsafe fn residuals(&self, grid: &Grid, slot: usize) -> f64 {
        let mut norm = 0.0;
        unsafe {
            for spin in 0..grid.channels {
                for k in 0..grid.rows {
                    let set = |p: usize, x: f64| {
                        *(*self.residual[p].add(spin)).add(slot * grid.rows + k) = x;
                    };
                    let w = *grid.weights.add(k);
                    let re = self.delta(0, spin, k, w);
                    if grid.stage == Stage::Diis {
                        // The real store precedes the imaginary expression in DIIS.
                        set(0, re);
                        set(1, self.delta(1, spin, k, *grid.weights.add(k)));
                    } else {
                        let im = self.delta(1, spin, k, w);
                        set(0, re);
                        set(1, im);
                        norm += re * re + im * im;
                    }
                }
            }
        }
        norm
    }

    unsafe fn copy_step(&self, grid: &Grid, age: usize, flat: bool) {
        unsafe {
            for spin in 0..grid.channels {
                for k in 0..grid.rows {
                    for p in 0..2 {
                        let at = |t: usize| {
                            if flat {
                                (*self.residual[p].add(spin)).add(t * grid.rows + k)
                            } else {
                                self.cell(p, t, spin, k)
                            }
                        };
                        *at(age) = *at(age - 1);
                    }
                }
            }
        }
    }

    unsafe fn shift(&self, grid: &Grid) {
        unsafe {
            for flat in [false, true] {
                for age in (1..G::List_YOUSO[38]).rev() {
                    self.copy_step(grid, age as usize, flat);
                }
            }
        }
    }

    unsafe fn clip(&self, spin: usize, k: usize, maximum: f64) {
        unsafe {
            let delta = [0, 1].map(|p| *self.cell(p, 0, spin, k) - *self.cell(p, 1, spin, k));
            if maximum < fabs(delta[0]) + fabs(delta[1]) {
                // OpenMX sgn returns +1 even for a zero component.
                for (p, change) in delta.into_iter().enumerate() {
                    *self.cell(p, 0, spin, k) = sgn(change) * maximum + *self.cell(p, 1, spin, k);
                }
            }
        }
    }

    unsafe fn mix(&self, grid: &Grid, weight: f64, rule: Linear, cap: Option<f64>) {
        unsafe {
            for spin in 0..grid.channels {
                for k in 0..grid.rows {
                    let scale = *grid.weights.add(k);
                    let inverse = match rule {
                        Linear::Fallback => 1.0 / (scale * scale),
                        _ => 1.0 / scale,
                    };
                    let (new, old) = match rule {
                        Linear::Old => (0.0, 1.0),
                        Linear::New => (1.0, 0.0),
                        _ => {
                            let w = weight * inverse;
                            (w, 1.0 - w)
                        }
                    };
                    for p in 0..2 {
                        let now = self.cell(p, 0, spin, k);
                        *now = new * *now + old * *self.cell(p, 1, spin, k);
                    }
                    if let Some(maximum) = cap {
                        self.clip(spin, k, maximum);
                    }
                }
            }
        }
    }

    unsafe fn correct(&self, grid: &Grid, direction: Pair<Rows>, coefficient: f64, maximum: f64) {
        unsafe {
            for spin in 0..grid.channels {
                for k in 0..grid.rows {
                    let scale = *grid.weights.add(k);
                    let w = if self.field == Transport || 1.0 < G::NormRD[0] {
                        1.0 / (scale * scale)
                    } else {
                        1.0 / scale
                    };
                    for (p, rows) in direction.into_iter().enumerate() {
                        *self.cell(p, 0, spin, k) += coefficient * *(*rows.add(spin)).add(k) * w;
                    }
                    self.clip(spin, k, maximum);
                }
            }
        }
    }

    unsafe fn restore(&self, grid: &Grid, scratch: Pair<Row>) {
        unsafe {
            let factor = if self.field == Transport {
                1.0
            } else if grid.stage == Stage::Diis {
                1.0 / G::Ngrid1 as f64 / G::Ngrid2 as f64 / G::Ngrid3 as f64
            } else {
                1.0 / (G::Ngrid1 * G::Ngrid2 * G::Ngrid3) as f64
            };
            let out = if self.field == Potential { G::Vpot_Grid_B } else { G::Density_Grid_B };
            for spin in 0..grid.channels {
                for k in 0..grid.rows {
                    for (p, row) in scratch.into_iter().enumerate() {
                        *row.add(k) = *self.cell(p, 0, spin, k);
                    }
                }
                let transverse = spin == 2;
                let real = *out.add(spin);
                if self.field == Transport {
                    let imag = if transverse { *out.add(3) } else { null_mut() };
                    Get_Value_inReal2D(transverse as i32, real, imag, scratch[0], scratch[1]);
                } else {
                    let imag = if transverse { *out.add(3) } else { real };
                    Get_Value_inReal(transverse as i32, real, imag, scratch[0], scratch[1]);
                    for i in 0..G::My_NumGridB_AB as usize {
                        *real.add(i) *= factor;
                        if transverse {
                            *imag.add(i) *= factor;
                        }
                    }
                }
            }
            if self.field != Potential {
                Density_Grid_Copy_B2D(out);
            }
            if self.field == Density {
                for k in 0..grid.rows {
                    for (p, row) in scratch.into_iter().enumerate() {
                        let up = *self.cell(p, 0, 0, k);
                        let rho = if G::SpinP_switch == 0 { 2.0 * up } else { up + *self.cell(p, 0, 1, k) };
                        *row.add(k) = rho - *self.atoms[p].add(k);
                    }
                }
            }
        }
    }

    pub(crate) unsafe fn kerker(&self, first: *mut i32, change: i32, mut weight: f64, cap: f64) {
        unsafe {
            let (ranks, rank) = port_comm_info(G::mpi_comm_level1.cast());
            let width = G::My_NumGridB_CB;
            let weights = port_array(width as usize);
            let scratch = if self.field == Potential {
                port_arrays(G::My_Max_NumGridB as usize)
            } else {
                self.scratch
            };
            let announce = || {
                if *first != 0 {
                    let label = if self.field == Potential {
                        c"Kerker_Mixing_VKSk: Kerker_weight"
                    } else {
                        c"Kerker_Mixing_Rhok: Kerker_weight"
                    };
                    PrintMemory(label.as_ptr().cast_mut(), (size_of::<f64>() as f64 * width as f64) as _, null_mut());
                }
                *first = 0;
            };
            if self.field != Transport {
                announce();
            }
            let stage = if change == 0 { Stage::First } else { Stage::Kerker };
            let mut grid = Grid::parameters(self.field, stage);
            grid.weights = weights;
            let start = Grid::start(rank, ranks);
            if self.field == Transport {
                announce();
            }
            grid.fill(start, self);
            let bounds = limits();
            if self.field != Transport {
                port_MPI_Barrier(G::mpi_comm_level1.cast());
            }
            let norm = sum(self.residuals(&grid, 1));
            remember(match self.field {
                Density => norm / (G::Ngrid1 * G::Ngrid2 * G::Ngrid3) as f64,
                Transport => norm,
                Potential => norm / grid.potential_scale(),
            });
            if change == 1 {
                update(bounds, if self.field == Potential { Rule::PotentialKerker } else { Rule::Ratio });
                weight = G::Mixing_weight;
            }
            let rule = match (change, self.field) {
                (0, Density) => Linear::Old,
                (0, Potential) => Linear::New,
                _ => Linear::Weighted,
            };
            self.mix(&grid, weight, rule, Some(cap));
            self.shift(&grid);
            self.restore(&grid, scratch);
            if self.field == Potential {
                port_free_arrays([scratch[1], scratch[0]]);
            }
            port_free(weights.cast());
        }
    }
}

impl Grid {
    unsafe fn potential_scale(&self) -> f64 {
        unsafe {
            1.0e5 * G::Ngrid1 as f64 * G::Ngrid2 as f64 * G::Ngrid3 as f64 * self.channels as f64
        }
    }
}

struct Workspace {
    cap: i32,
    alden: Row,
    extra: Option<Pair<Row>>,
    gram_partial: Row,
    gram_total: Row,
    a: Rows,
    my_a: Option<Rows>,
    ia: Rows,
    direction: Pair<Rows>,
}

impl Workspace {
    unsafe fn allocate(grid: &Grid) -> Self {
        unsafe {
            let cap = G::List_YOUSO[38];
            let len = cap as usize;
            let alden = port_array(len);
            let extra = (grid.field != Transport).then(|| port_arrays(len));
            let [gram_partial, gram_total] = port_arrays(len * len);
            let table = || port_matrix(cap, |_| len);
            let a = table();
            let my_a = (grid.field == Transport).then(table);
            let ia = table();
            // The potential uses the first row again as FFT workspace.
            let width = if grid.field == Potential { G::My_Max_NumGridB as usize } else { grid.rows };
            let direction = [(); 2].map(|_| {
                port_matrix_init(grid.channels as i32, |_| width, |row: Row, count| {
                    if grid.field == Transport && count != 0 {
                        row.write_bytes(0, count);
                    }
                })
            });
            Self { cap, alden, extra, gram_partial, gram_total, a, my_a, ia, direction }
        }
    }

    unsafe fn release(self, grid: &Grid) {
        // The caller's storage observer samples the live matrix at first release.
        unsafe {
            let pair = |order: Pair<Rows>| {
                for rows in order {
                    port_free_matrix(rows, grid.channels as i32);
                }
            };
            let [re, im] = self.direction;
            let release_weights = || port_free(grid.weights.cast());
            if grid.field == Density {
                release_weights();
                pair([im, re]);
                port_free_matrix(self.ia, self.cap);
                port_free_matrix(self.a, self.cap);
                port_free_arrays([self.gram_total, self.gram_partial]);
                if let Some([other, grad]) = self.extra {
                    port_free_arrays([grad, other]);
                }
                port_free(self.alden.cast());
            } else {
                port_free(self.alden.cast());
                if let Some(extra) = self.extra {
                    port_free_arrays(extra);
                    port_free_arrays([self.gram_partial, self.gram_total]);
                }
                port_free_matrix(self.a, self.cap);
                if let Some(my_a) = self.my_a {
                    port_free_matrix(my_a, self.cap);
                }
                port_free_matrix(self.ia, self.cap);
                if grid.field == Transport {
                    port_free_arrays([self.gram_partial, self.gram_total]);
                }
                pair([re, im]);
                release_weights();
            }
        }
    }

    unsafe fn normal_matrix(&self, grid: &Grid, residual: Pair<Rows>, n: i32) {
        unsafe {
            let m = n + 1;
            let k = grid.rows as i32;
            self.gram_partial.write_bytes(0, (self.cap * self.cap) as usize);
            // As in the CPU call, the leading dimensions K must be valid
            // for DGEMM. Row zero belongs to the Gram product, not to A.
            for spin in 0..grid.channels {
                for part in residual {
                    let x = *part.add(spin);
                    crate::port_elpa::Port_dgemm(
                        b'T', b'N', m, m, k, 1.0, x, k, x, k, 1.0, self.gram_partial, m,
                    );
                }
            }
            reduce(self.gram_partial, self.gram_total, m * m);
            for i in 0..n {
                for j in 0..n {
                    *(*self.a.add(i as usize)).add(j as usize) =
                        *self.gram_total.add(((i + 1) * m + (j + 1)) as usize);
                }
            }
        }
    }

    unsafe fn solve(&self, grid: &Grid, n: usize, inverse: Invert) {
        unsafe {
            let raw = **self.a;
            remember(match grid.field {
                Density => raw / G::Ngrid1 as f64 / G::Ngrid2 as f64 / G::Ngrid3 as f64 / grid.channels as f64,
                Transport => raw,
                Potential => raw / grid.potential_scale(),
            });
            for i in 0..n {
                *(*self.a.add(i)).add(n) = -1.0;
                *(*self.a.add(n)).add(i) = -1.0;
            }
            *(*self.a.add(n)).add(n) = 0.0;
            inverse(n as i32, self.a, self.ia);
            for i in 1..=n {
                *self.alden.add(i) = -*(*self.ia.add(i - 1)).add(n);
            }
            let mut bad = false;
            let mut buf = [0 as core::ffi::c_char; 300];
            for i in 1..=n {
                sprintf(buf.as_mut_ptr(), c"%8.4f".as_ptr(), *self.alden.add(i));
                if [c"nan", c"NaN", c"inf", c"Inf"].into_iter()
                    .any(|token| !strstr(buf.as_ptr(), token.as_ptr()).is_null())
                {
                    bad = true;
                }
            }
            if bad {
                for i in 1..=n {
                    *self.alden.add(i) = 0.0;
                }
                *self.alden.add(1) = 0.1;
                *self.alden.add(2) = 0.9;
            }
        }
    }

    unsafe fn combine(&self, grid: &Grid, waves: &Waves, n: usize, target: Target) {
        unsafe {
            let output = |p: usize, spin: usize, k: usize| match target {
                Target::Direction => (*self.direction[p].add(spin)).add(k),
                Target::Current => waves.cell(p, 0, spin, k),
            };
            // Transverse directions were cleared during allocation.
            if grid.field != Transport || matches!(target, Target::Current) {
                for spin in 0..grid.channels {
                    for k in 0..grid.rows {
                        for p in 0..2 {
                            *output(p, spin, k) = 0.0;
                        }
                    }
                }
            }
            for age in 1..=n {
                let coefficient = *self.alden.add(age);
                let add = |spin: usize, k: usize| {
                    for p in 0..2 {
                        let source = match target {
                            Target::Direction => (*waves.residual[p].add(spin)).add(age * grid.rows + k),
                            Target::Current => waves.cell(p, age, spin, k),
                        };
                        *output(p, spin, k) += coefficient * *source;
                    }
                };
                if grid.field == Transport {
                    for spin in 0..grid.channels {
                        for k in 0..grid.rows {
                            add(spin, k);
                        }
                    }
                } else {
                    // One synchronous team per history, contiguous k intervals
                    // and the original channel order at each point.
                    crate::port_openmp::parallel(&|| {
                        let id = omp_get_thread_num();
                        let threads = omp_get_num_threads();
                        let width = grid.rows as i32;
                        for k in width * id / threads..width * (id + 1) / threads {
                            for spin in 0..grid.channels {
                                add(spin, k as usize);
                            }
                        }
                    });
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Target {
    Direction,
    Current,
}

fn correction_factor(norm: f64) -> f64 {
    if 1.0e-2 <= norm {
        0.5
    } else if 1.0e-4 <= norm && norm < 1.0e-2 {
        0.6
    } else if 1.0e-6 <= norm && norm < 1.0e-4 {
        0.7
    } else if 1.0e-8 <= norm && norm < 1.0e-6 {
        0.8
    } else if 1.0e-10 <= norm && norm < 1.0e-8 {
        0.9
    } else {
        1.0
    }
}

impl Waves {
    unsafe fn first_step(&self, weight: f64, potential: Option<StartPotential>) {
        unsafe {
            match potential {
                Some(start) => start(0, weight),
                None => Kerker_Mixing_Rhok(
                    0, weight, self.parts[0], self.parts[1], self.residual[0], self.residual[1],
                    self.scratch[0], self.scratch[1], self.atoms[0], self.atoms[1],
                ),
            }
        }
    }

    pub(crate) unsafe fn diis(
        &self,
        first: *mut i32,
        iteration: i32,
        cap: f64,
        timing: bool,
        inverse: Invert,
        potential: Option<StartPotential>,
    ) {
        unsafe {
            let (ranks, rank) = port_comm_info(G::mpi_comm_level1.cast());
            let mut grid = Grid::parameters(self.field, Stage::Diis);
            let work = Workspace::allocate(&grid);
            grid.weights = port_array(grid.rows);
            let mut times = [0.0; 5];
            if self.field == Transport {
                let start = Grid::start(rank, ranks);
                timed(timing, &mut times[0], || grid.fill(start, self));
            } else {
                timed(timing, &mut times[0], || grid.fill(Grid::start(rank, ranks), self));
            }
            if iteration == 1 {
                if *first != 0 {
                    let labels = if self.field == Potential {
                        [c"DIIS_Mixing_VKSk: Re_OptVKSk", c"DIIS_Mixing_VKSk: Im_OptVKSk",
                         c"DIIS_Mixing_VKSk: Kerker_weight"]
                    } else {
                        [c"DIIS_Mixing_Rhok: Re_OptRhok", c"DIIS_Mixing_Rhok: Im_OptRhok",
                         c"DIIS_Mixing_Rhok: Kerker_weight"]
                    };
                    let active = grid.channels * grid.rows;
                    for (label, count) in labels.into_iter().zip([active, active, grid.rows]) {
                        PrintMemory(label.as_ptr().cast_mut(), (size_of::<f64>() * count) as _, null_mut());
                    }
                    *first = 0;
                }
                self.first_step(1.0, potential);
            } else if iteration == 2 {
                timed(timing, &mut times[1], || self.residuals(&grid, 2));
                self.copy_step(&grid, 2, false);
                self.first_step(G::Mixing_weight, potential);
            } else {
                timed(timing, &mut times[2], || self.residuals(&grid, 1));
                let n = if iteration - 1 < G::Num_Mixing_pDM { iteration - 1 } else { G::Num_Mixing_pDM };
                timed(timing, &mut times[3], || work.normal_matrix(&grid, self.residual, n));
                work.solve(&grid, n as usize, inverse);
                let mut start = 0.0;
                if timing {
                    dtime(&mut start);
                }
                work.combine(&grid, self, n as usize, Target::Direction);
                let coefficient = correction_factor(G::NormRD[0]);
                if iteration % G::EveryPulay_SCF == 0 {
                    G::Mixing_weight = 0.1 * G::Max_Mixing_weight;
                    if G::Mixing_weight < G::Min_Mixing_weight {
                        G::Mixing_weight = G::Min_Mixing_weight;
                    }
                    work.combine(&grid, self, n as usize, Target::Current);
                    self.correct(&grid, work.direction, coefficient, cap);
                    if timing {
                        times[4] = crate::native::port_elapsed(start);
                    }
                } else {
                    update((G::Min_Mixing_weight, G::Max_Mixing_weight), Rule::Ratio);
                    self.mix(&grid, G::Mixing_weight, Linear::Fallback, None);
                }
                self.shift(&grid);
            }
            let scratch = if self.field == Potential && grid.channels != 0 {
                work.direction.map(|table| *table)
            } else {
                self.scratch
            };
            self.restore(&grid, scratch);
            super::Port_report_mixing_times(timing, times);
            work.release(&grid);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // No dereference is legal in the empty case, including a speculative
    // fetch of the next row.
    fn view() -> (Waves, Grid) {
        let waves = Waves::charge(
            Density, [null_mut(); 2], [null_mut(); 2], [null_mut(); 2], [null_mut(); 2],
        );
        let grid = Grid {
            field: Density, stage: Stage::Diis, channels: 3, rows: 0,
            weights: null_mut(), g02: 0.0, g02p: 0.0,
        };
        (waves, grid)
    }

    #[test]
    fn empty_local_passes_never_fetch_a_row() {
        let (waves, grid) = view();
        unsafe {
            assert_eq!(waves.residuals(&grid, 1), 0.0);
            waves.copy_step(&grid, 2, false);
            waves.copy_step(&grid, 2, true);
            waves.mix(&grid, 0.5, Linear::Fallback, None);
            waves.correct(&grid, [null_mut(); 2], 1.0, 0.5);
        }
    }

    #[test]
    fn residual_alias_and_component_signs() {
        let (mut waves, mut grid) = view();
        let mut re = [6.0, 2.0];
        let mut shared = [-1.0, 9.0, 1.0];
        let mut im_res = [-1.0, -1.0];
        let mut factor = 2.0;
        grid.weights = &raw mut factor;
        grid.channels = 1;
        grid.rows = 1;
        unsafe {
            let a = re.as_mut_ptr();
            let b = shared.as_mut_ptr();
            let mut real = [a, a.add(1)];
            let mut imag = [b.add(1), b.add(2)];
            let (re_rows, im_rows) = (real.as_mut_ptr(), imag.as_mut_ptr());
            let mut history = [re_rows, re_rows.add(1), im_rows, im_rows.add(1)];
            let mut residual = [b, im_res.as_mut_ptr()];
            let h = history.as_mut_ptr();
            let r = residual.as_mut_ptr();
            waves.parts = [h, h.add(2)];
            waves.residual = [r, r.add(1)];
            waves.residuals(&grid, 1);
            assert_eq!(*(*r.add(1)).add(1), 14.0);
            *b.add(1) = 9.0;
            grid.stage = Stage::Kerker;
            assert_eq!(waves.residuals(&grid, 1), 320.0);
            assert_eq!(*(*r.add(1)).add(1), 16.0);
            waves.mix(&grid, 0.5, Linear::Old, Some(32.0));
            assert_eq!((*a, *b.add(1)), (2.0, 1.0));
            *a = 6.0;
            *b.add(1) = 9.0;
            waves.mix(&grid, 0.5, Linear::New, Some(32.0));
            assert_eq!((*a, *b.add(1)), (6.0, 9.0));
            waves.mix(&grid, 0.5, Linear::Fallback, None);
            assert_eq!((*a, *b.add(1)), (2.5, 2.0));
            waves.clip(0, 0, 1.5);
            assert_eq!((*a, *b.add(1)), (2.5, 2.0));
            *a = *a.add(1);
            *b.add(1) = -8.0;
            waves.clip(0, 0, 0.5);
            assert_eq!((*a, *b.add(1)), (2.5, 0.5));
        }
    }
}
