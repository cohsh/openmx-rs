/* Finite real-input observations of the last seven serial-guarded OpenMP units.
 * Each selected original call re-enters its public entry with the original
 * caller arguments at workers 1->2->4. A step emulates `-nt w` exactly as
 * openmx.c does: omp_set_num_threads(w) and openmp_threads_num=w. The SCF
 * prefix, input values and numerical statements are the original ones; the
 * observer fabricates no value. Snapshots record defined outputs, every
 * OpenMP team/worker, per-worker dtime and malloc/free counts, and the files
 * each call writes. A separate diagnostic side record (never compared as
 * state) holds the outlined function and call stack of every team and the
 * call sites of calloc/realloc and of every allocation and free outside teams. */
#define _GNU_SOURCE
#include <dirent.h>
#include <dlfcn.h>
#include <execinfo.h>
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <mpi.h>
#include <omp.h>
#include "Port_local_orbitals.h"

typedef struct { double r, i; } Port_complex;
extern MPI_Comm mpi_comm_level1;
extern int atomnum, Matomnum, SpinP_switch, SO_switch, Solver, Cnt_switch, List_YOUSO[60];
extern int *M2G, *FNAN, *WhatSpecies, *Spe_Total_CNO, **natn;
extern int openmp_threads_num, NUMPROCS_MPI_COMM_WORLD, GB_switch, NBO_switch;
extern int unfold_electronic_band, Wannier_Func_Calc, scf_convergence_flag;
extern double ChemP, ******iDM;
extern char filepath[], filename[];

enum { Port_none, Port_DC, Port_Krylov, Port_NBO, Port_ON2, Port_GB, Port_Unfold, Port_Wannier };
static const char *Port_units[] = {"none", "Divide_Conquer", "Krylov", "Calc_NAO_Krylov",
  "Cluster_DFT_ON2", "Band_DFT_NonCol_GB", "Unfolding_Bands", "Generate_Wannier"};
#define Port_max_workers 64
static FILE *Port_stream;
static int Port_active, Port_rank, Port_ranks, Port_workers, Port_teams, Port_stop;
static uint64_t Port_values;
static uint64_t Port_dtimes[Port_max_workers], Port_allocs[Port_max_workers], Port_frees[Port_max_workers];
static uint64_t Port_total_dtimes[Port_max_workers], Port_total_allocs[Port_max_workers], Port_total_frees[Port_max_workers];
static uint64_t Port_serial_dtimes, Port_serial_allocs, Port_serial_frees;
static _Thread_local int Port_worker = -1;
static char Port_call[160], Port_key[64];
static const int Port_sequence[] = {1, 2, 4};

/* Diagnostic side record. Addresses are offsets in the executable ("-" when
 * outside it); the comparator symbolizes them after the run. */
enum { Port_malloc_kind, Port_calloc_kind, Port_realloc_kind, Port_free_kind, Port_kinds };
#define Port_frames 12
#define Port_sites 8192
struct Port_site { void *Port_caller; uint64_t Port_count[Port_kinds]; int Port_depth; void *Port_stack[Port_frames]; };
static struct Port_site Port_site_table[Port_sites];
static uint64_t Port_site_overflow, Port_callocs[Port_max_workers], Port_reallocs[Port_max_workers];
static char Port_site_busy;
static FILE *Port_side;
static uintptr_t Port_base;

static void Port_require(int Port_ok, const char *Port_message) {
  if (!Port_ok) {
    fprintf(stderr, "Port_Remaining_OpenMP: %s unit=%s rank=%d worker=%d\n", Port_message,
            Port_units[Port_active], Port_rank, Port_worker);
    fflush(stderr); MPI_Abort(MPI_COMM_WORLD, 94); abort();
  }
}
static void Port_address(const void *Port_pointer) {
  Dl_info Port_info;
  if (Port_pointer && dladdr(Port_pointer, &Port_info) && (uintptr_t)Port_info.dli_fbase == Port_base)
    fprintf(Port_side, " +%" PRIxPTR, (uintptr_t)Port_pointer - Port_base);
  else fputs(" -", Port_side);
}
/* One entry per call site of an allocation or free outside teams; the first
 * occurrence keeps its call stack. Teams never reach this table. */
