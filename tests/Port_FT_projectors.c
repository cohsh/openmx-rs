/* Actual FT_ProExpn_VNA / FT_ProductPAO entry comparison. The fixture owns
 * finite radial inputs and observes system/kernel calls without replacing
 * any numerical implementation or initializing private malloc storage. */
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
#include <omp.h>
#include "mpi.h"

enum { Port_GL = 300, Port_K = 302, Port_species = 2, Port_L = 3, Port_M = 2,
       Port_l = 5, Port_mesh = 9, Port_workers = 4, Port_slots = 32 };
extern int SpeciesNum, MSpeciesNum, Num_Procs2, MYID_MPI_COMM_WORLD, level_stdout, Scf_RestartFromFile;
extern int List_YOUSO[60], *Species_Top, *Species_End, *Spe_MaxL_Basis, **Spe_Num_Basis;
extern int *Spe_Num_Mesh_PAO, *Spe_Num_Mesh_VPS;
extern double PAO_Nkmax, *Spe_Atom_Cut1, **Spe_PAO_RV, **Spe_VPS_RV;
extern double ****Spe_PAO_RWF, ****Projector_VNA, ****Spe_VNA_Bessel, *******Spe_ProductRF_Bessel;
extern double GL_Abscissae[Port_K], GL_Weight[Port_K], GL_NormK[Port_K];
extern char filepath[500], filename[500], restart_filename[500];
extern MPI_Comm mpi_comm_level1;
extern void FT_ProExpn_VNA(void), FT_ProductPAO(void);
extern void Gauss_Legendre(int, double *, double *, int *, int *);
extern void *__real_malloc(size_t);
extern void __real_free(void *);
extern FILE *__real_fopen(const char *, const char *);
extern size_t __real_fread(void *, size_t, size_t, FILE *);
extern size_t __real_fwrite(const void *, size_t, size_t, FILE *);
extern int __real_MPI_Bcast(void *, int, MPI_Datatype, int, MPI_Comm);
extern int __real_MPI_Barrier(MPI_Comm);
extern void __real_Spherical_Bessel(double, int, double *, double *);
extern double __real_PhiF(double, double *, double *, int);
extern double __real_RadialF(int, int, int, double);

static int Port_active, Port_operation, Port_worker_count, Port_rank;
static int Port_allocs[Port_workers], Port_frees[Port_workers], Port_bessels[Port_workers], Port_radials[Port_workers];
static void *Port_live[Port_workers][Port_slots];
static int Port_read_open, Port_write_open, Port_reads, Port_writes, Port_bcasts, Port_barriers, Port_phis;
static size_t Port_read_values;
static void Port_check(int Port_ok) { if (!Port_ok) { fprintf(stderr, "FT fixture contract failed\n"); abort(); } }
static uint64_t Port_bits(double Port_x) { uint64_t Port_u; memcpy(&Port_u, &Port_x, 8); return Port_u; }
static double Port_mark(int Port_row, int Port_k) {
  uint64_t Port_u = UINT64_C(0x40b1234567800000) + (uint64_t)Port_row * Port_K + Port_k;
  double Port_x; memcpy(&Port_x, &Port_u, 8); return Port_x;
}
static void *Port_zero(size_t Port_n, size_t Port_size) {
  void *Port_p = calloc(Port_n, Port_size); Port_check(Port_p != NULL); return Port_p;
}

