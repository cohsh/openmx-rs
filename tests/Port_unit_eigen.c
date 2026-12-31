/* Units that solve an eigenvalue problem: Eigen_lapack.c, Eigen_lapack2.c,
 * Eigen_lapack3.c, EigenBand_lapack.c, Eigen_PReHH.c, Eigen_PHH.c and the
 * wrappers of the LAPACK routines for a tridiagonal matrix. The cases of
 * lapack_dstedc3.c, lapack_dstegr3.c and lapack_dstevx3.c are "tridiagonal"
 * and "tridiagonal-invalid" of Port_unit_harness.c. */
#include "Port_unit_cases.h"

/* Declared by no header of the reference version. */
void Eigen_lapack_d(double **a, double *ko, int n, int EVmax);

/* Private functions that nothing calls. PRIVATE in tools/unit_cases.py lists
 * these names. */
void Port_Eigen_lapack_Eigen_lapack_r(double **a, double *ko, int n0, int EVmax);
void Port_Eigen_lapack_Eigen_HHQR(double **ac, double *ko, int n, int EVmax);
void Port_Eigen_lapack2_Eigen_HH2(double *ac, int csize, double *ko, int n, int EVmax);
int Port_Eigen_lapack2_Eigen_lapack_d2(double *a, int csize, double *ko, int n0, int EVmax);
void Port_EigenBand_lapack_Eigen_zheev(dcomplex **A, double *W, int N0);
void Port_Eigen_PReHH_Eigen_Original_PReHH(MPI_Comm MPI_Current_Comm_WD, double **ac, double *ko, int n, int EVmax,
                                           int bcast_flag);
void Port_Eigen_PReHH_call_dsytrd(MPI_Comm MPI_Current_Comm_WD, int numprocs, int myid, int n, double **ac,
                                  double **ad, double *uu, double *p, double *q, double *b1,
                                  MPI_Request *request_send, MPI_Request *request_recv, MPI_Status *stat_send);
void Port_Eigen_PHH_Eigen_Original_PHH(MPI_Comm MPI_Current_Comm_WD, dcomplex **ac, double *ko, int n, int EVmax,
                                       int bcast_flag);

/* ---- matrices -------------------------------------------------------- */

/* The kind of a matrix tells the pairs of rows with an element between them:
 *   dense     all
 *   diagonal  none
 *   chain     neighbours
 *   gap       all except neighbours
 *   halves    rows of the same half
 *   twins     the same, with equal halves
 *   tiny      all, in a matrix of 1e-12 times the size. The absolute tolerance
 *             of the originals leaves its eigenvalues too inaccurate for the
 *             inverse iteration of the reference LAPACK, which then reports
 *             vectors that did not converge (INFO>0)
 *   nan       all, but the first element beside the diagonal is a NaN
 * The other kinds are the matrices of Port_rows, for one order each:
 *   shifted   three equal eigenvalues beside another one
 *   uniform   equal eigenvalues only
 *   turn      a pair of complex eigenvalues
 *   pivot     an elimination that meets a pivot of zero */
enum { PORT_DENSE, PORT_DIAGONAL, PORT_CHAIN, PORT_GAP, PORT_HALVES, PORT_TWINS, PORT_TINY, PORT_NAN,
       PORT_SHIFTED, PORT_UNIFORM, PORT_TURN, PORT_PIVOT };
static const char *const Port_kinds[] = {
  "dense", "diagonal", "chain", "gap", "halves", "twins", "tiny", "nan", "shifted", "uniform", "turn", "pivot"
};
static const double Port_rows[][16] = {
  {1.25, 1.0, 1.0, 1.0,  1.0, 1.25, 1.0, 1.0,  1.0, 1.0, 1.25, 1.0,  1.0, 1.0, 1.0, 1.25},
  {2.0, 0.0, 0.0,  0.0, 2.0, 0.0,  0.0, 0.0, 2.0},
  {0.0, 1.0,  -1.0, 0.0},
  {0.0, 0x1p24, 0.0,  0x1p24, 0.0, 1.0,  0.0, 1.0, -0x1p24}
};

/* Element (Port_row, Port_col), both from 1, of a symmetric (Port_parts 1) or
 * Hermitian (Port_parts 2) matrix of order n with separate eigenvalues. */