static void Port_site_note(int Port_kind, void *Port_caller) {
  while (__atomic_test_and_set(&Port_site_busy, __ATOMIC_ACQUIRE)) {}
  size_t Port_i = (size_t)(((uint64_t)(uintptr_t)Port_caller * UINT64_C(0x9E3779B97F4A7C15)) >> 51) & (Port_sites - 1);
  for (int Port_n = 0;; Port_n++, Port_i = (Port_i + 1) & (Port_sites - 1)) {
    struct Port_site *Port_s = &Port_site_table[Port_i];
    if (Port_n == Port_sites) { Port_site_overflow++; break; }
    if (Port_s->Port_caller == Port_caller) { Port_s->Port_count[Port_kind]++; break; }
    if (!Port_s->Port_caller) {
      Port_s->Port_caller = Port_caller; Port_s->Port_count[Port_kind] = 1;
      Port_s->Port_depth = backtrace(Port_s->Port_stack, Port_frames);
      break;
    }
  }
  __atomic_clear(&Port_site_busy, __ATOMIC_RELEASE);
}
static void Port_bits(double Port_value) {
  uint64_t Port_word; memcpy(&Port_word, &Port_value, sizeof(Port_word));
  fprintf(Port_stream, " %016" PRIx64, Port_word); Port_values++;
}
static void Port_vector(const char *Port_name, const double *Port_data, int Port_count) {
  fprintf(Port_stream, "D %s %d", Port_name, Port_count);
  for (int Port_i = 0; Port_i < Port_count; Port_i++) Port_bits(Port_data[Port_i]);
  fputc('\n', Port_stream);
}
/* Original [component][Mc_AN][h_AN][i][j] layout of H, DM, EDM and iDM. */
static void Port_blocks(const char *Port_name, double *****Port_data, int Port_components) {
  PORT_FOR_LOCAL_COMPONENTS(Port_p, Port_components, Port_a, Port_g, Port_ni, Spe_Total_CNO) {
    for (int Port_h = 0; Port_h <= FNAN[Port_g]; Port_h++) {
      int Port_nj = Spe_Total_CNO[WhatSpecies[natn[Port_g][Port_h]]];
      fprintf(Port_stream, "BLOCK %s %d %d %d %d %d\n", Port_name, Port_p, Port_a, Port_h, Port_ni, Port_nj);
      for (int Port_i = 0; Port_i < Port_ni; Port_i++) Port_vector(Port_name, Port_data[Port_p][Port_a][Port_h][Port_i], Port_nj);
    }
  }
}
static void Port_overlap(const char *Port_name, double ****Port_data) {
  PORT_FOR_LOCAL_ORBITALS(Port_a, Port_g, Port_ni, Spe_Total_CNO) {
    for (int Port_h = 0; Port_h <= FNAN[Port_g]; Port_h++) {
      int Port_nj = Spe_Total_CNO[WhatSpecies[natn[Port_g][Port_h]]];
      fprintf(Port_stream, "BLOCK %s 0 %d %d %d %d\n", Port_name, Port_a, Port_h, Port_ni, Port_nj);
      for (int Port_i = 0; Port_i < Port_ni; Port_i++) Port_vector(Port_name, Port_data[Port_a][Port_h][Port_i], Port_nj);
    }
  }
}

/* Every OpenMP team of an active step: workers, levels and per-worker counts. */
struct Port_context { void (*Port_function)(void *); void *Port_data; int Port_seen[Port_max_workers], Port_level[Port_max_workers], Port_active_level[Port_max_workers]; };
static void Port_callback(void *Port_raw) {
  struct Port_context *Port_context = Port_raw;
  Port_require(Port_worker == -1, "no nested team");
  Port_worker = omp_get_thread_num();
  Port_require(Port_worker >= 0 && Port_worker < Port_workers && omp_get_num_threads() == Port_workers, "real requested team");
  Port_context->Port_seen[Port_worker]++;
  Port_context->Port_level[Port_worker] = omp_get_level();
  Port_context->Port_active_level[Port_worker] = omp_get_active_level();
  Port_context->Port_function(Port_context->Port_data);
  Port_worker = -1;
}
void __real_GOMP_parallel(void (*)(void *), void *, unsigned, unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *), void *Port_data, unsigned Port_threads, unsigned Port_flags) {
  if (!Port_active) { __real_GOMP_parallel(Port_function, Port_data, Port_threads, Port_flags); return; }
  Port_require(Port_worker == -1 && !Port_threads && !Port_flags && !omp_get_level(), "original default top-level parallel region");
  /* Side record: the outlined function and the stack that entered the team. */
  void *Port_stack[Port_frames];
  int Port_depth = backtrace(Port_stack, Port_frames);
  fprintf(Port_side, "TEAM %d", Port_teams);
  Port_address((const void *)Port_function);
  fputs(" |", Port_side);
  for (int Port_f = 1; Port_f < Port_depth; Port_f++) Port_address(Port_stack[Port_f]);
  fputc('\n', Port_side);
  struct Port_context Port_context = {.Port_function = Port_function, .Port_data = Port_data};
  memset(Port_dtimes, 0, sizeof(Port_dtimes)); memset(Port_allocs, 0, sizeof(Port_allocs)); memset(Port_frees, 0, sizeof(Port_frees));
  memset(Port_callocs, 0, sizeof(Port_callocs)); memset(Port_reallocs, 0, sizeof(Port_reallocs));
  __real_GOMP_parallel(Port_callback, &Port_context, Port_threads, Port_flags);
  fprintf(Port_stream, "TEAM %d %d\n", Port_teams, Port_workers);
  for (int Port_w = 0; Port_w < Port_workers; Port_w++) {
    Port_require(Port_context.Port_seen[Port_w] == 1, "each original worker joined once");
    fprintf(Port_stream, "W %d %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 "\n", Port_w, Port_context.Port_level[Port_w],
            Port_context.Port_active_level[Port_w], Port_dtimes[Port_w], Port_allocs[Port_w], Port_frees[Port_w]);
    Port_total_dtimes[Port_w] += Port_dtimes[Port_w]; Port_total_allocs[Port_w] += Port_allocs[Port_w]; Port_total_frees[Port_w] += Port_frees[Port_w];
    if (Port_callocs[Port_w] || Port_reallocs[Port_w])
      fprintf(Port_side, "TEAMALLOC %d %d %" PRIu64 " %" PRIu64 "\n", Port_teams, Port_w, Port_callocs[Port_w], Port_reallocs[Port_w]);
  }
  fprintf(Port_stream, "JOIN %d\n", Port_teams++);
}
static void Port_clock(void) {
  if (Port_worker >= 0) Port_dtimes[Port_worker]++;
  else if (Port_active) Port_serial_dtimes++;
}
#ifdef PORT_RUST
void __real_port_dtime(double *);
void __wrap_port_dtime(double *Port_value) { Port_clock(); __real_port_dtime(Port_value); }
#else
void __real_dtime(double *);
void __wrap_dtime(double *Port_value) { Port_clock(); __real_dtime(Port_value); }
#endif
/* malloc/free counts are state; calloc/realloc and serial call sites are side
 * diagnostics only. */
