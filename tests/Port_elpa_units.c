/* Direct calls of the procedures of the bundled ELPA (source/elpa1.f90, source/solve_evp_*.f90 and
 * source/elpa-2018.05.001) with arguments that no solution of an eigenvalue problem by OpenMX gives
 * them: useGPU, useQR and wantDebug set, every kernel number, invalid sizes, the printed times of
 * ELPA1, the procedures without a caller, a library routine that reports an error and an allocation
 * that fails. The procedures keep the symbols and the argument forms of GNU Fortran, so the same
 * object is linked against the original objects and, for the port, against the staticlib of
 * runtime/source with the feature port-test-probes (elpa2018/Port_test_probe.rs).
 *
 * Usage: Port_elpa_units <case> <directory> [<name>=<integer> ...]
 * No case reads the directory. The comparison procedure supplies the arguments of every
 * case and compares the streams of each rank and the exit status byte by byte. Values are printed
 * exactly (%a).
 *
 * Arguments of every case: rows (rows of the process grid), parts (1 real, 2 complex), and the faults,
 * which act only between Port_call_start and Port_call_stop:
 *   refuse=k     the k-th allocation (malloc, calloc, posix_memalign) returns no memory, on the
 *                process rank=r only. PORT_ELPA_COUNT names the file that receives the number of
 *                allocations of a call.
 *   mpierror=1   MPI_Recv and MPI_Alltoallv do their work and report an error
 *   lapack=n     1: DSTEDC and DSTEGR report an error and have changed their arguments; 2: DSTEQR does so
 *                as well; 3: DSTEDC returns its eigenvalues in descending order; 4: with the last two
 *                exchanged; 5: DLAED4 reports an error and has changed delta; 6: DLAED4 returns the first
 *                eigenvalue behind the others; 7: DSTEDC returns the last eigenvalue one rounding error
 *                below the one before it
 * MPI_Wtime is replaced by a counter. PORT_ELPA_ZERO makes malloc return zeros (the agreed base of
 * uninitialized memory). */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <inttypes.h>
#include <errno.h>
#include "openmx_common.h"
#include "Port_observer.h"
#include "Port_elpa_grid.h"

/* ---- arguments --------------------------------------------------------- */

static int Port_argc;
static char **Port_argv;
static int mpi_comm_rows, mpi_comm_cols;

static int Port_get(const char *Port_name, int Port_default)
{
  size_t Port_len = strlen(Port_name);
  int Port_k;
  for (Port_k=3; Port_k<Port_argc; Port_k++)
    if (!strncmp(Port_argv[Port_k], Port_name, Port_len) && Port_argv[Port_k][Port_len]=='=')
      return atoi(Port_argv[Port_k] + Port_len + 1);
  return Port_default;
}

/* ---- link-time wrappers ------------------------------------------------ */

void *__real_malloc(size_t Port_size);
void *__real_calloc(size_t Port_count, size_t Port_size);
int __real_posix_memalign(void **Port_block, size_t Port_alignment, size_t Port_size);
int __real_MPI_Recv(void *Port_b, int Port_n, MPI_Datatype Port_t, int Port_p, int Port_tag, MPI_Comm Port_c,
                    MPI_Status *Port_s);
int __real_MPI_Allreduce(const void *Port_s, void *Port_r, int Port_n, MPI_Datatype Port_t, MPI_Op Port_op, MPI_Comm Port_c);
int __real_MPI_Alltoallv(const void *Port_s, const int *Port_sn, const int *Port_sd, MPI_Datatype Port_st, void *Port_r,
                         const int *Port_rn, const int *Port_rd, MPI_Datatype Port_rt, MPI_Comm Port_c);
/* GNU Fortran takes the address of every argument and, behind them, the lengths of the strings (size_t). */
typedef void Port_procedure();
Port_procedure __real_mpi_recv_, __real_mpi_allreduce_, __real_mpi_alltoallv_, __real_dstedc_, __real_dsteqr_, __real_dlaed4_;
int __real_dstegr_();
void _gfortran_flush_i4(int *Port_unit);

static int Port_armed, Port_allocations, Port_refuse, Port_mpi_error, Port_lapack, Port_zero;

static int Port_refused(void)
{
  return Port_armed && __atomic_add_fetch(&Port_allocations, 1, __ATOMIC_RELAXED)==Port_refuse;
}

void *__wrap_malloc(size_t Port_size)
{
  if (Port_refused()) return NULL;
  return Port_zero ? __real_calloc(1, Port_size) : __real_malloc(Port_size);
}

void *__wrap_calloc(size_t Port_count, size_t Port_size)
{
  return Port_refused() ? NULL : __real_calloc(Port_count, Port_size);
}

#ifdef PORT_ELPA_LOCAL
static size_t Port_seen_alignment, Port_seen_size;
static void **Port_pending_free;
void __real_free(void *);

void __wrap_free(void *Port_block)
{
  if (Port_pending_free) {
    if (Port_block!=*Port_pending_free) {
      fprintf(stderr, "aligned_mem passed a different pointer to free\n");
      exit(2);
    }
    Port_pending_free = NULL;
  }
  __real_free(Port_block);
}
#endif

int __wrap_posix_memalign(void **Port_block, size_t Port_alignment, size_t Port_size)
{
#ifdef PORT_ELPA_LOCAL
  if (Port_armed) {
    Port_seen_alignment = Port_alignment;
    Port_seen_size = Port_size;
  }
#endif
  return Port_refused() ? ENOMEM : __real_posix_memalign(Port_block, Port_alignment, Port_size);
}

/* Unequal time steps distinguish the readings used to compute each reported interval. */
static double Port_clock(void)
{
  static int Port_readings;
  int Port_k = __atomic_add_fetch(&Port_readings, 1, __ATOMIC_RELAXED);
  return 0.1*Port_k + 0.01*Port_k*Port_k;
}
double __wrap_MPI_Wtime(void) { return Port_clock(); }
double __wrap_mpi_wtime_(void) { return Port_clock(); }

int __wrap_MPI_Recv(void *Port_b, int Port_n, MPI_Datatype Port_t, int Port_p, int Port_tag, MPI_Comm Port_c,
                    MPI_Status *Port_s)
{
  int Port_error = __real_MPI_Recv(Port_b, Port_n, Port_t, Port_p, Port_tag, Port_c, Port_s);
  return Port_armed && Port_mpi_error ? MPI_ERR_OTHER : Port_error;
}

void __wrap_mpi_recv_(void *Port_b, int *Port_n, int *Port_t, int *Port_p, int *Port_tag, int *Port_c, int *Port_s,
                      int *Port_error)
{
  __real_mpi_recv_(Port_b, Port_n, Port_t, Port_p, Port_tag, Port_c, Port_s, Port_error);
  if (Port_armed && Port_mpi_error) *Port_error = MPI_ERR_OTHER;
}

static struct Port_reduction_check {
  MPI_Datatype Port_type;
  int Port_count, Port_failed, Port_trace;
} *Port_reductions;

static void Port_observe_allreduce(int Port_n, MPI_Datatype Port_t, MPI_Op Port_op, MPI_Fint Port_c, int Port_error)
{
  const char *Port_comm = Port_c==mpi_comm_rows ? "mpi_comm_rows" : Port_c==mpi_comm_cols ? "mpi_comm_cols" : NULL;
  Port_reductions->Port_count++;
  if (Port_t!=Port_reductions->Port_type || Port_op!=MPI_SUM || !Port_comm || Port_error!=MPI_SUCCESS)
    Port_reductions->Port_failed = 1;
  else if (Port_reductions->Port_trace)
    printf("Allreduce %d %s count=%d MPI_SUM\n", Port_reductions->Port_count, Port_comm, Port_n);
}

int __wrap_MPI_Allreduce(const void *Port_s, void *Port_r, int Port_n, MPI_Datatype Port_t, MPI_Op Port_op, MPI_Comm Port_c)
{
  int Port_error = __real_MPI_Allreduce(Port_s, Port_r, Port_n, Port_t, Port_op, Port_c);
  if (Port_reductions) Port_observe_allreduce(Port_n, Port_t, Port_op, MPI_Comm_c2f(Port_c), Port_error);
  return Port_error;
}