static dcomplex Port_element(int Port_kind, int Port_parts, int n, int Port_row, int Port_col)
{
  int Port_low = Port_row<Port_col ? Port_row : Port_col, Port_apart = abs(Port_row - Port_col);
  int Port_seed = 7*Port_low + 11*Port_apart, Port_coupled = 1;
  double Port_size = Port_kind==PORT_TINY ? 1.0e-12 : 1.0;
  dcomplex Port_v = {0.0, 0.0};
  if (Port_kind>=PORT_SHIFTED) {
    Port_v.r = Port_rows[Port_kind-PORT_SHIFTED][(Port_row-1)*n + Port_col-1];
    return Port_v;
  }
  if (Port_kind==PORT_TWINS && Port_low>n/2)
    return Port_element(Port_kind, Port_parts, n, Port_row - n/2, Port_col - n/2);
  if (Port_apart==0) {
    Port_v.r = Port_size*(1.5*Port_row + 0.25*Port_value(Port_row));
    return Port_v;
  }
  if (Port_kind==PORT_DIAGONAL) Port_coupled = 0;
  if (Port_kind==PORT_CHAIN) Port_coupled = Port_apart==1;
  if (Port_kind==PORT_GAP) Port_coupled = Port_apart>1;
  if (Port_kind==PORT_HALVES || Port_kind==PORT_TWINS) Port_coupled = (Port_row<=n/2)==(Port_col<=n/2);
  /* The Hermitian reductions divide by the element between the last two rows. */
  if (Port_parts==2 && Port_low==n-1) Port_coupled = 1;
  if (!Port_coupled) return Port_v;
  Port_v.r = Port_kind==PORT_NAN && Port_low+Port_apart==2 ? NAN : 0.4*Port_size*Port_value(Port_seed);
  /* The first three elements of a chain are real, so that these reductions leave out the first steps. */
  if (Port_parts==2 && !(Port_kind==PORT_CHAIN && Port_low<4))
    Port_v.i = (Port_row<Port_col ? 0.4 : -0.4)*Port_size*Port_value(Port_seed + 41);
  return Port_v;
}

static double *Port_unwritten(int Port_n)
{
  double *Port_v = malloc(sizeof(double)*Port_n);
  Port_fill(Port_v, Port_n);
  return Port_v;
}

/* A matrix of order n behind row pointers, with cells 0 to n+1 in both
 * directions as the callers of the originals allocate it. The rows of a
 * complex matrix are reached through both lists of pointers. */
typedef struct { int Port_parts, n; double **Port_real; dcomplex **Port_complex; } Port_matrix;

static Port_matrix Port_new_matrix(int Port_parts, int n)
{
  Port_matrix a = {Port_parts, n, malloc(sizeof(double *)*(n+2)), malloc(sizeof(dcomplex *)*(n+2))};
  int Port_row;
  for (Port_row=0; Port_row<n+2; Port_row++) {
    a.Port_real[Port_row] = Port_unwritten(Port_parts*(n+2));
    a.Port_complex[Port_row] = (dcomplex *)a.Port_real[Port_row];
  }
  return a;
}

static void Port_set_matrix(Port_matrix a, int Port_kind)
{
  int Port_row, Port_col;
  for (Port_row=1; Port_row<=a.n; Port_row++)
    for (Port_col=1; Port_col<=a.n; Port_col++) {
      dcomplex Port_v = Port_element(Port_kind, a.Port_parts, a.n, Port_row, Port_col);
      if (a.Port_parts==2) a.Port_complex[Port_row][Port_col] = Port_v;
      else a.Port_real[Port_row][Port_col] = Port_v.r;
    }
}

/* IEEE 754 leaves the sign of a NaN open. */
static void Port_unsigned_nan(double *Port_v, int Port_n)
{
  while (--Port_n >= 0) if (isnan(Port_v[Port_n])) Port_v[Port_n] = fabs(Port_v[Port_n]);
}

/* Print and free. */
static void Port_end_vector(const char *Port_label, double *Port_v, int Port_n)
{
  Port_unsigned_nan(Port_v, Port_n);
  Port_d(Port_label, Port_v, Port_n);
  free(Port_v);
}

static void Port_end_matrix(const char *Port_label, Port_matrix a)
{
  int Port_row;
  for (Port_row=0; Port_row<a.n+2; Port_row++) {
    Port_unsigned_nan(a.Port_real[Port_row], a.Port_parts*(a.n+2));
    if (a.Port_parts==2) Port_z(Port_label, a.Port_complex[Port_row], a.n+2);
    else Port_d(Port_label, a.Port_real[Port_row], a.n+2);
    free(a.Port_real[Port_row]);
  }
  free(a.Port_real);
  free(a.Port_complex);
}

/* ---- Eigen_lapack*.c, EigenBand_lapack.c, Eigen_PReHH.c, Eigen_PHH.c ---- */

/* The first four take a real matrix without row pointers, and the last four a
 * complex one. */