static void Port_note(int Port_kind, void *Port_caller) {
  if (Port_worker >= 0) {
    if (Port_kind == Port_malloc_kind) Port_allocs[Port_worker]++;
    else if (Port_kind == Port_free_kind) Port_frees[Port_worker]++;
    else if (Port_kind == Port_calloc_kind) Port_callocs[Port_worker]++;
    else Port_reallocs[Port_worker]++;
  } else if (Port_active) {
    if (Port_kind == Port_malloc_kind) Port_serial_allocs++;
    else if (Port_kind == Port_free_kind) Port_serial_frees++;
    Port_site_note(Port_kind, Port_caller);
  }
}
void *__real_malloc(size_t);
void *__wrap_malloc(size_t Port_bytes) {
  void *Port_pointer = __real_malloc(Port_bytes);
  Port_note(Port_malloc_kind, __builtin_return_address(0));
  return Port_pointer;
}
void *__real_calloc(size_t, size_t);
void *__wrap_calloc(size_t Port_number, size_t Port_bytes) {
  void *Port_pointer = __real_calloc(Port_number, Port_bytes);
  Port_note(Port_calloc_kind, __builtin_return_address(0));
  return Port_pointer;
}
void *__real_realloc(void *, size_t);
void *__wrap_realloc(void *Port_old, size_t Port_bytes) {
  void *Port_pointer = __real_realloc(Port_old, Port_bytes);
  Port_note(Port_realloc_kind, __builtin_return_address(0));
  return Port_pointer;
}
void __real_free(void *);
void __wrap_free(void *Port_pointer) {
  Port_note(Port_free_kind, __builtin_return_address(0));
  __real_free(Port_pointer);
}
void *__wrap_port_malloc(size_t Port_bytes) {
  void *Port_pointer = __real_malloc(Port_bytes);
  Port_note(Port_malloc_kind, __builtin_return_address(0));
  return Port_pointer;
}
void __wrap_port_free(void *Port_pointer) {
  Port_note(Port_free_kind, __builtin_return_address(0));
  __real_free(Port_pointer);
}

/* Files written by a call: every `filename.*` regular file after each step. */
static void Port_copy_outputs(const char *Port_directory) {
  MPI_Barrier(mpi_comm_level1);
  if (Port_rank != 0) return;
  char Port_target[4096], Port_source[4096];
  int Port_n = snprintf(Port_target, sizeof(Port_target), "%s/%s", getenv("OPENMX_REMAINING_OUTPUTS"), Port_directory);
  Port_require(Port_n > 0 && (size_t)Port_n < sizeof(Port_target), "output directory path");
  Port_require(mkdir(Port_target, 0700) == 0, "fresh output directory");
  const char *Port_path = filepath[0] ? filepath : "./";
  DIR *Port_dir = opendir(Port_path); Port_require(Port_dir != NULL, "original output directory");
  size_t Port_prefix = strlen(filename);
  struct dirent *Port_entry;
  while ((Port_entry = readdir(Port_dir))) {
    if (strncmp(Port_entry->d_name, filename, Port_prefix) || Port_entry->d_name[Port_prefix] != '.') continue;
    Port_n = snprintf(Port_source, sizeof(Port_source), "%s/%s", Port_path, Port_entry->d_name);
    Port_require(Port_n > 0 && (size_t)Port_n < sizeof(Port_source), "output source path");
    struct stat Port_info;
    if (stat(Port_source, &Port_info) || !S_ISREG(Port_info.st_mode)) continue;
    char Port_destination[8192];
    Port_n = snprintf(Port_destination, sizeof(Port_destination), "%s/%s", Port_target, Port_entry->d_name);
    Port_require(Port_n > 0 && (size_t)Port_n < sizeof(Port_destination), "output destination path");
    FILE *Port_in = fopen(Port_source, "rb"), *Port_out = fopen(Port_destination, "wb");
    Port_require(Port_in && Port_out, "output copy open");
    char Port_buffer[65536]; size_t Port_count;
    while ((Port_count = fread(Port_buffer, 1, sizeof(Port_buffer), Port_in)))
      Port_require(fwrite(Port_buffer, 1, Port_count, Port_out) == Port_count, "output copy");
    Port_require(!ferror(Port_in) && fclose(Port_in) == 0 && fclose(Port_out) == 0, "output copy complete");
  }
  closedir(Port_dir);
}