void *__wrap_malloc(size_t Port_size) {
  void *Port_p = __real_malloc(Port_size); Port_check(Port_p != NULL || Port_size == 0);
  if (Port_active && omp_get_level()) {
    int OMPID = omp_get_thread_num(), i;
    Port_check(OMPID < Port_worker_count && omp_get_num_threads() == Port_worker_count);
    for (i = 0; i < Port_slots && Port_live[OMPID][i]; i++) {}
    Port_check(i < Port_slots); Port_live[OMPID][i] = Port_p; Port_allocs[OMPID]++;
  }
  return Port_p;
}
void __wrap_free(void *Port_p) {
  if (Port_active && omp_get_level()) {
    int OMPID = omp_get_thread_num(), i;
    for (i = 0; i < Port_slots && Port_live[OMPID][i] != Port_p; i++) {}
    Port_check(i < Port_slots); Port_live[OMPID][i] = NULL; Port_frees[OMPID]++;
  }
  __real_free(Port_p);
}
void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_p) { __wrap_free(Port_p); }
void __wrap_dtime(double *Port_t) { *Port_t = 0.; }
void __wrap_port_dtime(double *Port_t) { __wrap_dtime(Port_t); }
FILE *__wrap_fopen(const char *Port_path, const char *Port_mode) {
  if (Port_active) { if (Port_mode[0] == 'r') Port_read_open++; else Port_write_open++; }
  return __real_fopen(Port_path, Port_mode);
}
FILE *__wrap_port_fopen(const char *Port_path, const char *Port_mode) { return __wrap_fopen(Port_path, Port_mode); }
size_t __wrap_fread(void *Port_p, size_t Port_size, size_t Port_n, FILE *Port_f) {
  size_t Port_result = __real_fread(Port_p, Port_size, Port_n, Port_f);
  if (Port_active) { Port_check(Port_size == 8 && Port_n == Port_GL); Port_reads++; Port_read_values += Port_result; }
  return Port_result;
}
size_t __wrap_port_fread(void *Port_p, size_t Port_size, size_t Port_n, FILE *Port_f) { return __wrap_fread(Port_p, Port_size, Port_n, Port_f); }
size_t __wrap_fwrite(const void *Port_p, size_t Port_size, size_t Port_n, FILE *Port_f) {
  if (Port_active) { Port_check(Port_size == 8 && Port_n == Port_GL); Port_writes++; }
  return __real_fwrite(Port_p, Port_size, Port_n, Port_f);
}
size_t __wrap_port_fwrite(const void *Port_p, size_t Port_size, size_t Port_n, FILE *Port_f) { return __wrap_fwrite(Port_p, Port_size, Port_n, Port_f); }
int __wrap_MPI_Bcast(void *Port_p, int Port_n, MPI_Datatype Port_type, int Port_root, MPI_Comm Port_comm) {
  if (Port_active) { Port_check(omp_get_level() == 0 && Port_n == Port_GL && Port_type == MPI_DOUBLE); Port_bcasts++; }
  return __real_MPI_Bcast(Port_p, Port_n, Port_type, Port_root, Port_comm);
}
int __wrap_port_MPI_Bcast(void *Port_p, int Port_n, MPI_Datatype Port_type, int Port_root, MPI_Comm Port_comm) { return __wrap_MPI_Bcast(Port_p, Port_n, Port_type, Port_root, Port_comm); }
int __wrap_MPI_Barrier(MPI_Comm Port_comm) {
  if (Port_active) { Port_check(omp_get_level() == 0); Port_barriers++; }
  return __real_MPI_Barrier(Port_comm);
}
int __wrap_port_MPI_Barrier(MPI_Comm Port_comm) { return __wrap_MPI_Barrier(Port_comm); }

void __wrap_Spherical_Bessel(double x, int lmax, double *sb, double *dsb) {
  int OMPID = omp_get_thread_num(), n = Port_bessels[OMPID]++;
  int Port_per_species = ((Port_GL + Port_worker_count - 1 - OMPID) / Port_worker_count) * Port_GL;
  int spe = Species_Top[Port_rank] + n / Port_per_species;
  int kj = OMPID + Port_worker_count * ((n % Port_per_species) / Port_GL), i = n % Port_GL;
  Port_check(Port_active && omp_get_level() && omp_get_num_threads() == Port_worker_count);
  Port_check(spe <= Species_End[Port_rank] && kj < Port_GL);
  double rmin = Spe_VPS_RV[spe][0], rmax = Spe_Atom_Cut1[spe] + .5;
  double r = .50 * ((rmax - rmin) * GL_Abscissae[i] + (rmax + rmin));
  double norm_k = .50 * ((PAO_Nkmax - 10e-7) * GL_Abscissae[kj] + (PAO_Nkmax + 10e-7));
  Port_check(Port_bits(x) == Port_bits(norm_k * r) && x > 0.);
  Port_check(lmax == (Port_operation == 0 ? List_YOUSO[35] : 2 * Spe_MaxL_Basis[spe]));
  __real_Spherical_Bessel(x, lmax, sb, dsb);
}
double __wrap_PhiF(double R, double *phi0, double *MRV, int Grid_Num) {
  Port_check(Port_active && Port_operation == 0 && omp_get_level() == 0); Port_phis++;
  return __real_PhiF(R, phi0, MRV, Grid_Num);
}
double __wrap_RadialF(int spe, int L, int Mul, double R) {
  int OMPID = omp_get_thread_num();
  Port_check(Port_active && Port_operation == 1 && omp_get_level()); Port_radials[OMPID]++;
  return __real_RadialF(spe, L, Mul, R);
}