void __wrap_mpi_allreduce_(void *Port_s, void *Port_r, MPI_Fint *Port_n, MPI_Fint *Port_t, MPI_Fint *Port_op,
                           MPI_Fint *Port_c, MPI_Fint *Port_error)
{
  __real_mpi_allreduce_(Port_s, Port_r, Port_n, Port_t, Port_op, Port_c, Port_error);
  if (Port_reductions)
    Port_observe_allreduce(*Port_n, MPI_Type_f2c(*Port_t), MPI_Op_f2c(*Port_op), *Port_c, *Port_error);
}

int __wrap_MPI_Alltoallv(const void *Port_s, const int *Port_sn, const int *Port_sd, MPI_Datatype Port_st, void *Port_r,
                         const int *Port_rn, const int *Port_rd, MPI_Datatype Port_rt, MPI_Comm Port_c)
{
  int Port_error = __real_MPI_Alltoallv(Port_s, Port_sn, Port_sd, Port_st, Port_r, Port_rn, Port_rd, Port_rt, Port_c);
  return Port_armed && Port_mpi_error ? MPI_ERR_OTHER : Port_error;
}

void __wrap_mpi_alltoallv_(void *Port_s, int *Port_sn, int *Port_sd, int *Port_st, void *Port_r, int *Port_rn,
                           int *Port_rd, int *Port_rt, int *Port_c, int *Port_error)
{
  __real_mpi_alltoallv_(Port_s, Port_sn, Port_sd, Port_st, Port_r, Port_rn, Port_rd, Port_rt, Port_c, Port_error);
  if (Port_armed && Port_mpi_error) *Port_error = MPI_ERR_OTHER;
}

/* What an unsuccessful LAPACK routine may leave: other values in the arrays. */
static void Port_disturb(int Port_n, double *Port_d, double *Port_e, double *Port_z, int Port_ldz, int *Port_info)
{
  int Port_i, Port_j;
  for (Port_i=0; Port_i<Port_n; Port_i++) {
    Port_d[Port_i] = 100.0 - Port_i;
    if (Port_i<Port_n-1) Port_e[Port_i] = -50.0 + Port_i;
    for (Port_j=0; Port_j<Port_n; Port_j++) Port_z[Port_i + Port_j*Port_ldz] = 0.5*Port_i - Port_j;
  }
  *Port_info = 3;
}

/* Two eigenvalues change their places, with the eigenvectors. */
static void Port_exchange(int Port_n, double *Port_d, double *Port_z, int Port_ldz, int Port_a, int Port_b)
{
  int Port_i;
  double Port_t = Port_d[Port_a];
  Port_d[Port_a] = Port_d[Port_b];
  Port_d[Port_b] = Port_t;
  for (Port_i=0; Port_i<Port_n; Port_i++) {
    Port_t = Port_z[Port_i + Port_a*Port_ldz];
    Port_z[Port_i + Port_a*Port_ldz] = Port_z[Port_i + Port_b*Port_ldz];
    Port_z[Port_i + Port_b*Port_ldz] = Port_t;
  }
}

void __wrap_dstedc_(char *Port_compz, int *Port_n, double *Port_d, double *Port_e, double *Port_z, int *Port_ldz,
                    double *Port_work, int *Port_lwork, int *Port_iwork, int *Port_liwork, int *Port_info,
                    size_t Port_len)
{
  int Port_j, Port_m = *Port_n - 1;
  if (Port_armed && (Port_lapack==1 || Port_lapack==2)) {
    Port_disturb(*Port_n, Port_d, Port_e, Port_z, *Port_ldz, Port_info);
    return;
  }
  __real_dstedc_(Port_compz, Port_n, Port_d, Port_e, Port_z, Port_ldz, Port_work, Port_lwork, Port_iwork, Port_liwork,
                 Port_info, Port_len);
  if (Port_armed && Port_lapack==3)
    for (Port_j=0; 2*Port_j<Port_m; Port_j++) Port_exchange(*Port_n, Port_d, Port_z, *Port_ldz, Port_j, Port_m-Port_j);
  if (Port_armed && Port_lapack==4 && Port_m>0) Port_exchange(*Port_n, Port_d, Port_z, *Port_ldz, Port_m-1, Port_m);
  if (Port_armed && Port_lapack==7 && Port_m>0) Port_d[Port_m] = nextafter(Port_d[Port_m-1], -HUGE_VAL);
}

void __wrap_dsteqr_(char *Port_compz, int *Port_n, double *Port_d, double *Port_e, double *Port_z, int *Port_ldz,
                    double *Port_work, int *Port_info, size_t Port_len)
{
  if (Port_armed && Port_lapack==2) Port_disturb(*Port_n, Port_d, Port_e, Port_z, *Port_ldz, Port_info);
  else __real_dsteqr_(Port_compz, Port_n, Port_d, Port_e, Port_z, Port_ldz, Port_work, Port_info, Port_len);
}

/* The arguments that it does not use are only handed on. */
int __wrap_dstegr_(void *Port_jobz, void *Port_range, int *Port_n, void *Port_d, double *Port_e, void *Port_vl, void *Port_vu,
                   void *Port_il, void *Port_iu, void *Port_abstol, void *Port_m, double *Port_w, double *Port_z, int *Port_ldz,
                   void *Port_isuppz, void *Port_work, void *Port_lwork, void *Port_iwork, void *Port_liwork, int *Port_info)
{
  if (Port_armed && (Port_lapack==1 || Port_lapack==2)) {
    Port_disturb(*Port_n, Port_w, Port_e, Port_z, *Port_ldz, Port_info);
    return 0;
  }
  return __real_dstegr_(Port_jobz, Port_range, Port_n, Port_d, Port_e, Port_vl, Port_vu, Port_il, Port_iu, Port_abstol,
                        Port_m, Port_w, Port_z, Port_ldz, Port_isuppz, Port_work, Port_lwork, Port_iwork, Port_liwork,
                        Port_info);
}

/* delta(j) is d(j) minus the eigenvalue. */
void __wrap_dlaed4_(int *Port_n, int *Port_i, double *Port_d, double *Port_z, double *Port_delta, double *Port_rho,
                    double *Port_dlam, int *Port_info)
{
  int Port_j;
  __real_dlaed4_(Port_n, Port_i, Port_d, Port_z, Port_delta, Port_rho, Port_dlam, Port_info);
  if (Port_armed && Port_lapack==5) {
    for (Port_j=0; Port_j<*Port_n; Port_j++) Port_delta[Port_j] = 7.0 - Port_j;
    *Port_info = 1;
  }
  if (Port_armed && Port_lapack==6 && *Port_i==1)
    for (Port_j=0; Port_j<*Port_n; Port_j++) Port_delta[Port_j] -= 100.0;
}

/* The text of the driver, of the C library and of unit 6 stays in the order of the statements. */
static void Port_call_start(void)
{
  fflush(stdout);
  Port_allocations = 0;
  Port_refuse = Port_get("refuse", 0);
  Port_mpi_error = Port_get("mpierror", 0);
  /* Keep every rank silent during fault injection, including the allocation control run. */
  if (Port_reductions)
    Port_reductions->Port_trace = !Port_refuse && !Port_mpi_error && !Port_lapack && !getenv("PORT_ELPA_COUNT");
  if (Port_rank!=Port_get("rank", 0)) Port_refuse = 0;
  Port_armed = 1;
}

/* The number of allocations of the call, also when it ends the process with a STOP. */
static void Port_call_end(void)
{
  const char *Port_name = getenv("PORT_ELPA_COUNT");
  FILE *Port_file;
  if (!Port_armed) return;
  Port_armed = 0;
  if (Port_name==NULL || Port_rank!=Port_get("rank", 0)) return;
  Port_file = fopen(Port_name, "w");
  fprintf(Port_file, "%d\n", Port_allocations);
  fclose(Port_file);
}

static void Port_call_stop(void)
{
  static int Port_output_unit = 6;
  Port_call_end();
  _gfortran_flush_i4(&Port_output_unit);
}

/* ---- the process grid and the distributed arrays ------------------------ */