static int Port_unit(void) {
  const char *Port_name = getenv("OPENMX_REMAINING_UNIT");
  Port_require(Port_name != NULL, "selected unit");
  for (int Port_u = Port_DC; Port_u <= Port_Wannier; Port_u++) if (!strcmp(Port_name, Port_units[Port_u])) return Port_u;
  Port_require(0, "known unit"); return 0;
}
/* OPENMX_REMAINING_CALLS lists the observed calls; the last one ends the run. */
static int Port_wanted(int Port_u, const char *Port_this) {
  if (Port_unit() != Port_u) return 0;
  char Port_list[256]; const char *Port_calls = getenv("OPENMX_REMAINING_CALLS");
  Port_require(Port_calls && strlen(Port_calls) < sizeof(Port_list), "observed call list");
  strcpy(Port_list, Port_calls);
  int Port_found = 0; char *Port_last = NULL;
  for (char *Port_item = strtok(Port_list, ","); Port_item; Port_item = strtok(NULL, ",")) {
    if (!strcmp(Port_item, Port_this)) Port_found = 1;
    Port_last = Port_item;
  }
  Port_stop = Port_found && Port_last && !strcmp(Port_last, Port_this);
  return Port_found;
}
static void Port_initialize(void) {
  MPI_Comm_rank(mpi_comm_level1, &Port_rank); MPI_Comm_size(mpi_comm_level1, &Port_ranks);
  Port_require(getenv("OPENMX_REMAINING_SNAPSHOT") && getenv("OPENMX_REMAINING_OUTPUTS") && omp_get_max_threads() == 1
               && openmp_threads_num == 1 && !Cnt_switch && !Port_active, "original one-worker prefix and uncontracted input");
  /* The executable's load base and a first unwind outside every observed step. */
  Dl_info Port_info;
  Port_require(dladdr((const void *)&Port_initialize, &Port_info) && Port_info.dli_fbase, "executable image");
  Port_base = (uintptr_t)Port_info.dli_fbase;
  void *Port_warm[2];
  Port_require(backtrace(Port_warm, 2) > 0, "unwinder");
}
static void Port_begin(int Port_u, const char *Port_this, int Port_w) {
  snprintf(Port_key, sizeof(Port_key), "%s", Port_this);
  snprintf(Port_call, sizeof(Port_call), "%s-%s-w%d", Port_units[Port_u], Port_this, Port_w);
  char Port_path[4096];
  int Port_length = snprintf(Port_path, sizeof(Port_path), "%s.%s.rank%d", getenv("OPENMX_REMAINING_SNAPSHOT"), Port_call, Port_rank);
  Port_require(Port_length > 0 && (size_t)Port_length < sizeof(Port_path), "snapshot path");
  Port_stream = fopen(Port_path, "w"); Port_require(Port_stream != NULL, "snapshot open");
  Port_length = snprintf(Port_path, sizeof(Port_path), "%s.%s.rank%d.side", getenv("OPENMX_REMAINING_SNAPSHOT"), Port_call, Port_rank);
  Port_require(Port_length > 0 && (size_t)Port_length < sizeof(Port_path), "side record path");
  Port_side = fopen(Port_path, "w"); Port_require(Port_side != NULL, "side record open");
  fprintf(Port_side, "SIDE %s %s %d %d %d\n", Port_units[Port_u], Port_this, Port_ranks, Port_rank, Port_w);
  memset(Port_site_table, 0, sizeof(Port_site_table)); Port_site_overflow = 0;
  Port_values = 0; Port_teams = 0; Port_serial_dtimes = Port_serial_allocs = Port_serial_frees = 0;
  memset(Port_total_dtimes, 0, sizeof(Port_total_dtimes)); memset(Port_total_allocs, 0, sizeof(Port_total_allocs)); memset(Port_total_frees, 0, sizeof(Port_total_frees));
  Port_require(Port_w <= Port_max_workers, "worker table");
  fprintf(Port_stream, "PROFILE %s %s %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n", Port_units[Port_u], Port_this,
          Port_ranks, Port_rank, Port_w, atomnum, Matomnum, SpinP_switch, SO_switch, Solver, Cnt_switch,
          NUMPROCS_MPI_COMM_WORLD, GB_switch, NBO_switch, unfold_electronic_band, Wannier_Func_Calc);
  Port_workers = Port_w; Port_active = Port_u;
  omp_set_dynamic(0); omp_set_num_threads(Port_w); openmp_threads_num = Port_w;
  if (Port_rank == 0) { printf("PORT_REMAINING_ENTER %s\n", Port_call); fflush(stdout); }
}
static void Port_end(void) {
  Port_active = 0; openmp_threads_num = 1; omp_set_num_threads(1);
  Port_require(Port_teams >= 1, "at least one original team joined");
  for (int Port_w = 0; Port_w < Port_workers; Port_w++)
    fprintf(Port_stream, "WORKER %d %" PRIu64 " %" PRIu64 " %" PRIu64 "\n", Port_w, Port_total_dtimes[Port_w], Port_total_allocs[Port_w], Port_total_frees[Port_w]);
  fprintf(Port_stream, "SERIAL %" PRIu64 " %" PRIu64 " %" PRIu64 "\nRETURNED\nEND %" PRIu64 " %d\n",
          Port_serial_dtimes, Port_serial_allocs, Port_serial_frees, Port_values, Port_teams);
  Port_require(fclose(Port_stream) == 0, "snapshot close"); Port_stream = NULL;
  for (int Port_i = 0; Port_i < Port_sites; Port_i++) {
    struct Port_site *Port_s = &Port_site_table[Port_i];
    if (!Port_s->Port_caller) continue;
    fprintf(Port_side, "SITE %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64, Port_s->Port_count[Port_malloc_kind],
            Port_s->Port_count[Port_calloc_kind], Port_s->Port_count[Port_realloc_kind], Port_s->Port_count[Port_free_kind]);
    Port_address(Port_s->Port_caller);
    fputs(" |", Port_side);
    for (int Port_f = 0; Port_f < Port_s->Port_depth; Port_f++) Port_address(Port_s->Port_stack[Port_f]);
    fputc('\n', Port_side);
  }
  fprintf(Port_side, "OVERFLOW %" PRIu64 "\nEND\n", Port_site_overflow);
  Port_require(fclose(Port_side) == 0, "side record close"); Port_side = NULL;
  if (Port_rank == 0) { printf("PORT_REMAINING_RETURNED %s\n", Port_call); fflush(stdout); }
}
static void Port_finish(int Port_u) {
  if (!Port_stop) return;
  MPI_Barrier(mpi_comm_level1);
  if (Port_rank == 0) { printf("PORT_REMAINING_DONE %s %s\n", Port_units[Port_u], Port_key); fflush(stdout); }
  MPI_Finalize(); exit(0);
}
static void Port_solver_inputs(double *****Port_h, double ****Port_s) {
  Port_blocks("input_H", Port_h, SpinP_switch + 1);
  Port_overlap("input_OLP", Port_s);
}
static void Port_solver_outputs(double *****Port_cdm, double *****Port_edm, double *Port_eele0, double *Port_eele1) {
  Port_blocks("CDM", Port_cdm, SpinP_switch + 1);
  Port_blocks("EDM", Port_edm, SpinP_switch + 1);
  if (SpinP_switch == 3) Port_blocks("iDM", iDM[0], 2);
  Port_vector("Eele0", Port_eele0, 2); Port_vector("Eele1", Port_eele1, 2);
  Port_vector("ChemP", &ChemP, 1);
}

