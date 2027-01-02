//! Additional Rust ownership, indexing and native ABI for the bundled ELPA port.
//! Numerical routines retain their original source-unit/module/function names.
#![allow(dead_code, non_snake_case, clippy::too_many_arguments)]
pub(crate) use crate::src::openmx_common::{MPI_Comm, MPI_Datatype, MPI_Op};
// Use the already connected Open MPI request and status representations. A
// request is an opaque Open MPI object pointer, rather than a pointer to a
// void payload.
pub(crate) use crate::port_gfortran::{
    error_unit, output_unit, Port_stop_numeric, Port_stop_string, Port_write,
};
pub(crate) use crate::src::Poisson::{MPI_Request, MPI_Status};
use core::alloc::Layout;
pub(crate) use core::ffi::{c_char, c_int, c_void};
use core::ops::{Add, Div, Index, IndexMut, Mul, Neg, Sub};

/// Column-major array with Fortran 1-based indexing.
pub(crate) struct PortArray2<T> {
    pub(crate) rows: i32,
    pub(crate) cols: i32,
    pub(crate) data: Vec<T>,
}
pub(crate) type PortMatrix = PortArray2<f64>;
pub(crate) type PortZMatrix = PortArray2<PortPair>;
impl<T: Port_zero_bytes> PortArray2<T> {
    pub(crate) fn zeros(rows: i32, cols: i32) -> Self {
        Self::Port_new(rows, cols, Port_automatic)
    }
    pub(crate) fn Port_new<'a>(
        rows: i32,
        cols: i32,
        Port_mode: impl Into<Port_allocation<'a>>,
    ) -> Self {
        let [rows, cols] = [rows, cols].map(Port_extent);
        Self {
            rows,
            cols,
            data: Port_allocate(&[rows, cols], Port_mode),
        }
    }
    pub(crate) fn as_mut_ptr(&mut self) -> *mut T {
        self.data.as_mut_ptr()
    }
    pub(crate) fn as_ptr(&self) -> *const T {
        self.data.as_ptr()
    }
}
impl<T> Index<(i32, i32)> for PortArray2<T> {
    type Output = T;
    fn index(&self, at: (i32, i32)) -> &T {
        &self.data[self.position(at)]
    }
}
impl<T> IndexMut<(i32, i32)> for PortArray2<T> {
    fn index_mut(&mut self, at: (i32, i32)) -> &mut T {
        let at = self.position(at);
        &mut self.data[at]
    }
}
impl<T> PortArray2<T> {
    pub(crate) fn position(&self, (i, j): (i32, i32)) -> usize {
        assert!((1..=self.rows).contains(&i) && (1..=self.cols).contains(&j));
        Port_offset2(self.rows, i, j) as usize
    }
}
/// An element type whose zero bytes are the value 0 (a null request for an MPI handle).
/// # Safety
/// The type must have nonzero size and admit the all-zero bit pattern.
pub(crate) unsafe trait Port_zero_bytes: Copy {}
// SAFETY: 0, 0.0, (0.0,0.0) and the null pointer have only zero bytes.
unsafe impl Port_zero_bytes for i32 {}
unsafe impl Port_zero_bytes for f64 {}
unsafe impl Port_zero_bytes for PortPair {}
unsafe impl<T> Port_zero_bytes for *mut T {}
/// The extent of a dimension `Port_upper` of an array: a negative bound is an empty dimension.
pub(crate) fn Port_extent(Port_upper: i32) -> i32 {
    Port_upper.max(0)
}
/// Element count and byte count for both ALLOCATE and posix_memalign.
pub(crate) fn Port_array_size<T>(Port_bounds: &[i32]) -> Option<(usize, usize)> {
    if Port_bounds.iter().any(|&Port_upper| Port_upper <= 0) {
        return Some((0, 0));
    }
    // GNU Fortran checks the product of extents in its signed array index
    // type and the product with the element size in size_t.
    let Port_len = Port_bounds
        .iter()
        .try_fold(1isize, |Port_len, &Port_upper| {
            Port_len.checked_mul(Port_upper as isize)
        })? as usize;
    Some((Port_len, Port_len.checked_mul(size_of::<T>())?))
}
/// Largest extent addressable from one Rust base pointer, including the byte stride.
pub(crate) fn Port_array_extent<T>(Port_bounds: &[i32]) -> Option<(usize, isize)> {
    let (Port_len, Port_bytes) = Port_array_size::<T>(Port_bounds)?;
    Some((Port_len, isize::try_from(Port_bytes).ok()?))
}
/// STAT= supplies the source's PRINT text. An explicit ALLOCATE without STAT=
/// supplies the compilation unit and the line of the Fortran statement.
pub(crate) enum Port_allocation<'a> {
    Port_stat(&'a str),
    Port_allocate_at(&'static str, u32),
    Port_automatic,
}
pub(crate) use Port_allocation::{Port_allocate_at, Port_automatic};
impl<'a> From<&'a str> for Port_allocation<'a> {
    fn from(Port_text: &'a str) -> Self {
        Self::Port_stat(Port_text)
    }
}
/// Temporary storage, including the original automatic arrays.
pub(crate) fn Port_zeros<T: Port_zero_bytes>(Port_bounds: &[i32]) -> Vec<T> {
    Port_allocate(Port_bounds, Port_automatic)
}
/// A size overflow has no byte count. A failed allocation retains the requested
/// byte count and the allocator's errno until the Fortran diagnostic.
pub(crate) fn Port_allocate<'a, T: Port_zero_bytes>(
    Port_bounds: &[i32],
    Port_mode: impl Into<Port_allocation<'a>>,
) -> Vec<T> {
    let Port_mode = Port_mode.into();
    let Some((Port_len, Port_bytes)) = Port_array_size::<T>(Port_bounds) else {
        if let Port_allocation::Port_stat(Port_text) = Port_mode {
            Port_stat_failure(Port_text, "Attempt to allocate an allocated object")
        }
        crate::port_gfortran::Port_size_overflow()
    };
    // gfortran reserves storage even for an allocated empty array. Vec needs
    // a whole element of capacity. Keep the zero length and the original shape.
    let Port_capacity = Port_len.max(1);
    if let Ok(Port_layout) = Layout::array::<T>(Port_capacity) {
        // SAFETY: the layout is that of a nonempty Vec allocation of this
        // capacity. Zero bytes are a T, and length is at most capacity.
        unsafe {
            let Port_data = std::alloc::alloc_zeroed(Port_layout);
            if !Port_data.is_null() {
                return Vec::from_raw_parts(Port_data.cast(), Port_len, Port_capacity);
            }
        }
        // Without -fcheck=mem gfc_call_malloc does not check an automatic
        // array's pointer. Never pass a null array to the computation.
        if matches!(Port_mode, Port_automatic) {
            std::alloc::handle_alloc_error(Port_layout)
        }
    } else if matches!(Port_mode, Port_allocate_at(..)) {
        // The byte count fits size_t, but exceeds Rust's allocation limit.
        // GNU Fortran still calls malloc. Only that call can supply the errno
        // used by the OS diagnostic, including under allocator interposition.
        // SAFETY: never form a Rust slice or Vec for an unrepresentable layout.
        unsafe {
            let Port_data = crate::native::port_malloc(Port_bytes);
            if !Port_data.is_null() {
                crate::native::port_free(Port_data);
                crate::port_gfortran::Port_size_overflow()
            }
        }
    }
    match Port_mode {
        Port_allocation::Port_stat(Port_text) => {
            Port_stat_failure(Port_text, "Insufficient virtual memory")
        }
        Port_allocate_at(Port_file, Port_line) => {
            crate::port_gfortran::Port_allocation_error(Port_file, Port_line, Port_bytes)
        }
        Port_automatic => crate::port_gfortran::Port_size_overflow(),
    }
}
/// A live owner (including an empty Vec) is allocated. Conditionally
/// allocated arrays already carry that state as an Option. Dropping a tuple
/// releases the arrays of a single statement in their Fortran list order.
pub(crate) fn Port_deallocate<T>(Port_arrays: Option<T>, Port_text: &str) {
    match Port_arrays {
        Some(Port_arrays) => drop(Port_arrays),
        None => Port_stat_failure(Port_text, crate::port_gfortran::PORT_UNALLOCATED),
    }
}
/// Separate DEALLOCATE statements whose diagnostics name exactly one array.
/// Grouped statements and the original spelling exceptions use Port_deallocate directly.
macro_rules! Port_deallocate_named {
    ($Port_text:ident; $($Port_array:ident),+ $(,)?) => {
        $(
            $crate::port_elpa::Port_deallocate(
                Some($Port_array),
                $Port_text!(concat!(": error when deallocating ", stringify!($Port_array), " ")),
            );
        )+
    };
}
pub(crate) use Port_deallocate_named;
/// Assign a failed ALLOCATE or DEALLOCATE's ERRMSG to CHARACTER(200).
fn Port_stat_failure(Port_text: &str, Port_message: &str) -> ! {
    let mut errorMessage = [b' '; PORT_UNSET_MESSAGE.len()];
    let Port_len = Port_message.len().min(errorMessage.len());
    errorMessage[..Port_len].copy_from_slice(&Port_message.as_bytes()[..Port_len]);
    Port_failure(Port_text, &errorMessage)
}
/// Common PRINT followed by STOP 1, including the mixed item lists of check_alloc and CUDA.
macro_rules! Port_print_stop {
    ($($Port_item:expr),+ $(,)?) => {{
        $crate::port_gfortran::Port_write!($crate::port_gfortran::output_unit, None; $($Port_item),+);
        $crate::port_gfortran::Port_stop_numeric(1)
    }};
}
pub(crate) use Port_print_stop;
/// `print *,"Port_text"//errorMessage` and `stop 1`; without a message, `print *,"Port_text"`.
/// Adjacent character items of a list have nothing between them.
pub(crate) fn Port_failure(Port_text: &str, errorMessage: &[u8]) -> ! {
    Port_print_stop!(Port_text, errorMessage)
}
pub(crate) fn Port_check_ldq(ldq: i32) {
    if ldq % 4 != 0 {
        Port_stop_string("double_hh_trafo: ldq not divisible by 4!")
    }
}
/// The value of an `errorMessage` that no statement has set: the zero bytes that are the agreed
/// base of an uninitialized variable.
pub(crate) const PORT_UNSET_MESSAGE: [u8; 200] = [0; 200];
/// `Port_allocate` for a matrix type of this module: its name and (rows, columns), and the text.
macro_rules! Port_allocate_matrix {
    ($Port_matrix:ident($Port_rows:expr, $Port_cols:expr), $Port_text:expr) => {
        $Port_matrix::Port_new($Port_rows, $Port_cols, $Port_text)
    };
}
pub(crate) use Port_allocate_matrix;
/// One-based subscripts of an assumed-size array. The signed product of two
/// Fortran INTEGER(4) arguments and the row offset fit in INTEGER(8).
pub(crate) fn Port_offset2(Port_ld: i32, Port_i: i32, Port_j: i32) -> isize {
    let Port_at = i64::from(Port_i) - 1 + (i64::from(Port_j) - 1) * i64::from(Port_ld);
    isize::try_from(Port_at).unwrap()
}
macro_rules! Port_f2 {
    ($p:expr,$ld:expr;$i:expr,$j:expr) => {
        *($p).offset($crate::port_elpa::Port_offset2($ld, $i, $j))
    };
}
pub(crate) use Port_f2;