enum { PORT_LAPACK2, PORT_HH2, PORT_LAPACK_D2, PORT_LAPACK3, PORT_LAPACK, PORT_LAPACK_D, PORT_LAPACK_R, PORT_HHQR,
       PORT_PREHH, PORT_ORIGINAL_PREHH, PORT_BAND, PORT_ZHEEV, PORT_PHH, PORT_ORIGINAL_PHH };
static const char *const Port_units[] = {
  "Eigen_lapack2", "Eigen_HH2", "Eigen_lapack_d2", "Eigen_lapack3", "Eigen_lapack", "Eigen_lapack_d",
  "Eigen_lapack_r", "Eigen_HHQR", "Eigen_PReHH", "Eigen_Original_PReHH", "EigenBand_lapack", "Eigen_zheev",
  "Eigen_PHH", "Eigen_Original_PHH"
};

/* One call. Port_extra is csize of the three routines of Eigen_lapack2.c,
 * ev_flag of EigenBand_lapack, and bcast_flag of the routines of Eigen_PReHH.c
 * and Eigen_PHH.c. By the last two members, Eigen_PReHH and Eigen_PHH choose
 * between ELPA1 and the Householder method. */
typedef struct {
  int n, EVmax, Port_kind, dste_flag, Port_extra, scf_eigen_lib_flag, rediagonalize_flag_overlap_matrix_ELPA1;
} Port_run;

/* dste_flag of a run that stands for three: dstegr (0), dstedc (1), dstevx (2). */
#define PORT_EACH (-1)

/* Eigen_lapack3 takes element (i,j) at (i-1)*n+j-1 and the others at
 * i*csize+j. All return component j+1 of vector i+1 at i*n+j. */
static void Port_solve_flat(int Port_unit, const Port_run *Port_call, double *ko)
{
  int n = Port_call->n, EVmax = Port_call->EVmax, csize = Port_call->Port_extra, i, j;
  int Port_cells = (Port_unit==PORT_LAPACK3 ? n*n : (n+1)*csize) + 2;
  double *a = Port_unwritten(Port_cells);
  for (i=1; i<=n; i++)
    for (j=1; j<=n; j++)
      a[Port_unit==PORT_LAPACK3 ? (i-1)*n+j-1 : i*csize+j] = Port_element(Port_call->Port_kind, 1, n, i, j).r;
  switch (Port_unit) {
    case PORT_LAPACK2: Eigen_lapack2(a, csize, ko, n, EVmax); break;
    case PORT_HH2: Port_Eigen_lapack2_Eigen_HH2(a, csize, ko, n, EVmax); break;
    case PORT_LAPACK_D2:
      printf(" INFO %d\n", Port_Eigen_lapack2_Eigen_lapack_d2(a, csize, ko, n, EVmax));
      break;
    case PORT_LAPACK3: Eigen_lapack3(a, ko, n, EVmax); break;
  }
  Port_end_vector(" a", a, Port_cells);
}

static void Port_solve_rows(int Port_unit, const Port_run *Port_call, double *ko)
{
  int n = Port_call->n, EVmax = Port_call->EVmax, Port_extra = Port_call->Port_extra;
  Port_matrix a = Port_new_matrix(Port_unit<PORT_BAND ? 1 : 2, n);
  Port_set_matrix(a, Port_call->Port_kind);
  switch (Port_unit) {
    case PORT_LAPACK: Eigen_lapack(a.Port_real, ko, n, EVmax); break;
    case PORT_LAPACK_D: Eigen_lapack_d(a.Port_real, ko, n, EVmax); break;
    case PORT_LAPACK_R: Port_Eigen_lapack_Eigen_lapack_r(a.Port_real, ko, n, EVmax); break;
    case PORT_HHQR:
      /* It prints its times and copies two elements beside its tridiagonal matrix that it never sets. */
      Port_ticks = Port_clean_memory = 1;
      Port_Eigen_lapack_Eigen_HHQR(a.Port_real, ko, n, EVmax);
      Port_ticks = Port_clean_memory = 0;
      break;
    case PORT_PREHH: Eigen_PReHH(MPI_COMM_WORLD, a.Port_real, ko, n, EVmax, Port_extra); break;
    case PORT_ORIGINAL_PREHH:
      Port_Eigen_PReHH_Eigen_Original_PReHH(MPI_COMM_WORLD, a.Port_real, ko, n, EVmax, Port_extra);
      break;
    case PORT_BAND: EigenBand_lapack(a.Port_complex, ko, n, EVmax, Port_extra); break;
    case PORT_ZHEEV: Port_EigenBand_lapack_Eigen_zheev(a.Port_complex, ko, n); break;
    case PORT_PHH: Eigen_PHH(MPI_COMM_WORLD, a.Port_complex, ko, n, EVmax, Port_extra); break;
    case PORT_ORIGINAL_PHH:
      Port_Eigen_PHH_Eigen_Original_PHH(MPI_COMM_WORLD, a.Port_complex, ko, n, EVmax, Port_extra);
      break;
  }
  Port_end_matrix(" a", a);
}