/* O(N) divide-conquer and Krylov: "scf<SCF_iter>" calls. */
typedef double Port_solver(char *, int, double *****, double *****, double ****, double *****, double *****, double *, double *);
static double Port_order_n(int Port_u, Port_solver *Port_real, char *Port_mode, int Port_iter, double *****Port_h, double *****Port_im,
                           double ****Port_s, double *****Port_cdm, double *****Port_edm, double *Port_eele0, double *Port_eele1) {
  char Port_this[64];
  snprintf(Port_this, sizeof(Port_this), "%s%d", Port_mode, Port_iter);
  if (!Port_wanted(Port_u, Port_this)) return Port_real(Port_mode, Port_iter, Port_h, Port_im, Port_s, Port_cdm, Port_edm, Port_eele0, Port_eele1);
  Port_initialize();
  double Port_time = 0.0;
  for (int Port_step = 0; Port_step < 3; Port_step++) {
    Port_begin(Port_u, Port_this, Port_sequence[Port_step]);
    if (Port_step == 0) Port_solver_inputs(Port_h, Port_s);
    Port_time = Port_real(Port_mode, Port_iter, Port_h, Port_im, Port_s, Port_cdm, Port_edm, Port_eele0, Port_eele1);
    Port_solver_outputs(Port_cdm, Port_edm, Port_eele0, Port_eele1);
    Port_end();
  }
  Port_finish(Port_u);
  return Port_time;
}
double __real_Divide_Conquer(char *, int, double *****, double *****, double ****, double *****, double *****, double *, double *);
double __wrap_Divide_Conquer(char *Port_mode, int Port_iter, double *****Port_h, double *****Port_im, double ****Port_s,
                             double *****Port_cdm, double *****Port_edm, double *Port_eele0, double *Port_eele1) {
  return Port_order_n(Port_DC, __real_Divide_Conquer, Port_mode, Port_iter, Port_h, Port_im, Port_s, Port_cdm, Port_edm, Port_eele0, Port_eele1);
}
double __real_Krylov(char *, int, double *****, double *****, double ****, double *****, double *****, double *, double *);
double __wrap_Krylov(char *Port_mode, int Port_iter, double *****Port_h, double *****Port_im, double ****Port_s,
                     double *****Port_cdm, double *****Port_edm, double *Port_eele0, double *Port_eele1) {
  return Port_order_n(Port_Krylov, __real_Krylov, Port_mode, Port_iter, Port_h, Port_im, Port_s, Port_cdm, Port_edm, Port_eele0, Port_eele1);
}