static void Port_setup(int Port_ranks) {
  Species_Top = Port_zero(Port_ranks, sizeof(int)); Species_End = Port_zero(Port_ranks, sizeof(int));
  Spe_MaxL_Basis = Port_zero(Port_species, sizeof(int)); Spe_Num_Basis = Port_zero(Port_species, sizeof(int *));
  Spe_Num_Mesh_PAO = Port_zero(Port_species, sizeof(int)); Spe_Num_Mesh_VPS = Port_zero(Port_species, sizeof(int));
  Spe_Atom_Cut1 = Port_zero(Port_species, sizeof(double));
  Spe_PAO_RV = Port_zero(Port_species, sizeof(double *)); Spe_VPS_RV = Port_zero(Port_species, sizeof(double *));
  Spe_PAO_RWF = Port_zero(Port_species, sizeof(*Spe_PAO_RWF));
  Projector_VNA = Port_zero(Port_species, sizeof(*Projector_VNA));
  Spe_VNA_Bessel = Port_zero(Port_species, sizeof(*Spe_VNA_Bessel));
  Spe_ProductRF_Bessel = Port_zero(Port_species, sizeof(*Spe_ProductRF_Bessel));
  const double Port_radii[Port_mesh] = {.03125, .0625, .125, .25, .5, 1., 2., 4., 8.};
  const int Port_multiplicities[Port_species][Port_L] = {{2, 0, 1}, {1, 2, 0}};
  for (int spe = 0; spe < Port_species; spe++) {
    Spe_MaxL_Basis[spe] = 2 - spe;
    Spe_Num_Basis[spe] = Port_zero(Port_L, sizeof(int));
    memcpy(Spe_Num_Basis[spe], Port_multiplicities[spe], sizeof(Port_multiplicities[spe]));
    Spe_Num_Mesh_PAO[spe] = Spe_Num_Mesh_VPS[spe] = Port_mesh;
    Spe_Atom_Cut1[spe] = 2.5 + .5 * spe;
    Spe_PAO_RV[spe] = Spe_VPS_RV[spe] = Port_zero(Port_mesh, sizeof(double));
    memcpy(Spe_PAO_RV[spe], Port_radii, sizeof(Port_radii));
    Spe_PAO_RWF[spe] = Port_zero(Port_L, sizeof(**Spe_PAO_RWF));
    Projector_VNA[spe] = Port_zero(Port_L, sizeof(**Projector_VNA));
    Spe_VNA_Bessel[spe] = Port_zero(Port_L, sizeof(**Spe_VNA_Bessel));
    Spe_ProductRF_Bessel[spe] = Port_zero(Port_L, sizeof(**Spe_ProductRF_Bessel));
    for (int GL1 = 0; GL1 < Port_L; GL1++) {
      Spe_PAO_RWF[spe][GL1] = Port_zero(Port_M, sizeof(***Spe_PAO_RWF));
      Projector_VNA[spe][GL1] = Port_zero(Port_M, sizeof(***Projector_VNA));
      Spe_VNA_Bessel[spe][GL1] = Port_zero(Port_M, sizeof(***Spe_VNA_Bessel));
      Spe_ProductRF_Bessel[spe][GL1] = Port_zero(Port_M, sizeof(***Spe_ProductRF_Bessel));
      for (int Mul1 = 0; Mul1 < Port_M; Mul1++) {
        Spe_PAO_RWF[spe][GL1][Mul1] = Port_zero(Port_mesh, sizeof(double));
        Projector_VNA[spe][GL1][Mul1] = Port_zero(Port_mesh, sizeof(double));
        Spe_VNA_Bessel[spe][GL1][Mul1] = Port_zero(Port_K, sizeof(double));
        for (int i = 0; i < Port_mesh; i++) {
          Spe_PAO_RWF[spe][GL1][Mul1][i] = .25 * (spe + 1) + .125 * (GL1 + 1) + .0625 * Mul1 + .00390625 * i * i;
          Projector_VNA[spe][GL1][Mul1][i] = -.375 * (spe + 1) + .03125 * GL1 + .015625 * Mul1 + .001953125 * i;
        }
        Spe_ProductRF_Bessel[spe][GL1][Mul1] = Port_zero(Port_L, sizeof(****Spe_ProductRF_Bessel));
        for (int GL2 = 0; GL2 < Port_L; GL2++) {
          Spe_ProductRF_Bessel[spe][GL1][Mul1][GL2] = Port_zero(Port_M, sizeof(*****Spe_ProductRF_Bessel));
          for (int Mul2 = 0; Mul2 < Port_M; Mul2++) {
            Spe_ProductRF_Bessel[spe][GL1][Mul1][GL2][Mul2] = Port_zero(Port_l, sizeof(******Spe_ProductRF_Bessel));
            for (int l = 0; l < Port_l; l++) Spe_ProductRF_Bessel[spe][GL1][Mul1][GL2][Mul2][l] = Port_zero(Port_K, sizeof(double));
          }
        }
      }
    }
  }
  List_YOUSO[24] = Port_M; List_YOUSO[25] = Port_L - 1;
  List_YOUSO[34] = Port_M; List_YOUSO[35] = Port_L - 1;
  PAO_Nkmax = 4.; MYID_MPI_COMM_WORLD = Port_rank; level_stdout = 0;
  strcpy(filepath, "./");
  int ncof = 17, flag = 19;
  Gauss_Legendre(Port_GL, GL_Abscissae, GL_Weight, &ncof, &flag);
  Port_check(ncof == 17 && flag == 19);
}