static void Port_solve(int Port_unit, const Port_run *Port_call, int Port_dste)
{
  int n = Port_call->n;
  double *ko = Port_unwritten(n+2);
  dste_flag = Port_dste;
  scf_eigen_lib_flag = Port_call->scf_eigen_lib_flag;
  rediagonalize_flag_overlap_matrix_ELPA1 = Port_call->rediagonalize_flag_overlap_matrix_ELPA1;
  printf("%s n=%d EVmax=%d %s dste_flag=%d extra=%d library=%d,%d\n", Port_units[Port_unit], n,
         Port_call->EVmax, Port_kinds[Port_call->Port_kind], dste_flag, Port_call->Port_extra,
         scf_eigen_lib_flag, rediagonalize_flag_overlap_matrix_ELPA1);
  if (Port_unit<=PORT_LAPACK3) Port_solve_flat(Port_unit, Port_call, ko);
  else Port_solve_rows(Port_unit, Port_call, ko);
  Port_end_vector(" ko", ko, n+2);
}

static void Port_case_runs(int Port_unit, const Port_run *Port_call, int Port_count)
{
  int Port_dste;
  for ( ; Port_count>0; Port_count--, Port_call++)
    if (Port_call->dste_flag != PORT_EACH) Port_solve(Port_unit, Port_call, Port_call->dste_flag);
    else for (Port_dste=0; Port_dste<=2; Port_dste++) Port_solve(Port_unit, Port_call, Port_dste);
}

/* Eigen_lapack tests rows 1, 21, 41, ... of its result. If they are not
 * orthonormal it goes on to the next solver, up to three times, and the next
 * call starts with the solver of the last one: the order of the runs matters. */
static const Port_run Port_lapack_runs[] = {
  /* dsyevx. */
  {1, 1, PORT_DENSE, 2}, {2, 2, PORT_DENSE, 2}, {3, 3, PORT_DENSE, 2}, {45, 45, PORT_DENSE, 2},
  /* The columns behind EVmax are not of a vector, and each solver fails. */
  {8, 5, PORT_DENSE, 2},
  /* dsyevx fails. The Householder method gets all vectors of the tridiagonal
   * matrix from dstegr and passes, and it serves the next calls. */
  {8, 5, PORT_DENSE, 0},
  {1, 1, PORT_DENSE, PORT_EACH}, {2, 2, PORT_DENSE, PORT_EACH}, {3, 3, PORT_DENSE, PORT_EACH},
  {5, 5, PORT_DENSE, PORT_EACH}, {6, 6, PORT_DENSE, PORT_EACH}, {7, 7, PORT_DENSE, PORT_EACH},
  {8, 8, PORT_DENSE, PORT_EACH}, {12, 12, PORT_DIAGONAL, PORT_EACH}, {13, 13, PORT_CHAIN, PORT_EACH},
  {14, 14, PORT_GAP, PORT_EACH}, {24, 24, PORT_HALVES, PORT_EACH}, {45, 45, PORT_DENSE, 2},
  {24, 9, PORT_DENSE, 1},
  /* It fails for row 21, and so do dsyevd and dsyevx. */
  {45, 30, PORT_DENSE, 0},
  /* It fails without a solver of the tridiagonal matrix, and dsyevd passes. */
  {8, 8, PORT_DENSE, 3}, {5, 5, PORT_DENSE, 2}
};

static const Port_run Port_lapack_d_runs[] = {{1, 1}, {3, 2}, {24, 24, PORT_HALVES}, {24, 7}};
static const Port_run Port_lapack2_runs[] = {
  {1, 1, PORT_DENSE, 0, 2}, {2, 2, PORT_DENSE, 0, 4}, {3, 1, PORT_DENSE, 0, 4}, {24, 24, PORT_HALVES, 0, 27},
  {24, 9, PORT_DENSE, 0, 25}, {6, 6, PORT_TINY, 0, 8}
};
static const Port_run Port_lapack3_runs[] = {
  {1, 1}, {2, 2}, {3, 2}, {24, 24, PORT_HALVES}, {24, 9}, {6, 6, PORT_TINY}
};