/* Cluster O(N^2): "scf<SCF_iter>" and the post-SCF "force" energy density. */
double __real_Cluster_DFT_ON2(char *, int, int, double *****, double *****, double ****, double *****, double *****, double *, double *);
double __wrap_Cluster_DFT_ON2(char *Port_mode, int Port_iter, int Port_spin, double *****Port_h, double *****Port_im, double ****Port_s,
                              double *****Port_cdm, double *****Port_edm, double *Port_eele0, double *Port_eele1) {
  char Port_this[64];
  if (!strcmp(Port_mode, "force")) snprintf(Port_this, sizeof(Port_this), "force");
  else snprintf(Port_this, sizeof(Port_this), "%s%d", Port_mode, Port_iter);
  if (!Port_wanted(Port_ON2, Port_this))
    return __real_Cluster_DFT_ON2(Port_mode, Port_iter, Port_spin, Port_h, Port_im, Port_s, Port_cdm, Port_edm, Port_eele0, Port_eele1);
  Port_initialize();
  Port_require(Port_spin == SpinP_switch, "original spin argument");
  double Port_time = 0.0;
  for (int Port_step = 0; Port_step < 3; Port_step++) {
    Port_begin(Port_ON2, Port_this, Port_sequence[Port_step]);
    if (Port_step == 0) Port_solver_inputs(Port_h, Port_s);
    Port_time = __real_Cluster_DFT_ON2(Port_mode, Port_iter, Port_spin, Port_h, Port_im, Port_s, Port_cdm, Port_edm, Port_eele0, Port_eele1);
    /* Original outputs per mode: "scf" (Cluster_collinear_ON2_Iter) writes
     * ChemP, CDM and Eele1; "force" writes only EDM. Unwritten storage is not read. */
    if (!strcmp(Port_mode, "force")) Port_blocks("EDM", Port_edm, SpinP_switch + 1);
    else { Port_blocks("CDM", Port_cdm, SpinP_switch + 1); Port_vector("Eele1", Port_eele1, 2); Port_vector("ChemP", &ChemP, 1); }
    Port_end();
  }
  Port_finish(Port_ON2);
  return Port_time;
}

/* Generalized-Bloch noncollinear band solver: "scf<SCF_iter>". */
double __real_Band_DFT_NonCol_GB(int, double *, double *, Port_complex **, Port_complex **, int, int, int, int,
                                 double *****, double *****, double ****, double *****, double *****, double *, double *);
double __wrap_Band_DFT_NonCol_GB(int Port_iter, double *Port_kosu, double *Port_kosl, Port_complex **Port_su, Port_complex **Port_sl,
                                 int Port_k1, int Port_k2, int Port_k3, int Port_spin, double *****Port_h, double *****Port_im,
                                 double ****Port_s, double *****Port_cdm, double *****Port_edm, double *Port_eele0, double *Port_eele1) {
  char Port_this[64];
  snprintf(Port_this, sizeof(Port_this), "scf%d", Port_iter);
  if (!Port_wanted(Port_GB, Port_this))
    return __real_Band_DFT_NonCol_GB(Port_iter, Port_kosu, Port_kosl, Port_su, Port_sl, Port_k1, Port_k2, Port_k3, Port_spin,
                                     Port_h, Port_im, Port_s, Port_cdm, Port_edm, Port_eele0, Port_eele1);
  Port_initialize();
  Port_require(Port_spin == SpinP_switch && SpinP_switch == 3 && GB_switch == 1, "original generalized-Bloch dispatch");
  double Port_time = 0.0;
  for (int Port_step = 0; Port_step < 3; Port_step++) {
    Port_begin(Port_GB, Port_this, Port_sequence[Port_step]);
    if (Port_step == 0) Port_solver_inputs(Port_h, Port_s);
    Port_time = __real_Band_DFT_NonCol_GB(Port_iter, Port_kosu, Port_kosl, Port_su, Port_sl, Port_k1, Port_k2, Port_k3, Port_spin,
                                          Port_h, Port_im, Port_s, Port_cdm, Port_edm, Port_eele0, Port_eele1);
    Port_solver_outputs(Port_cdm, Port_edm, Port_eele0, Port_eele1);
    Port_end();
  }
  Port_finish(Port_GB);
  return Port_time;
}