/* my_prow, my_pcol and nblk are variables of openmx_common.h. */
static int Port_parts, Port_rows, Port_cols, Port_band, communicator, obj;

static void Port_grid(void)
{
  MPI_Comm Port_row_comm, Port_col_comm;
  Port_band = Port_get("band", 0);
  Port_rows = Port_get("rows", 1);
  Port_cols = Port_nproc/Port_rows;
  my_prow = Port_rank%Port_rows;
  my_pcol = Port_rank/Port_rows;
  Port_split_grid(&Port_row_comm, &Port_col_comm, &mpi_comm_rows, &mpi_comm_cols);
  communicator = MPI_Comm_c2f(MPI_COMM_WORLD);
}

/* Port_n elements that no statement has set. */
static double *Port_array(int Port_n)
{
  double *Port_a = malloc(sizeof(double)*(Port_n<1 ? 1 : Port_n)*Port_parts);
  int Port_k;
  for (Port_k=0; Port_k<Port_n*Port_parts; Port_k++) Port_a[Port_k] = -1000.0 - 0.125*Port_k;
  return Port_a;
}

static void Port_show(const char *Port_label, const double *Port_a, int Port_n)
{
  Port_d(Port_label, Port_a, Port_n*Port_parts);
}

/* Element (i,j) of a symmetric or Hermitian matrix. With band=k only the diagonal and the k-th subdiagonal have
 * elements, with positive ones, zeros and negative ones in the latter: a Householder transformation finds a column
 * with one element or none. */
static void Port_symmetric(double *Port_z, int Port_i, int Port_j)
{
  int Port_low = Port_i<Port_j ? Port_i : Port_j, Port_high = Port_i<Port_j ? Port_j : Port_i;
  Port_z[0] = Port_value(17*Port_low + 5*Port_high) + (Port_i==Port_j ? 3.0 + 0.5*Port_i : 0.0);
  if (Port_parts==2)
    Port_z[1] = Port_i==Port_j ? 0.0 : (Port_i<Port_j ? 1.0 : -1.0)*Port_value(11*Port_low + 3*Port_high + 1);
  if (Port_band && Port_i!=Port_j) {
    Port_z[0] = Port_high-Port_low==Port_band ? (1 - Port_low%3)*(0.5 + 0.125*Port_low) : 0.0;
    if (Port_parts==2) Port_z[1] = 0.0;
  }
}

/* Element (i,j) of a matrix without a symmetry. */
static void Port_general(double *Port_z, int Port_i, int Port_j)
{
  Port_z[0] = Port_value(7*Port_i + 13*Port_j) + (Port_i==Port_j);
  if (Port_parts==2) Port_z[1] = Port_value(5*Port_i + 3*Port_j + 2);
}

/* The local part of a block-cyclic matrix with its leading dimension; the other elements stay unset. */
static double *Port_distributed(void (*Port_element)(double *, int, int), int na, int Port_columns, int nblk, int lda,
                                int matrixCols)
{
  double *Port_a = Port_array(lda*matrixCols);
  int ig, jg, il, jl;
  PORT_FOR_LOCAL(jg, jl, Port_columns, nblk, my_pcol, Port_cols)
    PORT_FOR_LOCAL(ig, il, na, nblk, my_prow, Port_rows)
      Port_element(Port_a + Port_parts*(il + jl*lda), ig, jg);
  return Port_a;
}

/* An array descriptor of libgfortran.so.5 (libgfortran.h) of a contiguous array. */
typedef struct {
  double *Port_base;
  ptrdiff_t Port_offset;
  size_t Port_elem_len;
  int Port_version;
  signed char Port_rank, Port_type;
  short Port_attribute;
  ptrdiff_t Port_span;
  struct { ptrdiff_t Port_stride, Port_lower, Port_upper; } Port_dim[4];
} Port_descriptor;

static Port_descriptor Port_describe(double *Port_base, int Port_n1, int Port_n2, int Port_n3, int Port_n4)
{
  Port_descriptor Port_x;
  int Port_n[4], Port_k;
  ptrdiff_t Port_stride = 1;
  Port_n[0] = Port_n1; Port_n[1] = Port_n2; Port_n[2] = Port_n3; Port_n[3] = Port_n4;
  memset(&Port_x, 0, sizeof(Port_x));
  Port_x.Port_base = Port_base;
  Port_x.Port_span = Port_x.Port_elem_len = sizeof(double)*Port_parts;
  Port_x.Port_type = Port_parts==1 ? 3 : 4;
  for (Port_k=0; Port_k<4 && Port_n[Port_k]>=0; Port_k++) {
    Port_x.Port_rank++;
    Port_x.Port_dim[Port_k].Port_stride = Port_stride;
    Port_x.Port_dim[Port_k].Port_lower = 1;
    Port_x.Port_dim[Port_k].Port_upper = Port_n[Port_k];
    Port_x.Port_offset -= Port_stride;
    Port_stride *= Port_n[Port_k];
  }
  return Port_x;
}

static int Port_extent(const Port_descriptor *Port_x, int Port_k)
{
  return Port_x->Port_dim[Port_k].Port_upper - Port_x->Port_dim[Port_k].Port_lower + 1;
}

/* ---- the procedures ----------------------------------------------------- */

#define PORT_LOGICAL int
Port_procedure   /* the steps of the two-stage solver */
  __elpa2_compute_real_MOD_bandred_real_double, __elpa2_compute_complex_MOD_bandred_complex_double,
  __elpa2_compute_real_MOD_trans_ev_band_to_full_real_double,
  __elpa2_compute_complex_MOD_trans_ev_band_to_full_complex_double,
  __elpa2_compute_real_MOD_tridiag_band_real_double, __elpa2_compute_complex_MOD_tridiag_band_complex_double,
  __elpa2_compute_real_MOD_trans_ev_tridi_to_band_real_double,
  __elpa2_compute_complex_MOD_trans_ev_tridi_to_band_complex_double,
  __redist_real_MOD_redist_band_real_double, __redist_complex_MOD_redist_band_complex_double;
Port_procedure   /* its kernels */
  __compute_hh_trafo_real_MOD_compute_hh_trafo_real_openmp_double,
  __compute_hh_trafo_complex_MOD_compute_hh_trafo_complex_openmp_double,
  double_hh_trafo_real_generic_double_, double_hh_trafo_complex_generic_double_, single_hh_trafo_complex_generic_double_,
  hh_trafo_complex_kernel_12_2hv_double_, hh_trafo_complex_kernel_8_2hv_double_, hh_trafo_complex_kernel_4_2hv_double_;
Port_procedure   /* its procedures without a caller, and its small modules */
  __elpa2_compute_real_MOD_band_band_real_double, __elpa2_compute_real_MOD_wy_gen_double,
  __elpa2_compute_real_MOD_wy_left_double, __elpa2_compute_real_MOD_wy_right_double, __elpa2_compute_real_MOD_wy_symm_double,
  __elpa2_workload_MOD_determine_workload, __elpa2_workload_MOD_divide_band, __elpa_utilities_MOD_check_alloc,
  __elpa_utilities_MOD_check_alloc_cuda_f, __elpa_utilities_MOD_check_dealloc_cuda_f, __elpa_utilities_MOD_check_memcpy_cuda_f;
Port_procedure   /* the tridiagonal solvers */
  __elpa1_compute_real_MOD_solve_tridi_double, __elpa1_compute_real_MOD_solve_tridi_double_impl,
  __elpa1_compute_real_MOD_merge_systems_double, __elpa1_compute_real_MOD_solve_secular_equation_double,
  __elpa1_MOD_solve_tridi, __elpa1_MOD_merge_systems, __elpa1_MOD_solve_secular_equation,
  __elpa1_MOD_solve_tridi_single_dsteqr, __elpa1_MOD_solve_tridi_single_dstedc, __elpa1_MOD_solve_tridi_single_dstegr;
Port_procedure   /* the drivers */
  elpa_solve_evp_real_2stage_double_impl_, elpa_solve_evp_complex_2stage_double_impl_, solve_evp_real_, solve_evp_complex_;