/* The private functions. dsyevr needs 10 rows for the workspace that Eigen_lapack_r gives it. */
static const Port_run Port_lapack_r_runs[] = {{10, 10}, {24, 24, PORT_HALVES}, {24, 9}};
static const Port_run Port_hhqr_runs[] = {
  {1, 1}, {2, 2}, {3, 3}, {5, 5}, {9, 9}, {6, 6, PORT_GAP}, {6, 6, PORT_DIAGONAL}, {6, 6, PORT_TWINS},
  {8, 8, PORT_TWINS}, {4, 4, PORT_SHIFTED}, {3, 3, PORT_UNIFORM}, {2, 2, PORT_TURN}, {3, 3, PORT_PIVOT}
};
static const Port_run Port_hh2_runs[] = {
  {1, 1, PORT_DENSE, PORT_EACH, 2}, {2, 2, PORT_DENSE, PORT_EACH, 4}, {3, 3, PORT_DENSE, PORT_EACH, 4},
  {5, 5, PORT_DENSE, PORT_EACH, 9}, {6, 6, PORT_DENSE, PORT_EACH, 7}, {7, 7, PORT_DENSE, PORT_EACH, 8},
  {8, 8, PORT_DENSE, PORT_EACH, 9}, {12, 12, PORT_DIAGONAL, PORT_EACH, 13}, {13, 13, PORT_CHAIN, PORT_EACH, 14},
  {14, 14, PORT_GAP, PORT_EACH, 15}, {24, 24, PORT_HALVES, PORT_EACH, 27}, {24, 9, PORT_DENSE, PORT_EACH, 25}
};
static const Port_run Port_lapack_d2_runs[] = {
  {1, 1, PORT_DENSE, 0, 2}, {3, 2, PORT_DENSE, 0, 4}, {24, 24, PORT_HALVES, 0, 27}, {24, 9, PORT_DENSE, 0, 25}
};
static const Port_run Port_zheev_runs[] = {{1, 1}, {2, 2}, {3, 3}, {12, 12, PORT_CHAIN}, {24, 24, PORT_HALVES}};

/* A value of EVmax or n that LAPACK refuses, or for Eigen_lapack_r the workspace of a small matrix. */
static const struct { int Port_unit; Port_run Port_call; } Port_refused_runs[] = {
  {PORT_LAPACK, {3, 0}}, {PORT_LAPACK_D, {0, 0}}, {PORT_LAPACK2, {3, 0, PORT_DENSE, 0, 4}}, {PORT_LAPACK3, {3, 0}},
  {PORT_LAPACK_R, {3, 3}}, {PORT_LAPACK_D2, {0, 0, PORT_DENSE, 0, 2}}, {PORT_ZHEEV, {0, 0}}
};

/* zheevx, and for the tiny matrices the Householder method after it. That
 * method then starts from the matrix, or for ev_flag=1 from the vectors that
 * zheevx left in its place. */
static const Port_run Port_band_runs[] = {
  {1, 1, PORT_DENSE, 2, 1}, {2, 2, PORT_DENSE, 2, 1}, {2, 1, PORT_DENSE, 2, 0}, {3, 2, PORT_DENSE, 2, 1},
  {12, 12, PORT_DIAGONAL, 2, 0}, {24, 24, PORT_HALVES, 2, 1}, {24, 10, PORT_DENSE, 2, 1},
  {9, 9, PORT_TINY, PORT_EACH, 0}, {9, 9, PORT_TINY, PORT_EACH, 1}, {9, 9, PORT_TINY, 3, 1},
  {3, 3, PORT_TINY, 0, 1}, {4, 4, PORT_TINY, 2, 1}, {11, 6, PORT_TINY, 2, 1}, {24, 24, PORT_TINY, 1, 1}
};

/* zheevx refuses MaxN=0, and the Householder method finds the eigenvalues.
 * dstevx refuses it too and ends the process in the last run. */
static const Port_run Port_band_refused_runs[] = {
  {1, 0, PORT_DENSE, 0}, {2, 0, PORT_DENSE, 1}, {3, 0, PORT_DENSE, 0}, {3, 0, PORT_CHAIN, 0},
  {6, 0, PORT_DENSE, 0}, {7, 0, PORT_DENSE, 1}, {12, 0, PORT_DIAGONAL, 0}, {13, 0, PORT_CHAIN, 1},
  {14, 0, PORT_GAP, 0}, {24, 0, PORT_HALVES, 1}, {3, 0, PORT_DENSE, 2}
};