/* Post-SCF entries: one original call each; their outputs are files and stdout. */
static void Port_post_begin(int Port_u, int Port_w) {
  Port_begin(Port_u, "entry", Port_w);
  if (Port_w == 1) {
    double Port_scf[] = {ChemP};
    Port_vector("prefix_ChemP", Port_scf, 1);
  }
}
static void Port_post_end(void) {
  char Port_directory[200];
  snprintf(Port_directory, sizeof(Port_directory), "%s", Port_call);
  Port_end(); Port_copy_outputs(Port_directory);
}
void __real_Calc_NAO_Krylov(double *****, double ****, double *****);
void __wrap_Calc_NAO_Krylov(double *****Port_h, double ****Port_s, double *****Port_cdm) {
  if (!Port_wanted(Port_NBO, "entry")) { __real_Calc_NAO_Krylov(Port_h, Port_s, Port_cdm); return; }
  Port_initialize();
  Port_require(NBO_switch == 2 && Solver == 8, "original NBO Krylov dispatch");
  Port_copy_outputs("before");
  for (int Port_step = 0; Port_step < 3; Port_step++) {
    Port_post_begin(Port_NBO, Port_sequence[Port_step]);
    if (Port_step == 0) { Port_solver_inputs(Port_h, Port_s); Port_blocks("input_CDM", Port_cdm, SpinP_switch + 1); }
    __real_Calc_NAO_Krylov(Port_h, Port_s, Port_cdm);
    Port_blocks("CDM", Port_cdm, SpinP_switch + 1);
    Port_post_end();
  }
  Port_finish(Port_NBO);
}
/* The original Unfolding_Bands frees its Input_std-owned inputs before it
 * returns, so it is a one-shot entry. Each later history step receives fresh
 * storage of the original shapes holding the byte copy taken before step 1;
 * no value is fabricated. */