int __elpa1_MOD_local_index();
/* A LOGICAL of the original and a bool of the port: only the first byte is written. */
extern char __elpa1_MOD_elpa_print_times;
extern double __elpa1_MOD_time_evp_fwd, __elpa1_MOD_time_evp_solve, __elpa1_MOD_time_evp_back;
extern int __elpa2_compute_real_MOD_which_qr_decomposition;

/* ---- the two-stage solver ------------------------------------------------ */

/* The arguments that the steps of the two-stage solver share. */
static int na, nev, nbw, lda, ldq, matrixCols, numBlocks, useGPU, useQR, wantDebug, max_threads;
static intptr_t Port_device[5];

static void Port_two_stage_arguments(void)
{
  int Port_local;
  Port_grid();
  na = Port_get("na", 14);
  nblk = Port_get("nblk", 2);
  nbw = Port_get("nbw", 4);
  nev = Port_get("nev", na);
  max_threads = Port_get("threads", 1);
  Port_local = Port_owned(na, nblk, my_prow, Port_rows);
  lda = Port_local + Port_get("pad", 1);
  ldq = Port_local + Port_get("padq", 1);
  matrixCols = Port_owned(na, nblk, my_pcol, Port_cols);
  /* Let the comparison check the complete physical arrays on each rank
   * without a second implementation of the block-cyclic distribution. */
  printf("local rows=%d cols=%d\n", Port_local, matrixCols);
  numBlocks = nbw>0 && na>0 ? (na-1)/nbw + 1 : 1;
}

/* Preparation for band_to_full always needs the ordinary reduction, even when the
 * backtransform itself is called with useQR or useGPU. */
static double *Port_bandred(double *a_mat, PORT_LOGICAL *success, int Port_prepare)
{
  double *tmat = Port_array(nbw*nbw*numBlocks);
  int Port_gpu = Port_prepare ? 0 : useGPU, Port_qr = Port_prepare ? 0 : useQR;
#define PORT_BANDRED &obj, &na, a_mat, Port_device, &lda, &nblk, &nbw, &matrixCols, &numBlocks, &mpi_comm_rows, \
  &mpi_comm_cols, tmat, Port_device+1, &wantDebug, &Port_gpu, success
  if (!Port_prepare) Port_call_start();
  if (Port_parts==1) __elpa2_compute_real_MOD_bandred_real_double(PORT_BANDRED, &Port_qr, &max_threads);
  else __elpa2_compute_complex_MOD_bandred_complex_double(PORT_BANDRED, &max_threads);
  if (!Port_prepare) Port_call_stop();
  return tmat;
}

static void Port_case_bandred(void)
{
  PORT_LOGICAL success = 0;
  double *a_mat, *tmat;
  struct Port_reduction_check Port_check = {.Port_type = Port_parts==1 ? MPI_REAL8 : MPI_DOUBLE_COMPLEX};
  Port_two_stage_arguments();
  a_mat = Port_distributed(Port_symmetric, na, na, nblk, lda, matrixCols);
  if (!useGPU && !useQR) Port_reductions = &Port_check;
  tmat = Port_bandred(a_mat, &success, 0);
  if (Port_reductions && success) {
    /* Every rank reduces the matrix twice per step (elpa2_bandred_template.F90:585,873). */
    int Port_minimum = 2*(numBlocks-1);
    if (Port_check.Port_failed || Port_check.Port_count<Port_minimum) {
      fprintf(stderr, "bandred rank %d: Allreduce calls %d minimum %d, invalid call %d\n",
              Port_rank, Port_check.Port_count, Port_minimum, Port_check.Port_failed);
      MPI_Abort(MPI_COMM_WORLD, 2);
    }
  }
  Port_reductions = NULL;
  printf("bandred na=%d nblk=%d nbw=%d success=%d\n", na, nblk, nbw, success);
  Port_show("a_mat", a_mat, lda*matrixCols);
  Port_show("tmat", tmat, nbw*nbw*numBlocks);
}

static void Port_case_band_to_full(void)
{
  PORT_LOGICAL success = 0;
  double *a_mat, *tmat, *q_mat;
  Port_two_stage_arguments();
  a_mat = Port_distributed(Port_symmetric, na, na, nblk, lda, matrixCols);
  tmat = Port_bandred(a_mat, &success, 1);
  q_mat = Port_distributed(Port_general, na, nev, nblk, ldq, matrixCols);
#define PORT_BAND_TO_FULL &obj, &na, &nev, &nblk, &nbw, a_mat, Port_device, &lda, tmat, Port_device+1, q_mat, Port_device+2, \
  &ldq, &matrixCols, &numBlocks, &mpi_comm_rows, &mpi_comm_cols, &useGPU
  Port_call_start();
  if (Port_parts==1) __elpa2_compute_real_MOD_trans_ev_band_to_full_real_double(PORT_BAND_TO_FULL, &useQR);
  else __elpa2_compute_complex_MOD_trans_ev_band_to_full_complex_double(PORT_BAND_TO_FULL);
  Port_call_stop();
  printf("trans_ev_band_to_full qr=%d na=%d nqc=%d nblk=%d nbw=%d\n", useQR, na, nev, nblk, nbw);
  Port_show("q_mat", q_mat, ldq*matrixCols);
}

/* The band of a_mat to a tridiagonal matrix; the elements outside the band are not read. */
static Port_descriptor Port_tridiagonal(double *a_mat, double *d, double *e, int Port_gpu)
{
  Port_descriptor hh_trans = Port_describe(NULL, 0, 0, -1, -1);
  (Port_parts==1 ? __elpa2_compute_real_MOD_tridiag_band_real_double : __elpa2_compute_complex_MOD_tridiag_band_complex_double)(
    &obj, &na, &nbw, &nblk, a_mat, Port_device, &lda, d, e, &matrixCols, &hh_trans, &mpi_comm_rows, &mpi_comm_cols,
    &communicator, &Port_gpu, &wantDebug, &max_threads);
  return hh_trans;
}

static void Port_case_tridiag_band(void)
{
  double *a_mat, *d, *e;
  Port_descriptor hh_trans;
  int Port_k;
  Port_two_stage_arguments();
  a_mat = Port_distributed(Port_symmetric, na, na, nblk, lda, matrixCols);
  d = malloc(sizeof(double)*na);
  e = malloc(sizeof(double)*na);
  for (Port_k=0; Port_k<na; Port_k++) d[Port_k] = e[Port_k] = -7.0 - Port_k;
  Port_call_start();
  hh_trans = Port_tridiagonal(a_mat, d, e, useGPU);
  Port_call_stop();
  printf("tridiag_band na=%d nb=%d nblk=%d hh_trans(%d,%d)\n", na, nbw, nblk, Port_extent(&hh_trans, 0),
         Port_extent(&hh_trans, 1));
  Port_d("d", d, na);
  Port_d("e", e, na);
  Port_show("hh_trans", hh_trans.Port_base, Port_extent(&hh_trans, 0)*Port_extent(&hh_trans, 1));
}

static void Port_case_tridi_to_band(void)
{
  int kernel = Port_get("kernel", 1);
  PORT_LOGICAL success = 0;
  double *a_mat, *d, *e, *q;
  Port_descriptor hh_trans;
  Port_two_stage_arguments();
  if (Port_get("vectors", 1)) {
    a_mat = Port_distributed(Port_symmetric, na, na, nblk, lda, matrixCols);
    d = malloc(sizeof(double)*na);
    e = malloc(sizeof(double)*na);
    hh_trans = Port_tridiagonal(a_mat, d, e, 0);
  }
  else hh_trans = Port_describe(Port_array(nbw), nbw, 1, -1, -1);
  q = Port_distributed(Port_general, na, nev, nblk, ldq, matrixCols);
  Port_call_start();
  (Port_parts==1 ? __elpa2_compute_real_MOD_trans_ev_tridi_to_band_real_double
                 : __elpa2_compute_complex_MOD_trans_ev_tridi_to_band_complex_double)(
    &obj, &na, &nev, &nblk, &nbw, q, Port_device+2, &ldq, &matrixCols, &hh_trans, &mpi_comm_rows, &mpi_comm_cols, &wantDebug,
    &useGPU, &max_threads, &success, &kernel);
  Port_call_stop();
  printf("trans_ev_tridi_to_band na=%d nev=%d nblk=%d nbw=%d kernel=%d success=%d\n", na, nev, nblk, nbw, kernel, success);
  Port_show("q", q, ldq*matrixCols);
}