static int Port_rows(void) {
  int Port_n = 0;
  for (int spe = 0; spe < SpeciesNum; spe++) {
    if (!Port_operation) Port_n += (List_YOUSO[35] + 1) * List_YOUSO[34];
    else for (int GL1 = 0; GL1 <= Spe_MaxL_Basis[spe]; GL1++) for (int GL2 = GL1; GL2 <= Spe_MaxL_Basis[spe]; GL2++)
      Port_n += Spe_Num_Basis[spe][GL1] * Spe_Num_Basis[spe][GL2] * (2 * GL2 + 1);
  }
  return Port_n;
}
static int Port_state(int Port_fill, FILE *Port_output) {
  int Port_row = 1, Port_written = 0;
  for (int k = 0; k < Port_K; k++) {
    if (Port_fill) GL_NormK[k] = Port_mark(0, k);
    else if (k >= Port_GL) Port_check(Port_bits(GL_NormK[k]) == Port_bits(Port_mark(0, k)));
    else Port_check(Port_bits(GL_NormK[k]) == Port_bits(.50 * ((PAO_Nkmax - 10e-7) * GL_Abscissae[k] + (PAO_Nkmax + 10e-7))));
  }
  if (!Port_fill) Port_check(fwrite(GL_NormK, sizeof(double), Port_K, Port_output) == Port_K);
  for (int spe = 0; spe < Port_species; spe++) for (int GL1 = 0; GL1 < Port_L; GL1++) for (int Mul1 = 0; Mul1 < Port_M; Mul1++) {
    int Port_count = Port_operation ? Port_L * Port_M * Port_l : 1;
    for (int Port_index = 0; Port_index < Port_count; Port_index++) {
      int GL2 = Port_index / (Port_M * Port_l), Mul2 = Port_index / Port_l % Port_M, l = Port_index % Port_l;
      double *Port_data = Port_operation ? Spe_ProductRF_Bessel[spe][GL1][Mul1][GL2][Mul2][l] : Spe_VNA_Bessel[spe][GL1][Mul1];
      int Port_changed = spe < SpeciesNum && (!Port_operation ||
        (GL1 <= Spe_MaxL_Basis[spe] && GL2 <= Spe_MaxL_Basis[spe] && GL1 <= GL2 &&
         Mul1 < Spe_Num_Basis[spe][GL1] && Mul2 < Spe_Num_Basis[spe][GL2] && l <= 2 * GL2));
      for (int k = 0; k < Port_K; k++) {
        if (Port_fill) Port_data[k] = Port_mark(Port_row, k);
        else if (Port_changed && k < Port_GL) { Port_check(isfinite(Port_data[k]) && Port_bits(Port_data[k]) != Port_bits(Port_mark(Port_row, k))); Port_written++; }
        else Port_check(Port_bits(Port_data[k]) == Port_bits(Port_mark(Port_row, k)));
      }
      if (!Port_fill) Port_check(fwrite(Port_data, sizeof(double), Port_K, Port_output) == Port_K);
      Port_row++;
    }
  }
  return Port_written;
}