static const Port_run Port_prehh_runs[] = {
  /* Eigen_lapack. */
  {19, 19, PORT_DENSE, 2, 1, 2, 1},
  /* ELPA1. */
  {20, 20, PORT_DENSE, 2, 1, 0, 1}, {45, 20, PORT_DENSE, 2, 1, 2, 1}, {100, 100, PORT_DENSE, 2, 1, 1, 0},
  {101, 30, PORT_DENSE, 2, 1, 2, 0},
  /* The Householder method. dste_flag=3 selects dsteqr and 4 no solver. */
  {20, 20, PORT_DENSE, PORT_EACH, 1}, {21, 21, PORT_DENSE, 3, 0}, {22, 22, PORT_DENSE, PORT_EACH, 0, 1},
  {23, 23, PORT_DENSE, 3, 1, 2}, {24, 24, PORT_DIAGONAL, PORT_EACH, 1}, {25, 25, PORT_CHAIN, PORT_EACH, 1},
  {26, 26, PORT_GAP, PORT_EACH, 0}, {27, 27, PORT_HALVES, PORT_EACH, 1}, {27, 27, PORT_HALVES, 3, 1},
  {25, 10, PORT_DENSE, 2, 1}, {26, 7, PORT_DENSE, 0, 0}, {27, 6, PORT_DENSE, 1, 1}, {28, 5, PORT_DENSE, 3, 0},
  {20, 0, PORT_DENSE, 2, 1}, {20, 4, PORT_DENSE, 4, 0}, {100, 9, PORT_DENSE, 2, 1}
};

static const Port_run Port_phh_runs[] = {
  /* EigenBand_lapack, which gets n for EVmax. */
  {19, 5, PORT_DENSE, 2, 1, 2},
  /* ELPA1. With fewer vectors than rows, the original copies cells that were never set. */
  {100, 100, PORT_DENSE, 2, 1, 1}, {101, 101, PORT_DENSE, 2, 1, 2},
  /* The Householder method. dste_flag=3 selects no solver. */
  {20, 20, PORT_DENSE, PORT_EACH, 1}, {21, 21, PORT_GAP, PORT_EACH, 0},
  {22, 22, PORT_HALVES, PORT_EACH, 1, 1}, {23, 23, PORT_CHAIN, PORT_EACH, 1},
  {24, 24, PORT_DIAGONAL, PORT_EACH, 0, 2}, {20, 20, PORT_TINY, 0, 1}, {25, 10, PORT_DENSE, 2, 1},
  {26, 7, PORT_DENSE, 0, 0}, {27, 6, PORT_DENSE, 1, 1}, {20, 0, PORT_DENSE, 2, 1}, {20, 20, PORT_DENSE, 3, 0},
  {100, 8, PORT_DENSE, 2, 1}
};

/* The serial Householder methods that Eigen_PReHH.c and Eigen_PHH.c keep beside
 * the distributed ones, for matrices of any order. dste_flag=3 selects dsteqr
 * for the real one and no solver for the complex one, and 4 selects none. */
static const Port_run Port_original_runs[] = {
  {1, 1, PORT_DENSE, PORT_EACH}, {2, 2, PORT_DENSE, PORT_EACH, 1}, {3, 3, PORT_DENSE, PORT_EACH},
  {8, 8, PORT_DENSE, PORT_EACH, 1}, {9, 9, PORT_DENSE, 3, 1}, {12, 12, PORT_DIAGONAL, PORT_EACH, 1},
  {13, 13, PORT_CHAIN, PORT_EACH, 1}, {14, 14, PORT_GAP, PORT_EACH}, {24, 24, PORT_HALVES, PORT_EACH, 1},
  {24, 9, PORT_DENSE, PORT_EACH, 1}, {24, 9, PORT_DENSE, 3}, {6, 0, PORT_DENSE, 1, 1}, {6, 6, PORT_DENSE, 4, 1}
};

/* The reduction by LAPACK that Eigen_PReHH.c calls in a comment only. It uses
 * none of uu and the MPI arguments. */
static void Port_case_dsytrd(void)
{
  static const int Port_orders[] = {1, 2, 3, 8, 24, 40};
  static const int Port_each_kind[] = {PORT_DENSE, PORT_DIAGONAL, PORT_CHAIN, PORT_GAP, PORT_HALVES};
  int Port_k, Port_j;
  for (Port_k=0; Port_k<PORT_RUNS(Port_orders); Port_k++)
    for (Port_j=0; Port_j<PORT_RUNS(Port_each_kind); Port_j++) {
      int n = Port_orders[Port_k], Port_kind = Port_each_kind[Port_j];
      Port_matrix Port_given = Port_new_matrix(1, n), Port_made = Port_new_matrix(1, n);
      double *p = Port_unwritten(n+2), *q = Port_unwritten(n+2), *b1 = Port_unwritten(n+2);
      Port_set_matrix(Port_given, Port_kind);
      printf("call_dsytrd n=%d %s\n", n, Port_kinds[Port_kind]);
      Port_Eigen_PReHH_call_dsytrd(MPI_COMM_WORLD, 1, 0, n, Port_given.Port_real, Port_made.Port_real, NULL, p, q,
                                   b1, NULL, NULL, NULL);
      Port_end_matrix(" ac", Port_given);
      Port_end_matrix(" ad", Port_made);
      Port_end_vector(" p", p, n+2);
      Port_end_vector(" q", q, n+2);
      Port_end_vector(" b1", b1, n+2);
    }
}