static void Port_case_redist_band(void)
{
  int nblocks_total, Port_n1, Port_n2, *block_limits;
  double *a_mat, *Port_ab;
  Port_descriptor ab;
  Port_two_stage_arguments();
  nblocks_total = (na-1)/nbw + 1;
  block_limits = malloc(sizeof(int)*(Port_nproc+1));
  __elpa2_workload_MOD_divide_band(&obj, &nblocks_total, &Port_nproc, block_limits);
  a_mat = Port_distributed(Port_symmetric, na, na, nblk, lda, matrixCols);
  Port_n1 = 2*nbw;
  Port_n2 = (block_limits[Port_rank+1] - block_limits[Port_rank] + 1)*nbw;
  Port_ab = Port_array(Port_n1*Port_n2);
  ab = Port_describe(Port_ab, Port_n1, Port_n2, -1, -1);
  Port_call_start();
  (Port_parts==1 ? __redist_real_MOD_redist_band_real_double : __redist_complex_MOD_redist_band_complex_double)(
    &obj, a_mat, Port_device, &lda, &na, &nblk, &nbw, &matrixCols, &mpi_comm_rows, &mpi_comm_cols, &communicator, &ab, &useGPU);
  Port_call_stop();
  printf("redist_band na=%d nblk=%d nbw=%d ab(%d,%d)\n", na, nblk, nbw, Port_n1, Port_n2);
  Port_show("ab", Port_ab, Port_n1*Port_n2);
}

/* Every kernel number on stripes of one thread: the stripes before the last one, the last one, and one behind the
 * eigenvectors. */
static void Port_case_hh_trafo(void)
{
  static const int Port_shapes[][4] = {   /* stripe_count, l_nev, ncols, nbw */
    {1, 5, 1, 3}, {1, 8, 4, 4}, {2, 13, 5, 4}, {3, 9, 3, 2}, {1, 4, 0, 4}
  };
  int Port_s, Port_k, kernel, istripe, stripe_width = 8, a_dim2 = 16, max_thread = 1, a_off = 2, max_blk_size = 9, off = 1;
  int stripe_count, l_nev, ncols, nbw, n_times, my_thread = 1, thread_width, Port_n;
  int64_t kernel_flops;
  double *Port_a, *bcast_buffer, kernel_time;
  Port_descriptor a;
  printf("hh-trafo gpu=%d debug=%d\n", useGPU, wantDebug);
  for (Port_s=0; Port_s<(int)(sizeof(Port_shapes)/sizeof(Port_shapes[0])); Port_s++)
    for (kernel=0; kernel<=(Port_parts==1 ? 21 : 14); kernel++) {
      stripe_count = Port_shapes[Port_s][0]; l_nev = Port_shapes[Port_s][1];
      ncols = Port_shapes[Port_s][2]; nbw = Port_shapes[Port_s][3];
      thread_width = l_nev;
      Port_n = stripe_width*a_dim2*stripe_count;
      Port_a = Port_array(Port_n);
      bcast_buffer = Port_array(nbw*max_blk_size);
      for (Port_k=0; Port_k<Port_n*Port_parts; Port_k++) Port_a[Port_k] = Port_value(3*Port_k + kernel);
      for (Port_k=0; Port_k<nbw*max_blk_size*Port_parts; Port_k++) bcast_buffer[Port_k] = Port_value(5*Port_k + 2);
      a = Port_describe(Port_a, stripe_width, a_dim2, stripe_count, max_thread);
      kernel_flops = 11; kernel_time = 0.25; n_times = 3;
#define PORT_STRIPES &obj, &useGPU, &wantDebug, &a, Port_device, &stripe_width, &a_dim2, &stripe_count, &max_thread, &l_nev, \
  &a_off, &nbw, &max_blk_size, bcast_buffer, Port_device+1
#define PORT_COUNTS Port_device+3, &kernel_flops, &kernel_time, &n_times, &off, &ncols, &istripe, &my_thread, &thread_width, \
  &kernel
      for (istripe=1; istripe<=stripe_count; istripe++)
        if (Port_parts==1)
          __compute_hh_trafo_real_MOD_compute_hh_trafo_real_openmp_double(PORT_STRIPES, Port_device+2, PORT_COUNTS);
        else __compute_hh_trafo_complex_MOD_compute_hh_trafo_complex_openmp_double(PORT_STRIPES, PORT_COUNTS);
      printf("compute_hh_trafo kernel=%d stripes=%d l_nev=%d ncols=%d nbw=%d flops=%lld time=%a times=%d\n", kernel,
             stripe_count, l_nev, ncols, nbw, (long long)kernel_flops, kernel_time, n_times);
      Port_show("a", Port_a, Port_n);
      free(Port_a);
      free(bcast_buffer);
    }
}

/* The kernels of one and of two Householder vectors on every number of rows, and the three kernels of two vectors
 * and a fixed number of rows, which have no caller. */
static void Port_kernels(int Port_vectors)
{
  static const int Port_columns[] = {2, 3, 5, 8}, Port_fixed[] = {12, 8, 4};
  Port_procedure *Port_2hv[] = {hh_trafo_complex_kernel_12_2hv_double_, hh_trafo_complex_kernel_8_2hv_double_,
                                hh_trafo_complex_kernel_4_2hv_double_};
  int Port_c, Port_k, Port_n, Port_row, nb, nq, ldq = Port_get("ldq", 28), ldh;
  int Port_first = Port_get("nq", 0);
  int Port_last = Port_get("last", Port_vectors==3 ? PORT_RUNS(Port_fixed)-1 : 24);
  double *q, *hh, s[2];
  if (Port_vectors==3 && (Port_parts!=2 || Port_first<0 || Port_last<Port_first || Port_last>=PORT_RUNS(Port_fixed))) {
    fprintf(stderr, "Expected complex data and a valid fixed kernel index\n");
    exit(2);
  }
  for (Port_c=0; Port_c<PORT_RUNS(Port_columns); Port_c++)
    for (Port_row=Port_first; Port_row<=Port_last; Port_row++) {
      nq = Port_vectors==3 ? Port_fixed[Port_row] : Port_row;
      nb = Port_columns[Port_c];
      ldh = nb + 2;
      Port_n = ldq*(nb+1);
      q = Port_array(Port_n);
      hh = Port_array(2*ldh);
      for (Port_k=0; Port_k<Port_n*Port_parts; Port_k++) q[Port_k] = Port_value(3*Port_k + nq + 40);
      for (Port_k=0; Port_k<2*ldh*Port_parts; Port_k++) hh[Port_k] = Port_value(5*Port_k + nb);
      s[0] = Port_value(nb); s[1] = Port_value(nb + 9);
      printf("kernel parts=%d vectors=%d nb=%d nq=%d ldq=%d\n", Port_parts, Port_vectors, nb, nq, ldq);
      Port_call_start();
      if (Port_vectors==1) single_hh_trafo_complex_generic_double_(q, hh, &nb, &nq, &ldq);
      else if (Port_vectors==3) Port_2hv[Port_row](q, hh, &nb, &ldq, &ldh, s);
      else (Port_parts==1 ? double_hh_trafo_real_generic_double_ : double_hh_trafo_complex_generic_double_)(
             q, hh, &nb, &nq, &ldq, &ldh);
      Port_call_stop();
      Port_show("q", q, Port_n);
      free(q);
      free(hh);
    }
}

/* ---- the banded reduction, which has no caller ----------------------------- */

