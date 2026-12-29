/* Test-only process boundary for the original and Rust test/benchmark
 * programs. The comparator preloads the same library into both executables;
 * no product execution loads it. Each feature is enabled by environment:
 *
 *   PORT_REFTESTS_CLOCK=1
 *     gettimeofday, times and time return a scripted sequence for calls whose
 *     return address lies in the main executable (the program's own dtime /
 *     Timetool_times / srand(time(NULL)) calls). MPI, libgomp and libc
 *     callers receive the real clock.
 *   PORT_REFTESTS_NULL_COMM=<prefix>
 *     The original test_mpi2/3/4 pass the never-assigned global
 *     mpi_comm_level1 (a null Open MPI handle) to MPI. This profile replaces
 *     only that null handle by MPI_COMM_WORLD at the MPI call boundary and
 *     writes the substitution counts to <prefix>.rank-<r>.txt at MPI_Finalize.
 *   PORT_REFTESTS_OBSERVE=<prefix>
 *     dgemm_/pdgemm_ scalar arguments and FNV-1a hashes of the complete
 *     operand storage before and after each call go to <prefix>.rank-<r>.txt.
 */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <link.h>
#include <mpi.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/time.h>
#include <sys/times.h>
#include <time.h>

/* ---------------------------------------------------------------- caller */

struct Port_query { uintptr_t address; int found; };

static int Port_main_segments(struct dl_phdr_info *info, size_t size, void *data)
{
  struct Port_query *query = data;
  (void)size;
  if (info->dlpi_name != NULL && info->dlpi_name[0] != '\0') return 0;
  for (int index = 0; index < info->dlpi_phnum; index++) {
    const ElfW(Phdr) *segment = &info->dlpi_phdr[index];
    if (segment->p_type != PT_LOAD) continue;
    uintptr_t start = info->dlpi_addr + segment->p_vaddr;
    if (query->address >= start && query->address < start + segment->p_memsz) query->found = 1;
  }
  return 1; /* the first entry is the main program */
}

static int Port_from_main(void *address)
{
  struct Port_query query = { (uintptr_t)address, 0 };
  dl_iterate_phdr(Port_main_segments, &query);
  return query.found;
}

static void *Port_next(const char *symbol)
{
  void *function = dlsym(RTLD_NEXT, symbol);
  if (function == NULL) { fprintf(stderr, "Port boundary: missing %s\n", symbol); abort(); }
  return function;
}

static int Port_enabled(const char *variable)
{
  const char *value = getenv(variable);
  return value != NULL && value[0] != '\0';
}

/* ---------------------------------------------------------------- clocks */

static long Port_gettimeofday_calls, Port_times_calls, Port_time_calls;

int gettimeofday(struct timeval *restrict tv, void *restrict tz)
{
  static int (*real)(struct timeval *restrict, void *restrict);
  void *caller = __builtin_return_address(0);
  if (!Port_enabled("PORT_REFTESTS_CLOCK") || !Port_from_main(caller)) {
    if (real == NULL) real = Port_next("gettimeofday");
    return real(tv, tz);
  }
  long n = __atomic_fetch_add(&Port_gettimeofday_calls, 1, __ATOMIC_SEQ_CST);
  tv->tv_sec = 1700000000L + 3L * n;
  tv->tv_usec = (n * 271828L + 4321L) % 1000000L;
  return 0;
}

clock_t times(struct tms *buffer)
{
  static clock_t (*real)(struct tms *);
  void *caller = __builtin_return_address(0);
  if (!Port_enabled("PORT_REFTESTS_CLOCK") || !Port_from_main(caller)) {
    if (real == NULL) real = Port_next("times");
    return real(buffer);
  }
  long n = __atomic_fetch_add(&Port_times_calls, 1, __ATOMIC_SEQ_CST);
  buffer->tms_utime = 1234567L * n + 89L;
  buffer->tms_stime = 54321L * n + 7L;
  buffer->tms_cutime = 0;
  buffer->tms_cstime = 0;
  return (clock_t)(1000L + 100L * n);
}