/// Postorder of the two contained merge_recursive procedures. Each split
/// halves the processor count, so the call stack suffices as in Fortran.
pub(crate) fn Port_merge_tree(
    np_off: i32,
    nprocs: i32,
    Port_merge: &mut impl FnMut(i32, i32) -> bool,
) -> bool {
    let np1 = nprocs / 2;
    let np2 = nprocs - np1;
    if np1 > 1 && !Port_merge_tree(np_off, np1, Port_merge) {
        return false;
    }
    if np2 > 1 && !Port_merge_tree(np_off + np1, np2, Port_merge) {
        return false;
    }
    Port_merge(np_off, nprocs)
}

/// Copy a Fortran array section column by column, leaving the padding alone.
/// # Safety
/// Both non-overlapping arrays have the given strides and cover the section.
pub(crate) unsafe fn Port_copy_columns<T: Copy>(
    Port_src: *const T,
    Port_src_ld: i32,
    Port_dst: *mut T,
    Port_dst_ld: i32,
    Port_rows: i32,
    Port_cols: i32,
) {
    for Port_j in 1..=Port_cols {
        core::ptr::copy_nonoverlapping(
            Port_src.offset(Port_offset2(Port_src_ld, 1, Port_j)),
            Port_dst.offset(Port_offset2(Port_dst_ld, 1, Port_j)),
            Port_rows as usize,
        );
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct PortPair {
    pub(crate) r: f64,
    pub(crate) i: f64,
}
// The two ELPA complex kinds use the same operations in their own real kind.
// Keep the inline product emitted by GNU Fortran without NaN recovery.
macro_rules! Port_pair_ops {
    ($pair:ident, $real:ty, $conjg:ident) => {
        impl core::ops::Add for $pair {
            type Output = Self;
            fn add(self, b: Self) -> Self {
                Self {
                    r: self.r + b.r,
                    i: self.i + b.i,
                }
            }
        }
        impl core::ops::Mul<$real> for $pair {
            type Output = Self;
            fn mul(self, b: $real) -> Self {
                Self {
                    r: self.r * b,
                    i: self.i * b,
                }
            }
        }
        impl core::ops::Mul for $pair {
            type Output = Self;
            fn mul(self, b: Self) -> Self {
                Self {
                    r: self.r * b.r - self.i * b.i,
                    i: self.r * b.i + self.i * b.r,
                }
            }
        }
        pub(crate) fn $conjg(z: $pair) -> $pair {
            $pair { r: z.r, i: -z.i }
        }
    };
}
pub(crate) use Port_pair_ops;
Port_pair_ops!(PortPair, f64, Port_conjg);
// The complex(kind=8) operations below are the inline forms GNU Fortran emits
// for the original build (-O2 -ffp-contract=off, Fortran complex rules): the
// textbook product without NaN recovery and Smith's range-reduced quotient.
// A real operand keeps its imaginary partner untouched, as in GCC's lowering.
impl Sub for PortPair {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self {
            r: self.r - b.r,
            i: self.i - b.i,
        }
    }
}
impl Neg for PortPair {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            r: -self.r,
            i: -self.i,
        }
    }
}
impl Div<f64> for PortPair {
    type Output = Self;
    fn div(self, b: f64) -> Self {
        Self {
            r: self.r / b,
            i: self.i / b,
        }
    }
}
/// A real value assigned to a complex variable.
impl From<f64> for PortPair {
    fn from(r: f64) -> Self {
        Self { r, i: 0.0 }
    }
}
/// complex + real: only the real part is added.
impl Add<f64> for PortPair {
    type Output = Self;
    fn add(self, b: f64) -> Self {
        Self {
            r: self.r + b,
            i: self.i,
        }
    }
}
impl Mul<PortPair> for f64 {
    type Output = PortPair;
    fn mul(self, b: PortPair) -> PortPair {
        b * self
    }
}
impl Div<PortPair> for f64 {
    type Output = PortPair;
    fn div(self, b: PortPair) -> PortPair {
        Port_cdiv(self.into(), b)
    }
}
pub(crate) const PORT_CZERO: PortPair = PortPair { r: 0.0, i: 0.0 };
/// Complex quotient a/b with range reduction (GCC expand_complex_div_wide).
pub(crate) fn Port_cdiv(a: PortPair, b: PortPair) -> PortPair {
    let (ar, ai, br, bi) = (a.r, a.i, b.r, b.i);
    // (tr, ti, div) of each branch; every quotient divides by div.
    let (tr, ti, div) = if br.abs() < bi.abs() {
        let ratio = br / bi;
        (ar * ratio + ai, ai * ratio - ar, br * ratio + bi)
    } else {
        let ratio = bi / br;
        (ai * ratio + ar, ai - ar * ratio, bi * ratio + br)
    };
    PortPair {
        r: tr / div,
        i: ti / div,
    }
}
/// Column-major rank-4 array with Fortran 1-based indexing, such as
/// aIntern(stripe_width, a_dim2, stripe_count, max_threads).
pub(crate) struct PortArray4<T> {
    pub(crate) dims: [i32; 4],
    pub(crate) data: Vec<T>,
}
/// The same Fortran descriptor calculation for owned arrays and the aligned
/// aIntern storage shared by the pack, unpack and Householder routines.
pub(crate) fn Port_position4(Port_dims: [i32; 4], Port_at: [i32; 4]) -> usize {
    let mut Port_pos = 0usize;
    for (Port_n, Port_i) in Port_dims.into_iter().zip(Port_at).rev() {
        assert!((1..=Port_n).contains(&Port_i));
        Port_pos = Port_pos
            .checked_mul(Port_n as usize)
            .and_then(|Port_base| Port_base.checked_add((Port_i - 1) as usize))
            .unwrap();
    }
    Port_pos
}
impl<T: Port_zero_bytes> PortArray4<T> {
    pub(crate) fn Port_new<'a>(dims: [i32; 4], Port_mode: impl Into<Port_allocation<'a>>) -> Self {
        Self {
            dims,
            data: Port_allocate(&dims, Port_mode),
        }
    }
}
impl<T: Copy> PortArray4<T> {
    /// Zero-based storage position of element (i, j, k, l).
    pub(crate) fn position(&self, (i, j, k, l): (i32, i32, i32, i32)) -> usize {
        Port_position4(self.dims, [i, j, k, l])
    }
    pub(crate) fn as_mut_ptr(&mut self) -> *mut T {
        self.data.as_mut_ptr()
    }
}
impl<T: Copy> Index<(i32, i32, i32, i32)> for PortArray4<T> {
    type Output = T;
    fn index(&self, at: (i32, i32, i32, i32)) -> &T {
        &self.data[self.position(at)]
    }
}
impl<T: Copy> IndexMut<(i32, i32, i32, i32)> for PortArray4<T> {
    fn index_mut(&mut self, at: (i32, i32, i32, i32)) -> &mut T {
        let at = self.position(at);
        &mut self.data[at]
    }
}