/* ---- lapack_dst*.c --------------------------------------------------- */

/* The first five return real vectors. */
enum { PORT_DSTEDC1, PORT_DSTEGR1, PORT_DSTEVX1, PORT_DSTEVX4, PORT_DSTEQR1,
       PORT_DSTEDC2, PORT_DSTEGR2, PORT_DSTEVX2, PORT_DSTEVX5 };
static const char *const Port_wrappers[] = {
  "lapack_dstedc1", "lapack_dstegr1", "lapack_dstevx1", "lapack_dstevx4", "lapack_dsteqr1",
  "lapack_dstedc2", "lapack_dstegr2", "lapack_dstevx2", "lapack_dstevx5"
};

/* IU is EVmax of the wrappers without IL. */
typedef struct { int N, IL, IU, Port_kind; } Port_tridiagonal;
static const Port_tridiagonal Port_tridiagonals[] = {
  {1, 1, 1, PORT_DENSE}, {2, 1, 1, PORT_DENSE}, {2, 2, 2, PORT_DENSE}, {3, 1, 3, PORT_DENSE},
  {7, 1, 7, PORT_GAP}, {12, 3, 9, PORT_HALVES}, {30, 1, 30, PORT_DENSE}, {30, 11, 30, PORT_DENSE},
  {6, 1, 6, PORT_TINY}
};

static void Port_wrapper(int Port_routine, Port_tridiagonal Port_call, int ev_flag)
{
  int N = Port_call.N, IL = Port_call.IL, IU = Port_call.IU, Port_k;
  double *D = Port_unwritten(N+2), *E = Port_unwritten(N+2), *W = Port_unwritten(N+2);
  Port_matrix ev = Port_new_matrix(Port_routine<PORT_DSTEDC2 ? 1 : 2, N);
  for (Port_k=0; Port_k<N; Port_k++) {
    D[Port_k] = Port_element(Port_call.Port_kind, 1, N, Port_k+1, Port_k+1).r;
    if (Port_k<N-1) E[Port_k] = Port_element(Port_call.Port_kind, 1, N, Port_k+1, Port_k+2).r;
  }
  printf("%s N=%d IL=%d IU=%d %s ev_flag=%d\n", Port_wrappers[Port_routine], N, IL, IU,
         Port_kinds[Port_call.Port_kind], ev_flag);
  switch (Port_routine) {
    case PORT_DSTEDC1: lapack_dstedc1(N, D, E, W, ev.Port_real); break;
    case PORT_DSTEGR1: lapack_dstegr1(N, IU, D, E, W, ev.Port_real); break;
    case PORT_DSTEVX1: lapack_dstevx1(N, IU, D, E, W, ev.Port_real); break;
    case PORT_DSTEVX4: lapack_dstevx4(N, IL, IU, D, E, W, ev.Port_real); break;
    case PORT_DSTEQR1: lapack_dsteqr1(N, D, E, W, ev.Port_real); break;
    case PORT_DSTEDC2: lapack_dstedc2(N, D, E, W, ev.Port_complex); break;
    case PORT_DSTEGR2: lapack_dstegr2(N, IU, D, E, W, ev.Port_complex); break;
    case PORT_DSTEVX2: lapack_dstevx2(N, IU, D, E, W, ev.Port_complex, ev_flag); break;
    case PORT_DSTEVX5: lapack_dstevx5(N, IL, IU, D, E, W, ev.Port_complex, ev_flag); break;
  }
  Port_end_vector(" D", D, N+2);
  Port_end_vector(" E", E, N+2);
  Port_end_vector(" W", W, N+2);
  Port_end_matrix(" ev", ev);
}

static void Port_case_wrappers(void)
{
  int Port_routine, Port_k, ev_flag;
  for (Port_routine=0; Port_routine<PORT_RUNS(Port_wrappers); Port_routine++)
    for (Port_k=0; Port_k<PORT_RUNS(Port_tridiagonals); Port_k++)
      /* The last two have ev_flag. For 2, lapack_dstevx2 calculates the vectors and does not return them. */
      for (ev_flag=0; ev_flag<(Port_routine<PORT_DSTEVX2 ? 1 : 3); ev_flag++)
        Port_wrapper(Port_routine, Port_tridiagonals[Port_k], ev_flag);
}