static void Port_run(int Port_phase) {
  memset(Port_allocs, 0, sizeof(Port_allocs)); memset(Port_frees, 0, sizeof(Port_frees));
  memset(Port_bessels, 0, sizeof(Port_bessels)); memset(Port_radials, 0, sizeof(Port_radials));
  Port_read_open = Port_write_open = Port_reads = Port_writes = Port_bcasts = Port_barriers = Port_phis = 0;
  Port_read_values = 0;
  Port_state(1, NULL);
  Scf_RestartFromFile = Port_phase != 0;
  Port_active = 1;
  if (Port_operation == 0) FT_ProExpn_VNA(); else FT_ProductPAO();
  Port_active = 0;
  MPI_Barrier(mpi_comm_level1);
  int Port_compute = Port_phase != 1, Port_n = Port_rows();
  Port_check(Port_read_open == (Port_phase != 0) && Port_write_open == (Port_compute && Port_rank == 0));
  Port_check(Port_reads == (Port_phase ? Port_n : 0) && Port_writes == (Port_compute && Port_rank == 0 ? Port_n : 0));
  Port_check(Port_read_values == (Port_phase == 1 ? (size_t)Port_n * Port_GL : Port_phase == 2 ? Port_GL + 7 : 0));
  Port_check(Port_bcasts == (Port_compute ? Port_n : 0) && Port_barriers == (Port_compute && Port_operation ? Port_n : 0));
  Port_check(Port_phis == (Port_compute && !Port_operation ? MSpeciesNum * (List_YOUSO[35] + 1) * List_YOUSO[34] * Port_GL : 0));
  printf("CASE %d %d %d %d %d\n", SpeciesNum, Port_phase, Port_operation, Port_rank, MSpeciesNum);
  printf("IO %d %d %d %d %zu %d %d\n", Port_read_open, Port_write_open, Port_reads, Port_writes, Port_read_values, Port_bcasts, Port_barriers);
  for (int OMPID = 0; OMPID < Port_workers; OMPID++) {
    int Port_expected_bessels = Port_compute && OMPID < Port_worker_count ? MSpeciesNum * ((Port_GL + Port_worker_count - 1 - OMPID) / Port_worker_count) * Port_GL : 0;
    int Port_expected_allocs = Port_expected_bessels, Port_expected_radials = 0;
    if (Port_compute && OMPID < Port_worker_count) for (int Lspe = 0; Lspe < MSpeciesNum; Lspe++) {
      int spe = Species_Top[Port_rank] + Lspe;
      Port_expected_allocs += !Port_operation ? List_YOUSO[35] + 7 :
        1 + (List_YOUSO[25] + 1) * (1 + List_YOUSO[24]) + 1 + (2 * Spe_MaxL_Basis[spe] + 3) + 2;
      if (Port_operation) for (int L = 0; L <= Spe_MaxL_Basis[spe]; L++) Port_expected_radials += Spe_Num_Basis[spe][L] * Port_GL;
    }
    Port_check(Port_bessels[OMPID] == Port_expected_bessels && Port_radials[OMPID] == Port_expected_radials);
    Port_check(Port_allocs[OMPID] == Port_expected_allocs && Port_frees[OMPID] == Port_expected_allocs);
    for (int i = 0; i < Port_slots; i++) Port_check(Port_live[OMPID][i] == NULL);
    printf("WORKER %d %d %d %d %d\n", OMPID, Port_allocs[OMPID], Port_frees[OMPID], Port_bessels[OMPID], Port_radials[OMPID]);
  }
  char Port_path[100]; snprintf(Port_path, sizeof(Port_path), "state-%d-%d-%d-rank-%d.bin", SpeciesNum, Port_phase, Port_operation, Port_rank);
  FILE *Port_output = fopen(Port_path, "wb"); Port_check(Port_output != NULL);
  int Port_written = Port_state(0, Port_output); Port_check(fclose(Port_output) == 0);
  printf("STATE %s %d\n", Port_path, Port_written);
}