static void Port_case_band_band(void)
{
  int nb = Port_get("nbw", 4), nb2 = Port_get("nb2", 1), nblocks_total, nblocks_total2, nblocks, nblocks2, nbCol, nb2Col;
  int *Port_limits, *Port_limits2, Port_i, Port_j, Port_first;
  double *ab, *ab2, *d, *e;
  Port_grid();
  na = Port_get("na", 16);
  Port_limits = malloc(sizeof(int)*(Port_nproc+1));
  Port_limits2 = malloc(sizeof(int)*(Port_nproc+1));
  nblocks_total = (na-1)/nb + 1;
  nblocks_total2 = (na-1)/nb2 + 1;
  __elpa2_workload_MOD_divide_band(&obj, &nblocks_total, &Port_nproc, Port_limits);
  __elpa2_workload_MOD_divide_band(&obj, &nblocks_total2, &Port_nproc, Port_limits2);
  nblocks = Port_limits[Port_rank+1] - Port_limits[Port_rank];
  nblocks2 = Port_limits2[Port_rank+1] - Port_limits2[Port_rank];
  nbCol = (nblocks+1)*nb;
  nb2Col = nblocks2*nb2;
  Port_first = Port_limits[Port_rank]*nb;
  ab = Port_array(2*nb*nbCol);
  ab2 = Port_array(2*nb2*nb2Col);
  d = Port_array(na);
  e = Port_array(na);
  for (Port_i=0; Port_i<2*nb*nbCol; Port_i++) ab[Port_i] = 0.0;
  for (Port_j=0; Port_j<nblocks*nb && Port_first+Port_j<na; Port_j++)
    for (Port_i=0; Port_i<=nb && Port_first+Port_j+Port_i<na; Port_i++)
      Port_symmetric(ab + Port_i + Port_j*2*nb, Port_first + Port_j + Port_i, Port_first + Port_j);
  Port_call_start();
  __elpa2_compute_real_MOD_band_band_real_double(&obj, &na, &nb, &nbCol, &nb2, &nb2Col, ab, ab2, d, e, &communicator);
  Port_call_stop();
  printf("band_band_real na=%d nb=%d nb2=%d nbCol=%d nb2Col=%d\n", na, nb, nb2, nbCol, nb2Col);
  Port_show("ab", ab, 2*nb*nbCol);
  Port_show("ab2", ab2, 2*nb2*nb2Col);
  Port_show("d", d, na);
  Port_show("e", e, na);
}

static void Port_case_wy(void)
{
  static const int Port_shapes[][4] = {{5, 7, 1, 7}, {6, 5, 3, 9}, {1, 1, 1, 1}, {4, 8, 4, 8}, {0, 3, 2, 8}};
  const int Port_zero_n = Port_get("zero_n", 0);
  int Port_s, Port_k, n, m, nb, lda, lda2;
  double *A, *W, *Y, *tau, *mem, *mem2;
  for (Port_s=0; Port_s<(int)(sizeof(Port_shapes)/sizeof(Port_shapes[0])); Port_s++) {
    n = Port_shapes[Port_s][0]; m = Port_shapes[Port_s][1]; nb = Port_shapes[Port_s][2]; lda2 = Port_shapes[Port_s][3];
    if ((n==0)!=Port_zero_n) continue;
    lda = 12;
    A = Port_array(lda*12); W = Port_array(lda2*nb); Y = Port_array(lda2*nb); tau = Port_array(nb);
    mem = Port_array(12*nb); mem2 = Port_array(nb*nb);
    for (Port_k=0; Port_k<lda*12; Port_k++) A[Port_k] = Port_value(3*Port_k + 1);
    for (Port_k=0; Port_k<lda2*nb; Port_k++) Y[Port_k] = Port_value(7*Port_k + 4);
    for (Port_k=0; Port_k<nb; Port_k++) tau[Port_k] = 1.0 + 0.25*Port_value(Port_k);
    printf("wy n=%d m=%d nb=%d lda2=%d\n", n, m, nb, lda2);
    __elpa2_compute_real_MOD_wy_gen_double(&obj, &m, &nb, W, Y, tau, mem, &lda2);
    Port_show("W", W, lda2*nb); Port_show("mem", mem, 12*nb);
    __elpa2_compute_real_MOD_wy_left_double(&obj, &n, &m, &nb, A, &lda, W, Y, mem, &lda2);
    Port_show("left A", A, lda*12); Port_show("mem", mem, 12*nb);
    /* With n=0 the first DGEMM in wy_right stops before control returns to the observer. */
    if (Port_zero_n) fflush(stdout);
    __elpa2_compute_real_MOD_wy_right_double(&obj, &n, &m, &nb, A, &lda, W, Y, mem, &lda2);
    Port_show("right A", A, lda*12); Port_show("mem", mem, 12*nb);
    __elpa2_compute_real_MOD_wy_symm_double(&obj, &m, &nb, A, &lda, W, Y, mem, mem2, &lda2);
    Port_show("symm A", A, lda*12); Port_show("mem", mem, 12*nb); Port_show("mem2", mem2, nb*nb);
    free(A); free(W); free(Y); free(tau); free(mem); free(mem2);
  }
}

/* ---- the tridiagonal solvers ------------------------------------------------ */

/* A tridiagonal matrix whose halves have no eigenvalue in common (Port_kind 0), or with equal elements, whose
 * eigenvectors rotate and deflate (1). */
static void Port_tridiagonal_matrix(double **d, double **e)
{
  int Port_k, Port_kind = Port_get("kind", 0);
  printf("tridiagonal kind=%d\n", Port_kind);
  *d = malloc(sizeof(double)*(na + 1));
  *e = malloc(sizeof(double)*(na + 1));
  for (Port_k=0; Port_k<=na; Port_k++) {
    (*d)[Port_k] = Port_kind ? 2.0 : 0.25*Port_k + Port_value(3*Port_k);
    (*e)[Port_k] = Port_kind ? -1.0 : 0.5 + Port_value(5*Port_k + 1);
  }
}

static void Port_case_solve_tridi(void)
{
  PORT_LOGICAL success = 0;
  double *d, *e, *q;
  int Port_version = Port_get("version", 2018), Port_impl = Port_get("impl", 0);
  Port_two_stage_arguments();
  Port_tridiagonal_matrix(&d, &e);
  printf("solve_tridi version=%d impl=%d lapack=%d gpu=%d debug=%d\n",
         Port_version, Port_impl, Port_lapack, useGPU, wantDebug);
  q = Port_array(ldq*matrixCols);
  Port_call_start();
  if (Port_version==1)
    __elpa1_MOD_solve_tridi(&na, &nev, d, e, q, &ldq, &nblk, &mpi_comm_rows, &mpi_comm_cols);
  else
    (Port_impl ? __elpa1_compute_real_MOD_solve_tridi_double_impl : __elpa1_compute_real_MOD_solve_tridi_double)(
      &obj, &na, &nev, d, e, q, &ldq, &nblk, &matrixCols, &mpi_comm_rows, &mpi_comm_cols, &useGPU, &wantDebug, &success,
      &max_threads);
  Port_call_stop();
  printf("solve_tridi %d na=%d nev=%d nblk=%d success=%d\n", Port_version, na, nev, nblk, success);
  Port_d("d", d, na);
  Port_d("e", e, na);
  Port_show("q", q, ldq*matrixCols);
}

/* One merge step, with the columns of q on the process columns in turn (more than one of them: data=0 to 3 only). The
 * halves have the eigenvalues 0.75*k and 0.75*k + 0.1, and data selects
 *   0  q the identity, so that two components of the rank-one modification are not zero;
 *   1  a full q, so that none is zero;
 *   2  as 1 with eigenvalues in the second half that are equal to those of the first one or one rounding error below them:
 *      rotations deflate every second one;
 *   3  as 0 with ascending eigenvalues that are equal at the cut: one eigenvalue is left;
 *   4  as 1 with two components that are zero and a rotation whose eigenvalue comes before the last of them;
 *   5  as 1 with a NaN, which is deflated, between two eigenvalues that descend;
 *   6  as 5, where these two are deflated and the NaN is left;
 *   7  as 1 with the components of the first half zero: the upper part of the new q needs no product.
 * order=1 exchanges two eigenvalues of the first half, order=2 of the second half. check_monotony reports these and
 * the ones of data=5 and 6. coupling is the off-diagonal element in thousandths, and nev the number of the
 * eigenvectors that the output needs. */