extern "C" {
    pub(crate) fn omp_get_max_threads() -> c_int;
    pub(crate) fn omp_get_num_threads() -> c_int;
    pub(crate) fn omp_get_thread_num() -> c_int;
    pub(crate) fn MPI_Comm_f2c(comm: c_int) -> MPI_Comm;
    pub(crate) fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut c_int) -> c_int;
    pub(crate) fn MPI_Comm_size(comm: MPI_Comm, size: *mut c_int) -> c_int;
    pub(crate) fn MPI_Allreduce(
        s: *const c_void,
        r: *mut c_void,
        n: c_int,
        t: MPI_Datatype,
        op: MPI_Op,
        c: MPI_Comm,
    ) -> c_int;
    pub(crate) fn MPI_Bcast(
        b: *mut c_void,
        n: c_int,
        t: MPI_Datatype,
        root: c_int,
        c: MPI_Comm,
    ) -> c_int;
    pub(crate) fn MPI_Reduce(
        s: *const c_void,
        r: *mut c_void,
        n: c_int,
        t: MPI_Datatype,
        op: MPI_Op,
        root: c_int,
        c: MPI_Comm,
    ) -> c_int;
    pub(crate) fn MPI_Alltoallv(
        s: *const c_void,
        sc: *const c_int,
        sd: *const c_int,
        st: MPI_Datatype,
        r: *mut c_void,
        rc: *const c_int,
        rd: *const c_int,
        rt: MPI_Datatype,
        c: MPI_Comm,
    ) -> c_int;
    pub(crate) fn MPI_Irecv(
        b: *mut c_void,
        n: c_int,
        t: MPI_Datatype,
        p: c_int,
        tag: c_int,
        c: MPI_Comm,
        q: *mut MPI_Request,
    ) -> c_int;
    pub(crate) fn MPI_Isend(
        b: *const c_void,
        n: c_int,
        t: MPI_Datatype,
        p: c_int,
        tag: c_int,
        c: MPI_Comm,
        q: *mut MPI_Request,
    ) -> c_int;
    pub(crate) fn MPI_Wait(q: *mut MPI_Request, s: *mut MPI_Status) -> c_int;
    pub(crate) fn MPI_Test(q: *mut MPI_Request, flag: *mut c_int, s: *mut MPI_Status) -> c_int;
    pub(crate) fn MPI_Waitall(n: c_int, q: *mut MPI_Request, s: *mut MPI_Status) -> c_int;
    pub(crate) fn MPI_Send(
        b: *const c_void,
        n: c_int,
        t: MPI_Datatype,
        p: c_int,
        tag: c_int,
        c: MPI_Comm,
    ) -> c_int;
    pub(crate) fn MPI_Recv(
        b: *mut c_void,
        n: c_int,
        t: MPI_Datatype,
        p: c_int,
        tag: c_int,
        c: MPI_Comm,
        s: *mut MPI_Status,
    ) -> c_int;
    pub(crate) fn MPI_Sendrecv(
        s: *const c_void,
        sn: c_int,
        st: MPI_Datatype,
        dest: c_int,
        stag: c_int,
        r: *mut c_void,
        rn: c_int,
        rt: MPI_Datatype,
        source: c_int,
        rtag: c_int,
        c: MPI_Comm,
        status: *mut MPI_Status,
    ) -> c_int;
    pub(crate) fn MPI_Sendrecv_replace(
        b: *mut c_void,
        n: c_int,
        t: MPI_Datatype,
        dest: c_int,
        stag: c_int,
        source: c_int,
        rtag: c_int,
        c: MPI_Comm,
        status: *mut MPI_Status,
    ) -> c_int;
    pub(crate) fn MPI_Barrier(c: MPI_Comm) -> c_int;
    pub(crate) fn MPI_Wtime() -> f64;
    static mut ompi_mpi_integer: c_void;
    static mut ompi_mpi_real8: c_void;
    static mut ompi_mpi_complex16: c_void;
    static mut ompi_mpi_dblcplex: c_void;
    static mut ompi_mpi_op_sum: c_void;
    static mut ompi_mpi_op_prod: c_void;
    static mut ompi_request_null: c_void;
    pub(crate) fn dsyr2_(
        u: *const u8,
        n: *const i32,
        alpha: *const f64,
        x: *const f64,
        incx: *const i32,
        y: *const f64,
        incy: *const i32,
        a: *mut f64,
        lda: *const i32,
        len: usize,
    );
    pub(crate) fn zher2_(
        u: *const u8,
        n: *const i32,
        alpha: *const PortPair,
        x: *const PortPair,
        incx: *const i32,
        y: *const PortPair,
        incy: *const i32,
        a: *mut PortPair,
        lda: *const i32,
        len: usize,
    );
    pub(crate) fn dstedc_(
        v: *const u8,
        n: *const i32,
        d: *mut f64,
        e: *mut f64,
        q: *mut f64,
        ldq: *const i32,
        w: *mut f64,
        lw: *const i32,
        iw: *mut i32,
        liw: *const i32,
        info: *mut i32,
        len: usize,
    );
    pub(crate) fn dsteqr_(
        v: *const u8,
        n: *const i32,
        d: *mut f64,
        e: *mut f64,
        q: *mut f64,
        ldq: *const i32,
        w: *mut f64,
        info: *mut i32,
        len: usize,
    );
    // dgemm_/zgemm_ keep the C prototypes of the connected OpenMX units (no
    // hidden CHARACTER length); the BLAS reads only the first character.
    pub(crate) fn dgemm_(
        transa: *mut c_char,
        transb: *mut c_char,
        m: *mut c_int,
        n: *mut c_int,
        k: *mut c_int,
        alpha: *mut f64,
        a: *mut f64,
        lda: *mut c_int,
        b: *mut f64,
        ldb: *mut c_int,
        beta: *mut f64,
        c__: *mut f64,
        ldc: *mut c_int,
    ) -> c_int;
    pub(crate) fn zgemm_(
        TRANSA: *mut c_char,
        TRANSB: *mut c_char,
        M: *mut c_int,
        N: *mut c_int,
        K: *mut c_int,
        alpha: *mut PortPair,
        A: *mut PortPair,
        LDA: *mut c_int,
        B: *mut PortPair,
        LDB: *mut c_int,
        beta: *mut PortPair,
        C: *mut PortPair,
        LDC: *mut c_int,
    );
    pub(crate) fn dsyrk_(
        uplo: *const u8,
        trans: *const u8,
        n: *const i32,
        k: *const i32,
        alpha: *const f64,
        a: *const f64,
        lda: *const i32,
        beta: *const f64,
        c: *mut f64,
        ldc: *const i32,
        l1: usize,
        l2: usize,
    );
    pub(crate) fn dgeqrf_(
        m: *const i32,
        n: *const i32,
        a: *mut f64,
        lda: *const i32,
        tau: *mut f64,
        work: *mut f64,
        lwork: *const i32,
        info: *mut i32,
    );
    pub(crate) fn zherk_(
        uplo: *const u8,
        trans: *const u8,
        n: *const i32,
        k: *const i32,
        alpha: *const f64,
        a: *const PortPair,
        lda: *const i32,
        beta: *const f64,
        c: *mut PortPair,
        ldc: *const i32,
        l1: usize,
        l2: usize,
    );
    pub(crate) fn dtrmv_(
        uplo: *const u8,
        trans: *const u8,
        diag: *const u8,
        n: *const i32,
        a: *const f64,
        lda: *const i32,
        x: *mut f64,
        incx: *const i32,
        l1: usize,
        l2: usize,
        l3: usize,
    );
    pub(crate) fn ztrmv_(
        uplo: *const u8,
        trans: *const u8,
        diag: *const u8,
        n: *const i32,
        a: *const PortPair,
        lda: *const i32,
        x: *mut PortPair,
        incx: *const i32,
        l1: usize,
        l2: usize,
        l3: usize,
    );
    pub(crate) fn dtrmm_(
        side: *const u8,
        uplo: *const u8,
        transa: *const u8,
        diag: *const u8,
        m: *const i32,
        n: *const i32,
        alpha: *const f64,
        a: *const f64,
        lda: *const i32,
        b: *mut f64,
        ldb: *const i32,
        l1: usize,
        l2: usize,
        l3: usize,
        l4: usize,
    );
    pub(crate) fn ztrmm_(
        side: *const u8,
        uplo: *const u8,
        transa: *const u8,
        diag: *const u8,
        m: *const i32,
        n: *const i32,
        alpha: *const PortPair,
        a: *const PortPair,
        lda: *const i32,
        b: *mut PortPair,
        ldb: *const i32,
        l1: usize,
        l2: usize,
        l3: usize,
        l4: usize,
    );
    // dpotrf_ keeps the C prototype of the connected OpenMX units.
    pub(crate) fn dpotrf_(
        uplo: *mut c_char,
        n: *mut c_int,
        a: *mut f64,
        lda: *mut c_int,
        info: *mut c_int,
    );
    // dstegr_ keeps the C prototype of the connected OpenMX units.
    pub(crate) fn dstegr_(
        JOBZ: *mut c_char,
        RANGE: *mut c_char,
        N: *mut c_int,
        D: *mut f64,
        E: *mut f64,
        VL: *mut f64,
        VU: *mut f64,
        IL: *mut c_int,
        IU: *mut c_int,
        ABSTOL: *mut f64,
        M: *mut c_int,
        W: *mut f64,
        Z: *mut f64,
        LDZ: *mut c_int,
        ISUPPZ: *mut c_int,
        WORK: *mut f64,
        LWORK: *mut c_int,
        IWORK: *mut c_int,
        LIWORK: *mut c_int,
        INFO: *mut c_int,
    ) -> c_int;
    pub(crate) fn zpotrf_(
        uplo: *const u8,
        n: *const i32,
        a: *mut PortPair,
        lda: *const i32,
        info: *mut i32,
        l1: usize,
    );
    pub(crate) fn dtrtri_(
        uplo: *const u8,
        diag: *const u8,
        n: *const i32,
        a: *mut f64,
        lda: *const i32,
        info: *mut i32,
        l1: usize,
        l2: usize,
    );
    pub(crate) fn ztrtri_(
        uplo: *const u8,
        diag: *const u8,
        n: *const i32,
        a: *mut PortPair,
        lda: *const i32,
        info: *mut i32,
        l1: usize,
        l2: usize,
    );
    pub(crate) fn dtrsm_(
        side: *const u8,
        uplo: *const u8,
        transa: *const u8,
        diag: *const u8,
        m: *const i32,
        n: *const i32,
        alpha: *const f64,
        a: *const f64,
        lda: *const i32,
        b: *mut f64,
        ldb: *const i32,
        l1: usize,
        l2: usize,
        l3: usize,
        l4: usize,
    );
    pub(crate) fn ztrsm_(
        side: *const u8,
        uplo: *const u8,
        transa: *const u8,
        diag: *const u8,
        m: *const i32,
        n: *const i32,
        alpha: *const PortPair,
        a: *const PortPair,
        lda: *const i32,
        b: *mut PortPair,
        ldb: *const i32,
        l1: usize,
        l2: usize,
        l3: usize,
        l4: usize,
    );
    pub(crate) fn dlamrg_(
        n1: *const i32,
        n2: *const i32,
        a: *const f64,
        dtrd1: *const i32,
        dtrd2: *const i32,
        index: *mut i32,
    );
    pub(crate) fn dlaed4_(
        n: *const i32,
        i: *const i32,
        d: *const f64,
        z: *const f64,
        delta: *mut f64,
        rho: *const f64,
        dlam: *mut f64,
        info: *mut i32,
    );
    pub(crate) fn dlaed5_(
        i: *const i32,
        d: *const f64,
        z: *const f64,
        delta: *mut f64,
        rho: *const f64,
        dlam: *mut f64,
    );
    pub(crate) fn dlamch_(cmach: *const u8, len: usize) -> f64;
    pub(crate) fn dlapy2_(x: *const f64, y: *const f64) -> f64;
    static mut ompi_mpi_comm_self: c_void;
    pub(crate) static mut ompi_mpi_comm_world: c_void;
    pub(crate) fn MPI_Abort(comm: MPI_Comm, errorcode: c_int) -> c_int;
    pub(crate) fn MPI_Comm_c2f(comm: MPI_Comm) -> c_int;
}
/// The BLAS routines that form y = alpha*A*x + beta*y, or with matrices for x and y: their options, their
/// sizes and the lengths of the options differ.
macro_rules! Port_blas_products {
    ($($Port_name:ident $Port_element:ident ($($Port_option:ident)+; $($Port_size:ident)+; $($Port_length:ident)+);)+) => {
        extern "C" {$(
            pub(crate) fn $Port_name(
                $($Port_option: *const u8,)+
                $($Port_size: *const i32,)+
                alpha: *const $Port_element,
                a: *const $Port_element,
                lda: *const i32,
                x: *const $Port_element,
                incx: *const i32,
                beta: *const $Port_element,
                y: *mut $Port_element,
                incy: *const i32,
                $($Port_length: usize,)+
            );
        )+}
    };
}
Port_blas_products! {
    dsymv_ f64 (u; n; len);
    zhemv_ PortPair (u; n; len);
    dgemv_ f64 (trans; m n; l1);
    zgemv_ PortPair (trans; m n; l1);
    dsymm_ f64 (side uplo; m n; l1 l2);
    dsyr2k_ f64 (uplo trans; n k; l1 l2);
}
/// One `call PRECISION_GEMM(...)` of the complex instantiation.
pub(crate) unsafe fn Port_zgemm(
    transa: u8,
    transb: u8,
    m: i32,
    n: i32,
    k: i32,
    alpha: PortPair,
    a: *const PortPair,
    lda: i32,
    b: *const PortPair,
    ldb: i32,
    beta: PortPair,
    c__: *mut PortPair,
    ldc: i32,
) {
    let (mut transa, mut transb) = (transa as c_char, transb as c_char);
    let (mut m, mut n, mut k, mut lda, mut ldb, mut ldc) = (m, n, k, lda, ldb, ldc);
    let (mut alpha, mut beta) = (alpha, beta);
    zgemm_(
        &mut transa,
        &mut transb,
        &mut m,
        &mut n,
        &mut k,
        &mut alpha,
        a.cast_mut(),
        &mut lda,
        b.cast_mut(),
        &mut ldb,
        &mut beta,
        c__,
        &mut ldc,
    );
}
/// The complex parameters ONE=(1,0) and ZERO=(0,0), and -ONE=(-1,-0).
pub(crate) const PORT_CONE: PortPair = PortPair { r: 1.0, i: 0.0 };
pub(crate) const PORT_CMONE: PortPair = PortPair { r: -1.0, i: -0.0 };
/// Fortran handle of MPI_COMM_SELF, the `mpi_comm_self` of the original calls.
pub(crate) unsafe fn Port_mpi_comm_self() -> c_int {
    MPI_Comm_c2f((&raw mut ompi_mpi_comm_self).cast())
}
/// One `call PRECISION_GEMM(...)` of the original, scalars passed by address.
pub(crate) unsafe fn Port_dgemm(
    transa: u8,
    transb: u8,
    m: i32,
    n: i32,
    k: i32,
    alpha: f64,
    a: *const f64,
    lda: i32,
    b: *const f64,
    ldb: i32,
    beta: f64,
    c__: *mut f64,
    ldc: i32,
) {
    let (mut transa, mut transb) = (transa as c_char, transb as c_char);
    let (mut m, mut n, mut k, mut lda, mut ldb, mut ldc) = (m, n, k, lda, ldb, ldc);
    let (mut alpha, mut beta) = (alpha, beta);
    dgemm_(
        &mut transa,
        &mut transb,
        &mut m,
        &mut n,
        &mut k,
        &mut alpha,
        a.cast_mut(),
        &mut lda,
        b.cast_mut(),
        &mut ldb,
        &mut beta,
        c__,
        &mut ldc,
    );
}
pub(crate) const MPI_INTEGER: MPI_Datatype = (&raw mut ompi_mpi_integer).cast();
pub(crate) const MPI_REAL8: MPI_Datatype = (&raw mut ompi_mpi_real8).cast();
pub(crate) const MPI_COMPLEX16: MPI_Datatype = (&raw mut ompi_mpi_complex16).cast();
pub(crate) const MPI_DOUBLE_COMPLEX: MPI_Datatype = (&raw mut ompi_mpi_dblcplex).cast();
pub(crate) const MPI_SUM: MPI_Op = (&raw mut ompi_mpi_op_sum).cast();
pub(crate) const MPI_PROD: MPI_Op = (&raw mut ompi_mpi_op_prod).cast();
pub(crate) const MPI_REQUEST_NULL: MPI_Request = (&raw mut ompi_request_null).cast();

pub(crate) unsafe fn mpi_comm_rank(comm: i32, rank: &mut i32, mpierr: &mut i32) {
    *mpierr = MPI_Comm_rank(MPI_Comm_f2c(comm), rank)
}
pub(crate) unsafe fn mpi_comm_size(comm: i32, size: &mut i32, mpierr: &mut i32) {
    *mpierr = MPI_Comm_size(MPI_Comm_f2c(comm), size)
}
pub(crate) fn Port_unsupported(name: &str) -> ! {
    crate::port_boundary::Port_unported(&format!("unported ELPA2 branch: {name}"))
}