extern double **unfold_abc, *unfold_origin, **unfold_kpoint, ***UnfoldBand_kpath;
extern int *unfold_mapN2n, unfold_Nkpoint, UnfoldBand_Nkpath, *UnfoldBand_N_perpath, UnfoldBand_path_flag;
extern char **unfold_kpoint_name, ***UnfoldBand_kname;
enum { Port_YOUSO10 = 500 }; /* original openmx_common.h YOUSO10 */
static double Port_abc[3][3], Port_origin[3], *Port_kpoint, *Port_kpath;
static int *Port_map, *Port_perpath;
static char *Port_kname, *Port_kname3;
static void *Port_storage(size_t Port_bytes) {
  void *Port_pointer = malloc(Port_bytes); Port_require(Port_pointer != NULL, "unfolding input storage"); return Port_pointer;
}
static void Port_save_unfolding(void) {
  for (int Port_i = 0; Port_i < 3; Port_i++) { memcpy(Port_abc[Port_i], unfold_abc[Port_i], sizeof(Port_abc[Port_i])); Port_origin[Port_i] = unfold_origin[Port_i]; }
  Port_map = Port_storage(sizeof(int) * (size_t)atomnum); memcpy(Port_map, unfold_mapN2n, sizeof(int) * (size_t)atomnum);
  Port_kpoint = Port_storage(sizeof(double) * 4 * (size_t)(unfold_Nkpoint + 1));
  Port_kname = Port_storage((size_t)Port_YOUSO10 * (size_t)(unfold_Nkpoint + 1));
  for (int Port_i = 0; Port_i <= unfold_Nkpoint; Port_i++) {
    memcpy(Port_kpoint + 4 * Port_i, unfold_kpoint[Port_i], 4 * sizeof(double));
    memcpy(Port_kname + (size_t)Port_YOUSO10 * Port_i, unfold_kpoint_name[Port_i], Port_YOUSO10);
  }
  if (UnfoldBand_path_flag == 1) {
    Port_perpath = Port_storage(sizeof(int) * (size_t)(UnfoldBand_Nkpath + 1));
    Port_kpath = Port_storage(sizeof(double) * 12 * (size_t)(UnfoldBand_Nkpath + 1));
    Port_kname3 = Port_storage((size_t)Port_YOUSO10 * 3 * (size_t)(UnfoldBand_Nkpath + 1));
    memcpy(Port_perpath, UnfoldBand_N_perpath, sizeof(int) * (size_t)(UnfoldBand_Nkpath + 1));
    for (int Port_i = 0; Port_i <= UnfoldBand_Nkpath; Port_i++) for (int Port_j = 0; Port_j < 3; Port_j++) {
      memcpy(Port_kpath + 12 * Port_i + 4 * Port_j, UnfoldBand_kpath[Port_i][Port_j], 4 * sizeof(double));
      memcpy(Port_kname3 + (size_t)Port_YOUSO10 * (3 * Port_i + Port_j), UnfoldBand_kname[Port_i][Port_j], Port_YOUSO10);
    }
  }
}
static void Port_restore_unfolding(void) {
  unfold_abc = Port_storage(sizeof(double *) * 3);
  for (int Port_i = 0; Port_i < 3; Port_i++) { unfold_abc[Port_i] = Port_storage(sizeof(double) * 3); memcpy(unfold_abc[Port_i], Port_abc[Port_i], sizeof(Port_abc[Port_i])); }
  unfold_origin = Port_storage(sizeof(double) * 3); memcpy(unfold_origin, Port_origin, sizeof(Port_origin));
  unfold_mapN2n = Port_storage(sizeof(int) * (size_t)atomnum); memcpy(unfold_mapN2n, Port_map, sizeof(int) * (size_t)atomnum);
  unfold_kpoint = Port_storage(sizeof(double *) * (size_t)(unfold_Nkpoint + 1));
  unfold_kpoint_name = Port_storage(sizeof(char *) * (size_t)(unfold_Nkpoint + 1));
  for (int Port_i = 0; Port_i <= unfold_Nkpoint; Port_i++) {
    unfold_kpoint[Port_i] = Port_storage(4 * sizeof(double)); memcpy(unfold_kpoint[Port_i], Port_kpoint + 4 * Port_i, 4 * sizeof(double));
    unfold_kpoint_name[Port_i] = Port_storage(Port_YOUSO10); memcpy(unfold_kpoint_name[Port_i], Port_kname + (size_t)Port_YOUSO10 * Port_i, Port_YOUSO10);
  }
  if (UnfoldBand_path_flag == 1) {
    UnfoldBand_N_perpath = Port_storage(sizeof(int) * (size_t)(UnfoldBand_Nkpath + 1));
    memcpy(UnfoldBand_N_perpath, Port_perpath, sizeof(int) * (size_t)(UnfoldBand_Nkpath + 1));
    UnfoldBand_kpath = Port_storage(sizeof(double **) * (size_t)(UnfoldBand_Nkpath + 1));
    UnfoldBand_kname = Port_storage(sizeof(char **) * (size_t)(UnfoldBand_Nkpath + 1));
    for (int Port_i = 0; Port_i <= UnfoldBand_Nkpath; Port_i++) {
      UnfoldBand_kpath[Port_i] = Port_storage(sizeof(double *) * 3); UnfoldBand_kname[Port_i] = Port_storage(sizeof(char *) * 3);
      for (int Port_j = 0; Port_j < 3; Port_j++) {
        UnfoldBand_kpath[Port_i][Port_j] = Port_storage(4 * sizeof(double));
        memcpy(UnfoldBand_kpath[Port_i][Port_j], Port_kpath + 12 * Port_i + 4 * Port_j, 4 * sizeof(double));
        UnfoldBand_kname[Port_i][Port_j] = Port_storage(Port_YOUSO10);
        memcpy(UnfoldBand_kname[Port_i][Port_j], Port_kname3 + (size_t)Port_YOUSO10 * (3 * Port_i + Port_j), Port_YOUSO10);
      }
    }
  }
}
void __real_Unfolding_Bands(int, double *****, double *****, double ****);
void __wrap_Unfolding_Bands(int Port_spin, double *****Port_h, double *****Port_im, double ****Port_s) {
  if (!Port_wanted(Port_Unfold, "entry")) { __real_Unfolding_Bands(Port_spin, Port_h, Port_im, Port_s); return; }
  Port_initialize();
  Port_require(Port_spin == SpinP_switch && unfold_electronic_band == 1 && (Solver == 2 || Solver == 3), "original unfolding dispatch");
  Port_copy_outputs("before");
  Port_save_unfolding();
  for (int Port_step = 0; Port_step < 3; Port_step++) {
    if (Port_step) Port_restore_unfolding();
    Port_post_begin(Port_Unfold, Port_sequence[Port_step]);
    if (Port_step == 0) Port_solver_inputs(Port_h, Port_s);
    fprintf(Port_stream, "UNFOLDING_INPUT %d %d %d %d\n", Port_step > 0, unfold_Nkpoint, UnfoldBand_path_flag, UnfoldBand_Nkpath);
    __real_Unfolding_Bands(Port_spin, Port_h, Port_im, Port_s);
    Port_post_end();
  }
  Port_finish(Port_Unfold);
}
void __real_Generate_Wannier(char *);
void __wrap_Generate_Wannier(char *Port_input) {
  if (!Port_wanted(Port_Wannier, "entry")) { __real_Generate_Wannier(Port_input); return; }
  Port_initialize();
  Port_require(Wannier_Func_Calc == 1, "original Wannier dispatch");
  Port_copy_outputs("before");
  for (int Port_step = 0; Port_step < 3; Port_step++) {
    Port_post_begin(Port_Wannier, Port_sequence[Port_step]);
    __real_Generate_Wannier(Port_input);
    Port_post_end();
  }
  Port_finish(Port_Wannier);
}