static void Port_case_merge_systems(void)
{
  int nm, Port_k, Port_j, *l_col, *p_col, *p_col_out, npc_0 = 0, nqoff = 0, Port_order = Port_get("order", 0);
  int Port_data = Port_get("data", 0);
  PORT_LOGICAL success = 0;
  double *d, e, *q, Port_t;
  const double Port_ulp = 0x1p-51;   /* the spacing at 3 */
  Port_two_stage_arguments();
  nm = Port_get("nm", na/2);
  ldq = na + 1;
  l_col = malloc(sizeof(int)*na);
  p_col = malloc(sizeof(int)*na);
  p_col_out = malloc(sizeof(int)*na);
  d = malloc(sizeof(double)*na);
  q = Port_array(ldq*na);
  for (Port_k=0; Port_k<na; Port_k++) {
    l_col[Port_k] = Port_k/Port_cols + 1;
    p_col[Port_k] = Port_k%Port_cols;
    p_col_out[Port_k] = Port_k<nev ? p_col[Port_k] : -1;
    d[Port_k] = Port_data==3 ? 0.75*(Port_k - (Port_k>=nm)) : 0.75*(Port_k%nm) + 0.1*(Port_k>=nm && Port_data!=2);
    if (Port_data==2 && Port_k>=nm && Port_k%2) d[Port_k] = nextafter(d[Port_k], -1.0);
  }
  for (Port_k=0; Port_k<ldq*na; Port_k++) {
    Port_j = Port_k/ldq;
    if (p_col[Port_j]==my_pcol)
      q[Port_k%ldq + (l_col[Port_j] - 1)*ldq] = Port_data==0 || Port_data==3 ? Port_k%ldq==Port_j : Port_value(11*Port_k + 3);
  }
  /* Rows nm and nm+1 of q make the component of a column. */
#define PORT_COMPONENT(Port_column, Port_x) q[nm-1 + (Port_column)*ldq] = q[nm + (Port_column)*ldq] = (Port_x)
  if (Port_data==4) {
    d[4] = 3.0; d[5] = 3.0 + 6*Port_ulp; d[nm+4] = 3.0 + 8*Port_ulp;
    PORT_COMPONENT(0, 0.0); PORT_COMPONENT(5, 0.0); PORT_COMPONENT(4, 0.375); PORT_COMPONENT(nm+4, 0.375);
  }
  if (Port_data==5 || Port_data==6) {
    d[2] = 5.0; d[3] = NAN;
    for (Port_k=4; Port_k<nm; Port_k++) d[Port_k] = 1.0 + 0.2*(Port_k - 4);
    if (Port_data==5) PORT_COMPONENT(3, 0.0);
    else { PORT_COMPONENT(2, 0.0); PORT_COMPONENT(4, 0.0); }
  }
  for (Port_k=0; Port_data==7 && Port_k<nm; Port_k++) PORT_COMPONENT(Port_k, 0.0);
  Port_k = Port_order==1 ? 1 : nm;
  if (Port_order) { Port_t = d[Port_k]; d[Port_k] = d[Port_k+1]; d[Port_k+1] = Port_t; }
  e = 0.001*Port_get("coupling", 375);
  Port_call_start();
  if (Port_get("version", 2018)==1)
    __elpa1_MOD_merge_systems(&na, &nm, d, &e, q, &ldq, &nqoff, &nblk, &mpi_comm_rows, &mpi_comm_cols, l_col, p_col, l_col,
      p_col_out, &npc_0, &Port_cols);
  else
    __elpa1_compute_real_MOD_merge_systems_double(&obj, &na, &nm, d, &e, q, &ldq, &nqoff, &nblk, &na, &mpi_comm_rows,
      &mpi_comm_cols, l_col, p_col, l_col, p_col_out, &npc_0, &Port_cols, &useGPU, &wantDebug, &success, &max_threads);
  Port_call_stop();
  printf("merge_systems na=%d nm=%d success=%d\n", na, nm, success);
  Port_d("d", d, na);
  Port_show("q", q, ldq*na);
}

/* The bisection of ELPA1, which the version of 2018 keeps for a DLAED4 that fails: every eigenvalue of an ordinary
 * problem, an exact solution, and components that are zero, which leave the bisection next to a pole. */
static void Port_case_secular(void)
{
  static double d[][5] = {{-1.5, 0.25, 0.5, 2.0, 7.0}, {-1.0, 1.0}, {0.0, 0x1p-500}};
  static double z[][5] = {{0.5, -0.25, 0.625, 1.0, 0.125}, {1.0, 0.0}, {0.0, 0.0}};
  static double rho[] = {0.7, 0.5, 1.0};
  static int n[] = {5, 2, 2};
  int Port_s, Port_k, i;
  double delta[5], dlam;
  for (Port_s=0; Port_s<3; Port_s++)
    for (i=1; i<=n[Port_s]; i++) {
      for (Port_k=0; Port_k<5; Port_k++) delta[Port_k] = -7.0 - Port_k;
      dlam = -7.0;
      if (Port_get("version", 2018)==1)
        __elpa1_MOD_solve_secular_equation(n+Port_s, &i, d[Port_s], z[Port_s], delta, rho+Port_s, &dlam);
      else
        __elpa1_compute_real_MOD_solve_secular_equation_double(&obj, n+Port_s, &i, d[Port_s], z[Port_s], delta, rho+Port_s,
          &dlam);
      printf("solve_secular_equation n=%d i=%d dlam=%a\n", n[Port_s], i, dlam);
      Port_d("delta", delta, 5);
    }
}

/* The three LAPACK solvers of ELPA1, of which only the first has a caller. */
static void Port_case_single(void)
{
  Port_procedure *Port_routine[] = {__elpa1_MOD_solve_tridi_single_dsteqr, __elpa1_MOD_solve_tridi_single_dstedc,
                                    __elpa1_MOD_solve_tridi_single_dstegr};
  double *d, *e, *q;
  na = Port_get("na", 9);
  ldq = na + 2;
  Port_tridiagonal_matrix(&d, &e);
  q = Port_array(ldq*na);
  Port_call_start();
  Port_routine[Port_get("routine", 0)](&na, d, e, q, &ldq);
  Port_call_stop();
  printf("solve_tridi_single %d nlen=%d\n", Port_get("routine", 0), na);
  Port_d("d", d, na);
  Port_show("q", q, ldq*na);
}

/* ---- the drivers --------------------------------------------------------------- */

static void Port_show_evp(double *a, double *ev, int Port_values, double *q)
{
  Port_show("a", a, lda*matrixCols);
  Port_d("ev", ev, Port_values);
  if (q!=NULL) Port_show("q", q, ldq*matrixCols);
}

static void Port_case_two_stage(void)
{
  double *a, *ev, *q;
  int Port_n;
  Port_two_stage_arguments();
  a = Port_distributed(Port_symmetric, na, na, nblk, lda, matrixCols);
  ev = malloc(sizeof(double)*(na + 1));
  for (Port_n=0; Port_n<=na; Port_n++) ev[Port_n] = -7.0 - Port_n;
  q = Port_get("vectors", 1) ? Port_array(ldq*matrixCols) : NULL;   /* q is an OPTIONAL argument */
  Port_call_start();
  (Port_parts==1 ? elpa_solve_evp_real_2stage_double_impl_ : elpa_solve_evp_complex_2stage_double_impl_)(
    &na, &nev, a, &lda, ev, q, &ldq, &nblk, &matrixCols, &mpi_comm_rows, &mpi_comm_cols, &communicator);
  Port_call_stop();
  printf("elpa_solve_evp na=%d nev=%d nblk=%d lda=%d ldq=%d\n", na, nev, nblk, lda, ldq);
  Port_show_evp(a, ev, na + 1, q);
}

static void Port_case_one_stage(void)
{
  double *a, *ev, *q;
  Port_two_stage_arguments();
  a = Port_distributed(Port_symmetric, na, na, nblk, lda, matrixCols);
  ev = Port_array(na);
  q = Port_array(ldq*matrixCols);
  __elpa1_MOD_elpa_print_times = Port_get("times", 1);
  Port_call_start();
  (Port_parts==1 ? solve_evp_real_ : solve_evp_complex_)(&na, &nev, a, &lda, ev, q, &ldq, &nblk, &mpi_comm_rows,
                                                         &mpi_comm_cols);
  Port_call_stop();
  printf("solve_evp na=%d nev=%d nblk=%d times %a %a %a\n", na, nev, nblk, __elpa1_MOD_time_evp_fwd,
         __elpa1_MOD_time_evp_solve, __elpa1_MOD_time_evp_back);
  Port_show_evp(a, ev, na, q);
}