int main(int argc, char **argv) {
  Port_check(argc == 2);
  int Port_provided, Port_ranks;
  MPI_Init_thread(&argc, &argv, MPI_THREAD_FUNNELED, &Port_provided); Port_check(Port_provided >= MPI_THREAD_FUNNELED);
  mpi_comm_level1 = MPI_COMM_WORLD;
  MPI_Comm_rank(mpi_comm_level1, &Port_rank); MPI_Comm_size(mpi_comm_level1, &Port_ranks);
  Port_worker_count = atoi(argv[1]); Port_check((Port_ranks == 1 || Port_ranks == 2) && (Port_worker_count == 1 || Port_worker_count == 2 || Port_worker_count == 4));
  omp_set_dynamic(0); omp_set_num_threads(Port_worker_count); Port_setup(Port_ranks);
  char Port_path[100]; snprintf(Port_path, sizeof(Port_path), "rank-%d.txt", Port_rank);
  Port_check(freopen(Port_path, "wx", stdout) != NULL);
  printf("SETUP %d %d %d %d\n", Port_GL, Port_ranks, Port_worker_count, Port_provided);
  for (SpeciesNum = 2; SpeciesNum >= 1; SpeciesNum--) {
    Num_Procs2 = SpeciesNum < Port_ranks ? SpeciesNum : Port_ranks;
    for (int ID = 0; ID < Port_ranks; ID++) {
      int Port_q = SpeciesNum / Num_Procs2, Port_r = SpeciesNum % Num_Procs2;
      Species_Top[ID] = ID < Num_Procs2 ? ID * Port_q + (ID < Port_r ? ID : Port_r) : 0;
      Species_End[ID] = ID < Num_Procs2 ? (ID + 1) * Port_q + (ID + 1 < Port_r ? ID + 1 : Port_r) - 1 : -1;
    }
    MSpeciesNum = Port_rank < Num_Procs2 ? Species_End[Port_rank] - Species_Top[Port_rank] + 1 : 0;
    snprintf(filename, 500, "case%d", SpeciesNum); strcpy(restart_filename, filename);
    snprintf(Port_path, sizeof(Port_path), "case%d_rst", SpeciesNum);
    if (Port_rank == 0) Port_check(mkdir(Port_path, 0700) == 0);
    MPI_Barrier(mpi_comm_level1);
    for (int Port_phase = 0; Port_phase < 3; Port_phase++) {
      if (Port_phase == 2 && Port_rank == 0) {
        snprintf(Port_path, sizeof(Port_path), "case%d_rst/case%d.ftPEvna", SpeciesNum, SpeciesNum); Port_check(truncate(Port_path, (Port_GL + 7) * sizeof(double)) == 0);
        snprintf(Port_path, sizeof(Port_path), "case%d_rst/case%d.ftProPAO", SpeciesNum, SpeciesNum); Port_check(truncate(Port_path, (Port_GL + 7) * sizeof(double)) == 0);
      }
      MPI_Barrier(mpi_comm_level1);
      for (Port_operation = 0; Port_operation < 2; Port_operation++) Port_run(Port_phase);
    }
  }
  Port_check(fclose(stdout) == 0); MPI_Finalize(); return 0;
}