time_t time(time_t *tloc)
{
  static time_t (*real)(time_t *);
  void *caller = __builtin_return_address(0);
  if (!Port_enabled("PORT_REFTESTS_CLOCK") || !Port_from_main(caller)) {
    if (real == NULL) real = Port_next("time");
    return real(tloc);
  }
  long n = __atomic_fetch_add(&Port_time_calls, 1, __ATOMIC_SEQ_CST);
  time_t value = (time_t)(1700000000L + n);
  if (tloc != NULL) *tloc = value;
  return value;
}

/* ------------------------------------------------- null communicator */

static long Port_substitutions[5];
static const char *Port_substitution_names[5] = {
  "MPI_Comm_size", "MPI_Comm_rank", "MPI_Barrier", "MPI_Isend", "MPI_Recv"
};

static MPI_Comm Port_comm(MPI_Comm comm, int which)
{
  if (comm == (MPI_Comm)0 && Port_enabled("PORT_REFTESTS_NULL_COMM")) {
    Port_substitutions[which]++;
    return MPI_COMM_WORLD;
  }
  return comm;
}

int MPI_Comm_size(MPI_Comm comm, int *size) { return PMPI_Comm_size(Port_comm(comm, 0), size); }
int MPI_Comm_rank(MPI_Comm comm, int *rank) { return PMPI_Comm_rank(Port_comm(comm, 1), rank); }
int MPI_Barrier(MPI_Comm comm) { return PMPI_Barrier(Port_comm(comm, 2)); }

int MPI_Isend(const void *buf, int count, MPI_Datatype datatype, int dest, int tag,
              MPI_Comm comm, MPI_Request *request)
{
  return PMPI_Isend(buf, count, datatype, dest, tag, Port_comm(comm, 3), request);
}

int MPI_Recv(void *buf, int count, MPI_Datatype datatype, int source, int tag,
             MPI_Comm comm, MPI_Status *status)
{
  return PMPI_Recv(buf, count, datatype, source, tag, Port_comm(comm, 4), status);
}

/* -------------------------------------------------------- observations */

static FILE *Port_log(const char *variable)
{
  static FILE *files[2];
  int slot = strcmp(variable, "PORT_REFTESTS_OBSERVE") == 0;
  if (files[slot] != NULL) return files[slot];
  const char *prefix = getenv(variable);
  int rank = 0, initialized = 0;
  MPI_Initialized(&initialized);
  if (initialized) PMPI_Comm_rank(MPI_COMM_WORLD, &rank);
  char path[4096];
  snprintf(path, sizeof path, "%s.rank-%d.txt", prefix, rank);
  files[slot] = fopen(path, "w");
  if (files[slot] == NULL) { fprintf(stderr, "Port boundary: cannot open %s\n", path); abort(); }
  return files[slot];
}

static uint64_t Port_hash(const void *data, size_t bytes)
{
  const unsigned char *p = data;
  uint64_t value = 1469598103934665603ULL;
  for (size_t i = 0; i < bytes; i++) { value ^= p[i]; value *= 1099511628211ULL; }
  return value;
}

int MPI_Finalize(void)
{
  if (Port_enabled("PORT_REFTESTS_NULL_COMM")) {
    FILE *log = Port_log("PORT_REFTESTS_NULL_COMM");
    for (int i = 0; i < 5; i++) fprintf(log, "%s %ld\n", Port_substitution_names[i], Port_substitutions[i]);
    fclose(log);
  }
  if (Port_enabled("PORT_REFTESTS_OBSERVE")) fflush(Port_log("PORT_REFTESTS_OBSERVE"));
  return PMPI_Finalize();
}

typedef void (*Port_dgemm_t)(char *, char *, int *, int *, int *, double *, double *, int *,
                             double *, int *, double *, double *, int *);