/* ---- elpa_utilities and elpa2_workload -------------------------------------------- */

static void Port_case_utilities(void)
{
  static char Port_function[] = "trans_ev", Port_variable[] = "tmp1", Port_message[] = "no memory", Port_file[] = "elpa2.F90";
  Port_procedure *Port_checks[] = {__elpa_utilities_MOD_check_alloc_cuda_f, __elpa_utilities_MOD_check_dealloc_cuda_f,
                                   __elpa_utilities_MOD_check_memcpy_cuda_f};
  int Port_routine = Port_get("routine", 0), Port_state = Port_get("state", 0);
  Port_call_start();
  if (Port_routine==0)
    __elpa_utilities_MOD_check_alloc(Port_function, Port_variable, &Port_state, Port_message, strlen(Port_function),
                                     strlen(Port_variable), strlen(Port_message));
  else Port_checks[Port_routine-1](Port_file, &Port_argc, &Port_state, strlen(Port_file));
  Port_call_stop();
  printf("returned from %d with %d\n", Port_routine, Port_state);
}

static void Port_case_workload(void)
{
  static const int Port_sizes[][2] = {{0, 4}, {-3, 2}, {1, 1}, {7, 4}, {16, 4}, {33, 2}, {100, 16}};
  int Port_s, nprocs, nblocks_total, Port_limits[9], idx, my_proc, Port_num_procs = 3, iflag, Port_found[3];
  for (Port_s=0; Port_s<(int)(sizeof(Port_sizes)/sizeof(Port_sizes[0])); Port_s++)
    for (nprocs=1; nprocs<=8; nprocs++) {
      na = Port_sizes[Port_s][0];
      nbw = Port_sizes[Port_s][1];
      printf("workload na=%d nb=%d nprocs=%d\n", na, nbw, nprocs);
      __elpa2_workload_MOD_determine_workload(&obj, &na, &nbw, &nprocs, Port_limits);
      Port_i("limits", Port_limits, nprocs + 1);
      nblocks_total = (na-1)/nbw + 1;
      __elpa2_workload_MOD_divide_band(&obj, &nblocks_total, &nprocs, Port_limits);
      Port_i("block_limits", Port_limits, nprocs + 1);
    }
  Port_i("which_qr_decomposition", &__elpa2_compute_real_MOD_which_qr_decomposition, 1);
  /* The index function of ELPA1; its answer for iflag=0 has no caller. */
  nblk = 2;
  for (idx=1; idx<=13; idx++)
    for (my_proc=0; my_proc<Port_num_procs; my_proc++) {
      for (iflag=-1; iflag<=1; iflag++)
        Port_found[iflag+1] = __elpa1_MOD_local_index(&idx, &my_proc, &Port_num_procs, &nblk, &iflag);
      Port_i("local_index", Port_found, 3);
    }
}

#ifdef PORT_ELPA_LOCAL
/* The same driver calls through the Fortran and Rust module declarations. */
int Port_elpa_allocate(void **, intptr_t, intptr_t);
void Port_elpa_release(void *);
int Port_elpa_precision(int, int64_t *, int);

static void Port_case_precision(int64_t *words, int capacity)
{
  if (Port_elpa_precision(-1, words, capacity) || Port_elpa_precision(4, words, capacity)) {
    fprintf(stderr, "Unexpected precision profile accepted\n");
    exit(2);
  }
  for (int profile=0; profile<4; profile++) {
    int n = Port_elpa_precision(profile, words, capacity);
    if (n<=0 || n>capacity) {
      fprintf(stderr, "Invalid ELPA precision profile %d length %d\n", profile, n);
      exit(2);
    }
    printf("precision profile=%d[%d]", profile, n);
    for (int i=0; i<n; i++) printf(" %0*" PRIX64, 2*(int)sizeof(words[i]), (uint64_t)words[i]);
    putchar('\n');
  }
}

static void Port_case_bindings(void)
{
  /* elpa-local supplies the same case table to the driver and the record check. */
  static const struct { intptr_t alignment, bytes; int error; } cases[] = {PORT_ELPA_ALLOCATIONS};
  for (int i=0; i<PORT_RUNS(cases); i++) {
    int sentinel;
    void *block = &sentinel;
    Port_call_start();
    Port_refuse = cases[i].error==ENOMEM;
    int error = Port_elpa_allocate(&block, cases[i].alignment, cases[i].bytes);
    Port_call_stop();
    if (Port_allocations!=1 || Port_seen_alignment!=(size_t)cases[i].alignment ||
        Port_seen_size!=(size_t)cases[i].bytes || error!=cases[i].error) {
      fprintf(stderr, "aligned_mem case %d got %d calls, alignment=%zu bytes=%zu error=%d\n",
              i, Port_allocations, Port_seen_alignment, Port_seen_size, error);
      exit(2);
    }
    if (error ? block!=&sentinel : block==&sentinel || (!block && cases[i].bytes) ||
                                   (uintptr_t)block%Port_seen_alignment) {
      fprintf(stderr, "Invalid aligned_mem pointer in case %d\n", i);
      exit(2);
    }
    if (i==0) Port_case_precision(block, cases[i].bytes/sizeof(int64_t));
    printf("aligned_mem alignment=%zu bytes=%zu error=%d allocated=%d\n",
           Port_seen_alignment, Port_seen_size, error, !error && block!=NULL);
    if (!error) {
      Port_pending_free = &block;
      Port_elpa_release(block);
      if (Port_pending_free) {
        fprintf(stderr, "aligned_mem did not call free in case %d\n", i);
        exit(2);
      }
    }
  }
}

/* These calls need no running MPI communicator. */
int main(void)
{
  Port_case_bindings();
  Port_case_map_global();
  Port_parts = 1;
  Port_kernels(2);
  Port_parts = 2;
  Port_kernels(1);
  Port_kernels(2);
  Port_kernels(3);
  puts("END Port_elpa_local");
  return 0;
}
#else
static void Port_case_kernels(void)
{
  Port_kernels(Port_get("vectors", 2));
}

int main(int argc, char **argv)
{
  static const struct { const char *Port_name; void (*Port_run)(void); } Port_cases[] = {
    {"bandred", Port_case_bandred}, {"band-to-full", Port_case_band_to_full}, {"tridiag-band", Port_case_tridiag_band},
    {"tridi-to-band", Port_case_tridi_to_band}, {"redist-band", Port_case_redist_band}, {"hh-trafo", Port_case_hh_trafo},
    {"kernels", Port_case_kernels}, {"band-band", Port_case_band_band}, {"wy", Port_case_wy},
    {"solve-tridi", Port_case_solve_tridi}, {"merge-systems", Port_case_merge_systems}, {"secular", Port_case_secular},
    {"single", Port_case_single}, {"two-stage", Port_case_two_stage}, {"one-stage", Port_case_one_stage},
    {"utilities", Port_case_utilities}, {"workload", Port_case_workload}
  };
  int Port_k;
  Port_argc = argc;
  Port_argv = argv;
  Port_parts = Port_get("parts", 1);
  Port_lapack = Port_get("lapack", 0);
  useGPU = Port_get("gpu", 0);
  useQR = Port_get("qr", 0);
  wantDebug = Port_get("debug", 0);
  Port_zero = getenv("PORT_ELPA_ZERO")!=NULL;
  Port_start(&argc, &argv);
  atexit(Port_call_end);
  for (Port_k=0; Port_k<(int)(sizeof(Port_cases)/sizeof(Port_cases[0])); Port_k++)
    if (argc>1 && !strcmp(argv[1], Port_cases[Port_k].Port_name)) break;
  if (Port_k==(int)(sizeof(Port_cases)/sizeof(Port_cases[0]))) {
    fprintf(stderr, "Port_elpa_units: no such case\n");
    MPI_Abort(MPI_COMM_WORLD, 2);
  }
  Port_cases[Port_k].Port_run();
  fflush(stdout);
  MPI_Finalize();
  return 0;
}
#endif