/* dstevx refuses IU=0. The other routines refuse the leading dimension 0 that the wrappers pass for N=0. */
static void Port_case_wrapper_refused(int Port_routine)
{
  static const Port_tridiagonal Port_no_vector = {3, 1, 0, PORT_DENSE}, Port_no_row = {0, 1, 0, PORT_DENSE};
  Port_ends = 1;
  Port_wrapper(Port_routine, strstr(Port_wrappers[Port_routine], "dstevx") ? Port_no_vector : Port_no_row, 1);
}

/* A NaN is never small enough to split the matrix: dsteqr gives up after 30
 * iterations per eigenvalue (INFO>0). */
static void Port_case_unconverged(void)
{
  static const Port_tridiagonal Port_undefined = {3, 1, 3, PORT_NAN};
  Port_wrapper(PORT_DSTEQR1, Port_undefined, 1);
}

/* ---- the cases ------------------------------------------------------- */

/* The lists of runs. The last run of an armed list ends the process. */
#define PORT_LIST(Port_runs) Port_runs, PORT_RUNS(Port_runs)
static const struct {
  const char *Port_name;
  int Port_unit, Port_armed;
  const Port_run *Port_runs;
  int Port_count;
} Port_lists[] = {
  {"eigen-lapack", PORT_LAPACK, 0, PORT_LIST(Port_lapack_runs)},
  {"eigen-lapack-d", PORT_LAPACK_D, 0, PORT_LIST(Port_lapack_d_runs)},
  {"eigen-lapack-r", PORT_LAPACK_R, 0, PORT_LIST(Port_lapack_r_runs)},
  {"eigen-hhqr", PORT_HHQR, 0, PORT_LIST(Port_hhqr_runs)},
  {"eigen-lapack2", PORT_LAPACK2, 0, PORT_LIST(Port_lapack2_runs)},
  {"eigen-hh2", PORT_HH2, 0, PORT_LIST(Port_hh2_runs)},
  {"eigen-lapack-d2", PORT_LAPACK_D2, 0, PORT_LIST(Port_lapack_d2_runs)},
  {"eigen-lapack3", PORT_LAPACK3, 0, PORT_LIST(Port_lapack3_runs)},
  {"eigen-band", PORT_BAND, 0, PORT_LIST(Port_band_runs)},
  {"eigen-band-refused", PORT_BAND, 1, PORT_LIST(Port_band_refused_runs)},
  {"eigen-zheev", PORT_ZHEEV, 0, PORT_LIST(Port_zheev_runs)},
  {"eigen-prehh", PORT_PREHH, 0, PORT_LIST(Port_prehh_runs)},
  {"eigen-phh", PORT_PHH, 0, PORT_LIST(Port_phh_runs)},
  {"eigen-original-prehh", PORT_ORIGINAL_PREHH, 0, PORT_LIST(Port_original_runs)},
  {"eigen-original-phh", PORT_ORIGINAL_PHH, 0, PORT_LIST(Port_original_runs)}
};

int Port_eigen_case(const char *Port_name, int argc, char **argv)
{
  int Port_choice = argc>3 ? atoi(argv[3]) : 0, Port_k;
  for (Port_k=0; Port_k<PORT_RUNS(Port_lists); Port_k++)
    if (!strcmp(Port_name, Port_lists[Port_k].Port_name)) {
      Port_ends = Port_lists[Port_k].Port_armed;
      Port_case_runs(Port_lists[Port_k].Port_unit, Port_lists[Port_k].Port_runs,
                     Port_lists[Port_k].Port_count);
      return 1;
    }
  if (!strcmp(Port_name, "dst-wrappers")) Port_case_wrappers();
  else if (!strcmp(Port_name, "dsteqr-unconverged")) Port_case_unconverged();
  else if (!strcmp(Port_name, "eigen-dsytrd")) Port_case_dsytrd();
  else if (Port_choice<0) return 0;
  else if (!strcmp(Port_name, "eigen-refused") && Port_choice<PORT_RUNS(Port_refused_runs)) {
    Port_ends = 1;
    Port_case_runs(Port_refused_runs[Port_choice].Port_unit, &Port_refused_runs[Port_choice].Port_call, 1);
  }
  else if (!strcmp(Port_name, "dst-refused") && Port_choice<PORT_RUNS(Port_wrappers))
    Port_case_wrapper_refused(Port_choice);
  else return 0;
  return 1;
}