void dgemm_(char *transa, char *transb, int *m, int *n, int *k, double *alpha, double *a, int *lda,
            double *b, int *ldb, double *beta, double *c, int *ldc)
{
  static Port_dgemm_t real;
  static long calls;
  if (real == NULL) real = (Port_dgemm_t)Port_next("dgemm_");
  int observe = Port_enabled("PORT_REFTESTS_OBSERVE");
  if (observe) {
    int acols = (transa[0] == 'N' || transa[0] == 'n') ? *k : *m;
    int bcols = (transb[0] == 'N' || transb[0] == 'n') ? *n : *k;
    fprintf(Port_log("PORT_REFTESTS_OBSERVE"),
            "dgemm %ld %c%c m=%d n=%d k=%d alpha=%a lda=%d ldb=%d beta=%a ldc=%d A=%016llx B=%016llx C0=%016llx",
            calls, transa[0], transb[0], *m, *n, *k, *alpha, *lda, *ldb, *beta, *ldc,
            (unsigned long long)Port_hash(a, sizeof(double) * (size_t)*lda * (size_t)acols),
            (unsigned long long)Port_hash(b, sizeof(double) * (size_t)*ldb * (size_t)bcols),
            (unsigned long long)Port_hash(c, sizeof(double) * (size_t)*ldc * (size_t)*n));
  }
  real(transa, transb, m, n, k, alpha, a, lda, b, ldb, beta, c, ldc);
  if (observe) {
    fprintf(Port_log("PORT_REFTESTS_OBSERVE"), " C1=%016llx\n",
            (unsigned long long)Port_hash(c, sizeof(double) * (size_t)*ldc * (size_t)*n));
  }
  calls++;
}

typedef void (*Port_pdgemm_t)(char *, char *, int *, int *, int *, double *, double *, int *, int *,
                              int *, double *, int *, int *, int *, double *, double *, int *, int *,
                              int *);
void Cblacs_gridinfo(int, int *, int *, int *, int *);
int numroc_(int *, int *, int *, int *, int *);

static size_t Port_local_bytes(int *desc)
{
  int nprow, npcol, myrow, mycol;
  Cblacs_gridinfo(desc[1], &nprow, &npcol, &myrow, &mycol);
  int columns = numroc_(&desc[3], &desc[5], &mycol, &desc[7], &npcol);
  return sizeof(double) * (size_t)desc[8] * (size_t)(columns > 0 ? columns : 0);
}

void pdgemm_(char *transa, char *transb, int *m, int *n, int *k, double *alpha, double *a, int *ia,
             int *ja, int *desca, double *b, int *ib, int *jb, int *descb, double *beta, double *c,
             int *ic, int *jc, int *descc)
{
  static Port_pdgemm_t real;
  static long calls;
  if (real == NULL) real = (Port_pdgemm_t)Port_next("pdgemm_");
  int observe = Port_enabled("PORT_REFTESTS_OBSERVE");
  size_t abytes = 0, bbytes = 0, cbytes = 0;
  if (observe) {
    abytes = Port_local_bytes(desca); bbytes = Port_local_bytes(descb); cbytes = Port_local_bytes(descc);
    FILE *log = Port_log("PORT_REFTESTS_OBSERVE");
    fprintf(log, "pdgemm %ld %c%c m=%d n=%d k=%d alpha=%a beta=%a ia=%d ja=%d ib=%d jb=%d ic=%d jc=%d desc",
            calls, transa[0], transb[0], *m, *n, *k, *alpha, *beta, *ia, *ja, *ib, *jb, *ic, *jc);
    for (int i = 0; i < 9; i++) fprintf(log, " %d/%d/%d", desca[i], descb[i], descc[i]);
    fprintf(log, " bytes=%zu/%zu/%zu A=%016llx B=%016llx C0=%016llx", abytes, bbytes, cbytes,
            (unsigned long long)Port_hash(a, abytes), (unsigned long long)Port_hash(b, bbytes),
            (unsigned long long)Port_hash(c, cbytes));
  }
  real(transa, transb, m, n, k, alpha, a, ia, ja, desca, b, ib, jb, descb, beta, c, ic, jc, descc);
  if (observe) {
    fprintf(Port_log("PORT_REFTESTS_OBSERVE"), " C1=%016llx\n", (unsigned long long)Port_hash(c, cbytes));
  }
  calls++;
}
