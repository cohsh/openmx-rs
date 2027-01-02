/* Function-level observer of original OpenMX functions
 * for detailed comparisons. Its cases compare, function by
 * function, what the comparison of a whole run does not show:
 *   - functions that the compared inputs do not execute: they are uncalled,
 *     called only from uncalled code, compiled into their callers (chcp,
 *     limit_c6, getStress), or under a preprocessor arm that the reference
 *     build leaves inactive. zero_cfrac alone has compiled callers, the
 *     solvers Cluster2 (of the original inputs, work/C60_LO.dat selects it)
 *     and EGAC;
 *   - functions that need a baseline of their own because their Rust
 *     implementation is replaced: the preparation of the cluster calculation
 *     (the cluster-* cases), observed with the order and size of every
 *     malloc and free, the releases of MPI groups and communicators and of
 *     BLACS system handles, the arguments of PrintMemory, the exits on
 *     invalid input, ranks without atoms, set_flag=-3 and the NULL matrices
 *     of the spins that a rank does not own.
 * The files that Port_unit_cases.h names add groups of cases that reach every
 * line of a unit that defined arguments can reach.
 *
 * The same object is linked unchanged against
 *   C:  the original target units compiled with the command of the reference
 *       build plus the objects of that build for every other callee
 *       (elpa1.f90 and map_global_to_local.F90 among them),
 *   C0: the same target units with -ftrivial-auto-var-init=zero,
 *   R:  the staticlib of runtime/source with the feature port-test-probes
 *       (dtime through --defsym=dtime=reference_dtime).
 * The noomp variants link dtime.c compiled with -Dnoomp (C, C0) and the
 * staticlib built with --cfg noomp (R).
 * Every link adds -Wl,--wrap= for malloc, calloc, free, gettimeofday,
 * omp_get_wtime, dggevx_, MPI_Group_free, MPI_Comm_free, MPI_Barrier, MPI_Allreduce, MPI_Isend, MPI_Recv,
 * Cfree_blacs_system_handle, exit, MPI_Abort, mpi_abort_, PrintMemory and
 * port_PrintMemory, the name by which the Rust units call PrintMemory. The
 * wrappers pass every call through unless a case arms them: fixed addresses
 * for the allocations of leakdetect.c (its hash table order depends on the
 * pointer values), injected failures of malloc, calloc and dggevx, fixed clock
 * values, memory filled with zeros, the printed record of the cluster cases,
 * and the printed end of routines that end the process. The driver also takes
 * the place of XERBLA of LAPACK.
 *
 * PORT_COMMON_MAIN selects the standalone openmx_common.c comparison below.
 * It uses no wrappers and needs function and data sections with linker GC.
 *
 * Usage: Port_unit_harness <case> <directory> [argument ...]
 * No case reads the directory; it is the second argument with which
 * the comparison procedure starts each driver.
 * Every value is printed exactly (%a, %d); the streams of each rank and the
 * written files are compared byte for byte. */
#include <stdint.h>
#include <sys/mman.h>
#include <sys/time.h>
#ifdef PORT_COMMON_MAIN
#include <sys/wait.h>
#include <unistd.h>
#endif
#include "Port_unit_cases.h"
#include "leakdetect.h"
#include "Inputtools.h"
#include "Port_d3.h"
#include "Port_elpa_grid.h"

/* Declared by no header of the reference version. */
void zero_cfrac2(int n, dcomplex *zp, dcomplex *Rp);
void inverse_LU(int n, double *A);
void Inverse0(int n, double **a, double **ia);
void Inverse2(int n, double **a, double **ia);
int LU_Zinverse_Ozaki(int n, dcomplex *A);
double getStress(int al, int be, double Volume);
void array1(void);
/* Private. PRIVATE in tools/unit_cases.py lists these names. */
void Port_Gauss_Legendre_Gauss_Legendre1(int n, double x[], double w[], int *ncof, int *flag);

/* A wrapper that cannot serve a call ends the process. */
static void Port_stop(const char *Port_message)
{
  fprintf(stderr, "Port: %s\n", Port_message);
  abort();
}

/* ---- link-time wrappers ---------------------------------------------- */

void *__real_malloc(size_t Port_size);
void *__real_calloc(size_t Port_count, size_t Port_size);
void __real_free(void *Port_pointer);
int __real_gettimeofday(struct timeval *Port_tv, void *Port_tz);
double __real_omp_get_wtime(void);
int __real_MPI_Group_free(MPI_Group *Port_group);
int __real_MPI_Comm_free(MPI_Comm *Port_comm);
int __real_MPI_Barrier(MPI_Comm Port_comm);
int __real_MPI_Allreduce(const void *, void *, int, MPI_Datatype, MPI_Op, MPI_Comm);
__typeof__(MPI_Isend) __real_MPI_Isend;
__typeof__(MPI_Recv) __real_MPI_Recv;
void __real_Cfree_blacs_system_handle(int ISysCtxt);
void __real_PrintMemory(char *name, long int size0, char *mode);
void __real_exit(int Port_status) __attribute__((noreturn));
int __real_MPI_Abort(MPI_Comm Port_comm, int Port_status);
void __real_mpi_abort_(MPI_Fint *Port_comm, MPI_Fint *Port_status, MPI_Fint *Port_error);

/* The record of the cluster cases: from Port_record_start to
 * Port_record_stop every allocation and release by the linked objects is
 * printed with the number of its block, every release of an MPI group or
 * communicator with its size, every release of a BLACS system handle with the
 * handle, and every call of PrintMemory with its arguments. */
#define PORT_BLOCKS 512
static void *Port_blocks[PORT_BLOCKS];
static int Port_recording, Port_taken, Port_held;

static void Port_record_start(void)
{
  Port_taken = Port_held = 0;
  Port_recording = 1;
}

static void Port_record_stop(void)
{
  Port_recording = 0;
  PORT_REQUIRE(Port_held == 0);
  printf("released %d\n", Port_taken);
}

static void *Port_record_block(const char *Port_call, size_t Port_size, void *Port_block)
{
  if (Port_recording) {
    if (Port_block == NULL || Port_taken == PORT_BLOCKS) Port_stop("an allocation cannot be recorded");
    printf("%s %d %zu\n", Port_call, Port_taken, Port_size);
    Port_blocks[Port_taken++] = Port_block;
    Port_held++;
  }
  return Port_block;
}

static void Port_record_release(const void *Port_block)
{
  int Port_k = Port_taken;
  if (!Port_recording || Port_block == NULL) return;
  while (--Port_k >= 0 && Port_blocks[Port_k] != Port_block) ;
  if (Port_k < 0) Port_stop("a block outside the record is freed");
  printf("free %d\n", Port_k);
  Port_blocks[Port_k] = NULL;
  Port_held--;
}

/* Fixed address range for the allocations served to leakdetect.c, the same
 * in every binary (MAP_FIXED_NOREPLACE). */
#define PORT_ARENA ((uintptr_t)0x600000000000ULL)
#define PORT_ARENA_BYTES ((size_t)1 << 30)
#define PORT_NODES (PORT_ARENA + ((uintptr_t)1 << 29))
static uintptr_t Port_queue[16];
static size_t Port_queue_size[16];
static int Port_queue_len = -1, Port_queue_pos;
static int Port_calloc_fail, Port_calloc_failed, Port_arena_frees;
int Port_clean_memory;

void *__wrap_malloc(size_t Port_size)
{
  if (Port_clean_memory) return __real_calloc(1, Port_size);
  if (Port_queue_len >= 0) {
    if (Port_queue_pos >= Port_queue_len) Port_stop("allocation queue exhausted");
    Port_queue_size[Port_queue_pos] = Port_size;
    return (void *)Port_queue[Port_queue_pos++];
  }
  return Port_record_block("malloc", Port_size, __real_malloc(Port_size));
}

void *__wrap_calloc(size_t Port_count, size_t Port_size)
{
  if (Port_calloc_fail) {
    Port_calloc_failed++;
    return NULL;
  }
  return Port_record_block("calloc", Port_count*Port_size, __real_calloc(Port_count, Port_size));
}

void __wrap_free(void *Port_pointer)
{
  uintptr_t Port_p = (uintptr_t)Port_pointer;
  if (Port_p >= PORT_ARENA && Port_p < PORT_ARENA + PORT_ARENA_BYTES) {
    Port_arena_frees++;
    return;
  }
  Port_record_release(Port_pointer);
  __real_free(Port_pointer);
}

int __wrap_MPI_Group_free(MPI_Group *Port_group)
{
  int Port_members;
  if (Port_recording) {
    MPI_Group_size(*Port_group, &Port_members);
    printf("MPI_Group_free %d\n", Port_members);
  }
  return __real_MPI_Group_free(Port_group);
}

int __wrap_MPI_Comm_free(MPI_Comm *Port_comm)
{
  int Port_members;
  if (Port_recording) {
    MPI_Comm_size(*Port_comm, &Port_members);
    printf("MPI_Comm_free %d\n", Port_members);
  }
  return __real_MPI_Comm_free(Port_comm);
}

void __wrap_Cfree_blacs_system_handle(int ISysCtxt)
{
  if (Port_recording) printf("Cfree_blacs_system_handle %d\n", ISysCtxt);
  __real_Cfree_blacs_system_handle(ISysCtxt);
}

void __wrap_PrintMemory(char *name, long int size0, char *mode)
{
  if (Port_recording) printf("PrintMemory %s %ld %s\n", name, size0, mode==NULL ? "NULL" : mode);
  __real_PrintMemory(name, size0, mode);
}

void __wrap_port_PrintMemory(char *name, long int size0, char *mode)
{
  __wrap_PrintMemory(name, size0, mode);
}

static struct timeval Port_tv_values[8];
static int Port_tv_len = -1, Port_tv_pos;

int __wrap_gettimeofday(struct timeval *Port_tv, void *Port_tz)
{
  if (Port_tv_len >= 0) {
    if (Port_tv_pos >= Port_tv_len) Port_stop("gettimeofday queue exhausted");
    *Port_tv = Port_tv_values[Port_tv_pos++];
    return 0;
  }
  return __real_gettimeofday(Port_tv, Port_tz);
}

static double Port_wtime_values[8];
static int Port_wtime_len = -1, Port_wtime_pos;
int Port_ticks;

double __wrap_omp_get_wtime(void)
{
  if (Port_ticks) return Port_ticks++/1024.0;
  if (Port_wtime_len >= 0) {
    if (Port_wtime_pos >= Port_wtime_len) Port_stop("omp_get_wtime queue exhausted");
    return Port_wtime_values[Port_wtime_pos++];
  }
  return __real_omp_get_wtime();
}

/* Set_Initial_DM uses a duplicate with the same ranks as MPI_COMM_WORLD.
 * The two barriers precede the two clock reads, with all reductions between. */
static MPI_Comm Port_dm_comm;
static int Port_dm_active, Port_dm_barriers, Port_dm_reductions;

/* Each spinor exchange announces its size to every other rank, even when
 * there will be no payload. The subsequent index messages contain pairs. */
static const MPI_Comm *Port_spinor_comm;
static int Port_sizes_sent, Port_sizes_received;

int __wrap_MPI_Isend(const void *buf, int count, MPI_Datatype type, int dest, int tag, MPI_Comm comm,
                     MPI_Request *request)
{
  if (Port_spinor_comm) {
    PORT_REQUIRE(comm==*Port_spinor_comm);
    if (type==MPI_INT && count==1) {
      printf("send to %d size=%d\n", dest, *(const int *)buf);
      Port_sizes_sent++;
    }
  }
  return __real_MPI_Isend(buf, count, type, dest, tag, comm, request);
}

int __wrap_MPI_Recv(void *buf, int count, MPI_Datatype type, int source, int tag, MPI_Comm comm,
                    MPI_Status *status)
{
  int rc;
  if (Port_spinor_comm) PORT_REQUIRE(comm==*Port_spinor_comm);
  rc = __real_MPI_Recv(buf, count, type, source, tag, comm, status);
  if (Port_spinor_comm && rc==MPI_SUCCESS && type==MPI_INT && count==1) {
    printf("receive from %d size=%d\n", source, *(const int *)buf);
    Port_sizes_received++;
  }
  return rc;
}

int __wrap_MPI_Barrier(MPI_Comm Port_comm)
{
  if (Port_spinor_comm) PORT_REQUIRE(Port_comm==*Port_spinor_comm);
  if (Port_dm_active) {
    PORT_REQUIRE(Port_comm==Port_dm_comm && Port_dm_barriers<2);
    PORT_REQUIRE(Port_wtime_pos + Port_tv_pos == Port_dm_barriers);
    Port_dm_barriers++;
  }
  return __real_MPI_Barrier(Port_comm);
}

int __wrap_MPI_Allreduce(const void *Port_send, void *Port_receive, int Port_count,
                         MPI_Datatype Port_type, MPI_Op Port_op, MPI_Comm Port_comm)
{
  if (Port_dm_active) {
    PORT_REQUIRE(Port_comm==Port_dm_comm && Port_dm_barriers==1 && Port_wtime_pos + Port_tv_pos==1);
    PORT_REQUIRE(Port_count==1 && Port_type==MPI_DOUBLE && Port_op==MPI_SUM);
    Port_dm_reductions++;
  }
  return __real_MPI_Allreduce(Port_send, Port_receive, Port_count, Port_type, Port_op, Port_comm);
}

int Port_ends;

static void Port_end(const char *Port_call, int Port_status)
{
  int Port_finalized;
  Port_recording = 0;
  MPI_Finalized(&Port_finalized);
  printf("\n%s %d, MPI %s\n", Port_call, Port_status, Port_finalized ? "finalized" : "not finalized");
  if (!Port_finalized) MPI_Finalize();
  __real_exit(0);
}

void __wrap_exit(int Port_status)
{
  if (Port_ends) Port_end("exit", Port_status);
  __real_exit(Port_status);
}

static void Port_abort(MPI_Comm Port_comm, int Port_status)
{
  if (Port_ends) Port_end(Port_comm==MPI_COMM_WORLD ? "MPI_Abort(MPI_COMM_WORLD)" : "MPI_Abort", Port_status);
}

/* elpa1.f90 calls the Fortran interface and the Rust unit the C interface.
 * Weak: the coverage build links a definition of its own. */
__attribute__((weak)) int __wrap_MPI_Abort(MPI_Comm Port_comm, int Port_status)
{
  Port_abort(Port_comm, Port_status);
  return __real_MPI_Abort(Port_comm, Port_status);
}

void __wrap_mpi_abort_(MPI_Fint *Port_comm, MPI_Fint *Port_status, MPI_Fint *Port_error)
{
  Port_abort(MPI_Comm_f2c(*Port_comm), *Port_status);
  __real_mpi_abort_(Port_comm, Port_status, Port_error);
}

/* LAPACK and BLAS call XERBLA for an invalid argument. That of the reference
 * library stops the process, so a caller sees a negative INFO only with an
 * XERBLA that returns, as the libraries of some vendors have it. */
void xerbla_(const char *srname, const int *info, size_t Port_length)
{
  if (!Port_ends) Port_stop("XERBLA is called");
  printf("XERBLA %.*s %d\n", (int)Port_length, srname, *info);
}

/* ---- LU_inverse.c, ReLU_inverse.c, Inverse0 of Mixing_H.c, Inverse2 of DIIS_Mixing_Rhok.c ---- */

static void Port_case_lu(const Port_inverse_run *Port_inverse_runs, int Port_runs)
{
  int Port_r, Port_i, Port_j, n, size, Port_shown;
  dcomplex **a;
  for (Port_r=0; Port_r<Port_runs; Port_r++) {
    n = Port_inverse_runs[Port_r].n;
    size = Port_inverse_runs[Port_r].size;
    List_YOUSO[7] = size;
    PORT_ROWS(a, size, size);
    for (Port_i=0; Port_i<size; Port_i++)
      for (Port_j=0; Port_j<size; Port_j++) {
        a[Port_i][Port_j].r = Port_matrix_entry(Port_inverse_runs[Port_r].kind, n, Port_i, Port_j, 0);
        a[Port_i][Port_j].i = Port_matrix_entry(Port_inverse_runs[Port_r].kind, n, Port_i, Port_j, 1);
      }
    LU_inverse(n, a);
    /* With List_YOUSO[7] > n+1 the original copies the unwritten (indeterminate)
     * heap part of its inverse into a beyond row/column n: only the defined
     * block is printed. */
    Port_shown = (n==-1 || size==n+1) ? size : n+1;
    printf("LU_inverse n=%d List_YOUSO[7]=%d kind=%d shown=%d\n", n, size, Port_inverse_runs[Port_r].kind, Port_shown);
    for (Port_i=0; Port_i<Port_shown; Port_i++) Port_z(" a", a[Port_i], Port_shown);
    for (Port_i=0; Port_i<size; Port_i++) free(a[Port_i]);
    free(a);
  }
}

/* ---- Smoothing_Func.c -------------------------------------------------- */

static void Port_case_smoothing(void)
{
  static const double Port_rcut[] = {5.0, 1.0, 0.5, 0.0, -2.0, 12.25};
  double Port_r1[16];
  int Port_c, Port_k, Port_n;
  for (Port_c=0; Port_c<PORT_RUNS(Port_rcut); Port_c++) {
    double rcut = Port_rcut[Port_c];
    Port_n = 0;
    Port_r1[Port_n++] = rcut - 3.0;
    Port_r1[Port_n++] = rcut - 1.0 - 1e-15;
    Port_r1[Port_n++] = rcut - 1.0;             /* r1 == rcut-a: sf = 1 */
    Port_r1[Port_n++] = nextafter(rcut - 1.0, INFINITY);
    Port_r1[Port_n++] = rcut - 0.75;
    Port_r1[Port_n++] = rcut - 0.5;
    Port_r1[Port_n++] = rcut - 0.1;
    Port_r1[Port_n++] = rcut;                   /* r1 == rcut: polynomial */
    Port_r1[Port_n++] = nextafter(rcut, INFINITY);
    Port_r1[Port_n++] = rcut + 2.0;
    Port_r1[Port_n++] = -0.0;
    Port_r1[Port_n++] = INFINITY;
    Port_r1[Port_n++] = -INFINITY;
    Port_r1[Port_n++] = NAN;
    for (Port_k=0; Port_k<Port_n; Port_k++)
      printf("Smoothing_Func(%a,%a) = %a\n", rcut, Port_r1[Port_k], Smoothing_Func(rcut, Port_r1[Port_k]));
  }
  printf("Smoothing_Func(nan,1) = %a\n", Smoothing_Func(NAN, 1.0));
  printf("Smoothing_Func(inf,1) = %a\n", Smoothing_Func(INFINITY, 1.0));
}

/* ---- AngularF.c -------------------------------------------------------- */

static void Port_case_angular(void)
{
  static const double Port_angles[][2] = {
    {0.0, 0.0}, {0.3, 1.1}, {PI/2.0, PI}, {PI, -0.7}, {2.5, 4.0}, {-1.2, 0.0}, {1e-9, 6.2}
  };
  /* Use_switch != 0: the caller's sines and cosines, deliberately not a
   * consistent set. */
  static const double Port_given[][4] = {
    {0.6, -0.8, 0.28, 0.96}, {0.0, 1.0, 0.0, 1.0}, {-0.5, 0.25, 1.0, -0.125}
  };
  /* Pairs outside the cases of the switches return the indeterminate
   * automatic Y (zero in C0 and R). */
  static const int Port_invalid[][2] = {{1, 3}, {1, -1}, {2, 5}, {2, -2}, {3, 7}, {3, -1}, {4, 0}, {-1, 0}, {7, 2}};
  int l, m, Port_a, Port_g, Port_k;
  for (l=0; l<=3; l++) {
    for (m=0; m<=2*l; m++) {
      for (Port_a=0; Port_a<PORT_RUNS(Port_angles); Port_a++) {
        double Q = Port_angles[Port_a][0], P = Port_angles[Port_a][1];
        printf("AngularF(%d,%d,%a,%a,0) = %a\n", l, m, Q, P, AngularF(l, m, Q, P, 0, 0.0, 0.0, 0.0, 0.0));
        printf("AngularF(%d,%d,%a,%a,2,sincos) = %a\n", l, m, Q, P,
               AngularF(l, m, Q, P, 2, sin(Q), cos(Q), sin(P), cos(P)));
      }
      for (Port_g=0; Port_g<PORT_RUNS(Port_given); Port_g++)
        printf("AngularF(%d,%d,given%d,1) = %a\n", l, m, Port_g,
               AngularF(l, m, 0.7, 0.2, 1, Port_given[Port_g][0], Port_given[Port_g][1],
                        Port_given[Port_g][2], Port_given[Port_g][3]));
    }
  }
  for (Port_k=0; Port_k<PORT_RUNS(Port_invalid); Port_k++) {
    l = Port_invalid[Port_k][0]; m = Port_invalid[Port_k][1];
    printf("AngularF(%d,%d,0.3,1.1,0) = %a\n", l, m, AngularF(l, m, 0.3, 1.1, 0, 0.0, 0.0, 0.0, 0.0));
    printf("AngularF(%d,%d,given0,1) = %a\n", l, m, AngularF(l, m, 0.3, 1.1, 1, 0.6, -0.8, 0.28, 0.96));
  }
}

/* ---- Nonlocal_Basis.c (synthetic VPS tables) ---------------------------- */

static void Port_set_vps(void)
{
  static int Port_points[2] = {40, 47}, Port_first[4] = {0, 0, 1, 2}, Port_second[4] = {0, 3, 1, 0};
  static int *Port_lists[2] = {Port_first, Port_second};
  int so, spe, l;
  Spe_Num_Mesh_VPS = Port_points;
  Spe_VPS_List = Port_lists;
  PORT_ROWS(Spe_VPS_RV, 2, 47);
  PORT_ROWS(Spe_VNL, 2, 2);
  for (spe=0; spe<2; spe++) {
    Port_mesh(Spe_VPS_RV[spe], Port_points[spe], -5.0 + 0.01*spe, 0.2);
    for (so=0; so<2; so++) {
      PORT_ROWS(Spe_VNL[so][spe], 3, 47);
      for (l=0; l<3; l++) Port_radial(Spe_VNL[so][spe][l], Port_points[spe], 1000*so + 100*spe + 10*l, 0.05);
    }
  }
}

static void Port_case_nonlocal_basis(void)
{
  int wan, Lnum_index, Mnum, so, Port_r, Port_a;
  double Port_radii[7];
  static const double Port_angles[][2] = {{0.0, 0.0}, {1.1, -0.4}, {2.9, 5.5}};
  Port_set_vps();
  for (wan=0; wan<2; wan++) {
    int Port_last = Spe_Num_Mesh_VPS[wan] - 1;
    Port_radii[0] = 0.5*Spe_VPS_RV[wan][0];                 /* below the mesh */
    Port_radii[1] = Spe_VPS_RV[wan][1];
    Port_radii[2] = 0.5*(Spe_VPS_RV[wan][3] + Spe_VPS_RV[wan][4]);
    Port_radii[3] = 0.3*Spe_VPS_RV[wan][20] + 0.7*Spe_VPS_RV[wan][21];
    Port_radii[4] = 0.5*(Spe_VPS_RV[wan][Port_last-1] + Spe_VPS_RV[wan][Port_last]);
    Port_radii[5] = Spe_VPS_RV[wan][Port_last];
    Port_radii[6] = 2.0*Spe_VPS_RV[wan][Port_last];          /* beyond the mesh */
    for (Lnum_index=1; Lnum_index<=3; Lnum_index++) {
      int Lnum = Spe_VPS_List[wan][Lnum_index];
      for (Mnum=0; Mnum<=2*Lnum; Mnum++)
        for (so=0; so<2; so++)
          for (Port_r=0; Port_r<7; Port_r++)
            for (Port_a=0; Port_a<3; Port_a++)
              printf("Nonlocal_Basis(%d,%d,%d,%d,%a,%a,%a) = %a\n", wan, Lnum_index, Mnum, so,
                     Port_radii[Port_r], Port_angles[Port_a][0], Port_angles[Port_a][1],
                     Nonlocal_Basis(wan, Lnum_index, Mnum, so, Port_radii[Port_r],
                                    Port_angles[Port_a][0], Port_angles[Port_a][1]));
    }
  }
}

/* ---- Dr_RadialF.c (synthetic PAO tables) -------------------------------- */

static void Port_case_dr_radialf(void)
{
  int Gensi, L, Mul, Port_r;
  static int Port_points[2] = {120, 3};
  double Port_radii[16];
  double Deri_RF[3];
  Spe_Num_Mesh_PAO = Port_points;
  /* One more initialized point than the mesh: the original reads index m+1
   * before replacing h3 and f4 on the last interval (in openmx the arrays
   * have List_YOUSO[21] points, the largest mesh). */
  PORT_ROWS(Spe_PAO_RV, 2, 121);
  PORT_ROWS(Spe_PAO_RWF, 2, 2);
  for (Gensi=0; Gensi<2; Gensi++) {
    Port_mesh(Spe_PAO_RV[Gensi], Port_points[Gensi]+1, -6.0 + 2.0*Gensi, 0.1);
    for (L=0; L<2; L++) {
      PORT_ROWS(Spe_PAO_RWF[Gensi][L], 2, 121);
      for (Mul=0; Mul<2; Mul++)
        Port_radial(Spe_PAO_RWF[Gensi][L][Mul], Port_points[Gensi]+1, 400*Gensi + 50*L + 13*Mul, 0.04);
    }
  }
  for (Gensi=0; Gensi<2; Gensi++) {
    int Port_last = Port_points[Gensi] - 1, Port_n = 0;
    double *RV = Spe_PAO_RV[Gensi];
    Port_radii[Port_n++] = 0.5*RV[0];                      /* below */
    Port_radii[Port_n++] = RV[0];
    Port_radii[Port_n++] = 0.5*(RV[0] + RV[1]);            /* first interval: m raised to 2 */
    Port_radii[Port_n++] = RV[1];
    Port_radii[Port_n++] = 0.5*(RV[1] + RV[2]);
    if (Port_points[Gensi] > 10) {
      Port_radii[Port_n++] = RV[2];
      Port_radii[Port_n++] = 0.25*RV[40] + 0.75*RV[41];
      Port_radii[Port_n++] = RV[77];
      Port_radii[Port_n++] = 0.5*(RV[Port_last-2] + RV[Port_last-1]);
    }
    Port_radii[Port_n++] = RV[Port_last-1];
    Port_radii[Port_n++] = 0.5*(RV[Port_last-1] + RV[Port_last]);   /* last interval: edge */
    Port_radii[Port_n++] = RV[Port_last];
    Port_radii[Port_n++] = 1.5*RV[Port_last];              /* beyond */
    Port_radii[Port_n++] = NAN;
    for (L=0; L<2; L++)
      for (Mul=0; Mul<2; Mul++)
        for (Port_r=0; Port_r<Port_n; Port_r++) {
          /* Deri_RF is written only inside the mesh. */
          Deri_RF[0] = -11.5; Deri_RF[1] = -22.25; Deri_RF[2] = -33.125;
          Dr_RadialF(Gensi, L, Mul, Port_radii[Port_r], Deri_RF);
          printf("Dr_RadialF(%d,%d,%d,%a)", Gensi, L, Mul, Port_radii[Port_r]);
          Port_d("", Deri_RF, 3);
        }
  }
}

/* ---- Gauss_Legendre.c ---------------------------------------------------- */

static void Port_case_gauss(void)
{
  int n, k, ncof, flag;
  double x[128], w[128];
  /* The private table routine: every n from -3 to 100 (table orders, the
   * orders between them and outside, odd and even). For an order outside the
   * table the original only mirrors the caller's lower half, so the arrays
   * are filled with known values before each call. */
  for (n=-3; n<=100; n++) {
    for (k=0; k<128; k++) { x[k] = Port_value(k + 3*n); w[k] = 1.0 + 0.5*Port_value(k + 7*n + 1); }
    ncof = -77; flag = -77;
    Port_Gauss_Legendre_Gauss_Legendre1(n, x, w, &ncof, &flag);
    printf("Gauss_Legendre1 n=%d flag=%d ncof=%d\n", n, flag, ncof);
    Port_d(" x", x, 104);
    Port_d(" w", w, 104);
  }
  /* The public entry (Gauss_Legendre2 through it). */
  for (n=1; n<=40; n++) {
    for (k=0; k<128; k++) { x[k] = -5.0 - k; w[k] = -9.0 - k; }
    ncof = -77; flag = -77;
    Gauss_Legendre(n, x, w, &ncof, &flag);
    printf("Gauss_Legendre n=%d flag=%d ncof=%d\n", n, flag, ncof);
    Port_d(" x", x, n+2);
    Port_d(" w", w, n+2);
  }
}

/* ---- zero_cfrac.c ---------------------------------------------------------- */

static void Port_case_zero_cfrac(void)
{
  /* The last three: the default of scf.Npoles.EGAC, the value in
   * work/C60_LO.dat and the default of scf.Npoles.ON2. */
  static const int Port_N[] = {1, 2, 3, 4, 5, 8, 16, 50, 80, 90, 100};
  dcomplex zp[104], Rp[104];
  int Port_c, k;
  for (Port_c=0; Port_c<PORT_RUNS(Port_N); Port_c++) {
    for (k=0; k<104; k++) { zp[k].r = zp[k].i = -1.0 - k; Rp[k].r = Rp[k].i = -2.0 - k; }
    zero_cfrac(Port_N[Port_c], zp, Rp);
    printf("zero_cfrac N=%d\n", Port_N[Port_c]);
    Port_z(" zp", zp, Port_N[Port_c] + 1);
    Port_z(" Rp", Rp, Port_N[Port_c] + 1);
  }
}

/* No n leads zero_cfrac2 to its two messages about dggevx (1 to 260 and every
 * 20th up to 400 were tried). An armed call reports a failure and returns
 * eigenvectors whose residues have an imaginary part. */
static int Port_dggevx_fails;
__typeof__(dggevx_) __real_dggevx_;

/* The arguments of dggevx, all pointers: listed once, declared and passed on. */
#define PORT_DGGEVX(PORT_ARG) \
  PORT_ARG(char, balanc), PORT_ARG(char, jobvl), PORT_ARG(char, jobvr), PORT_ARG(char, sense), PORT_ARG(INTEGER, n), \
  PORT_ARG(double, a), PORT_ARG(INTEGER, lda), PORT_ARG(double, b), PORT_ARG(INTEGER, ldb), \
  PORT_ARG(double, alphar), PORT_ARG(double, alphai), PORT_ARG(double, beta), \
  PORT_ARG(double, vl), PORT_ARG(INTEGER, ldvl), PORT_ARG(double, vr), PORT_ARG(INTEGER, ldvr), \
  PORT_ARG(INTEGER, ilo), PORT_ARG(INTEGER, ihi), PORT_ARG(double, lscale), PORT_ARG(double, rscale), \
  PORT_ARG(double, abnrm), PORT_ARG(double, bbnrm), PORT_ARG(double, rconde), PORT_ARG(double, rcondv), \
  PORT_ARG(double, work), PORT_ARG(INTEGER, lwork), PORT_ARG(INTEGER, iwork), PORT_ARG(logical, bwork), \
  PORT_ARG(INTEGER, info)
#define PORT_DECLARED(Port_type, Port_name) Port_type *Port_name
#define PORT_PASSED(Port_type, Port_name) Port_name

void __wrap_dggevx_(PORT_DGGEVX(PORT_DECLARED))
{
  int Port_k;
  __real_dggevx_(PORT_DGGEVX(PORT_PASSED));
  if (!Port_dggevx_fails) return;
  *info = 7;
  for (Port_k=0; Port_k<(*n)*(*n); Port_k++) vr[Port_k] += 0.01;
}

/* zero_cfrac2 ends the process (MPI_Finalize and exit(0)) in every branch;
 * its results are printed exactly from an atexit handler. */
static dcomplex *Port_zp2, *Port_Rp2;
static int Port_n2;

static void Port_zero_cfrac2_dump(void)
{
  int Port_shown = Port_n2 > 0 ? Port_n2 + 1 : 1;
  printf("zero_cfrac2 n=%d exit\n", Port_n2);
  Port_z(" zp", Port_zp2, Port_shown);
  Port_z(" Rp", Port_Rp2, Port_shown);
  fflush(stdout);
}

static void Port_case_zero_cfrac2(int n)
{
  int k, Port_len = (n > 0 ? n : 0) + 1;
  Port_n2 = n;
  Port_zp2 = (dcomplex*)malloc(sizeof(dcomplex)*Port_len);
  Port_Rp2 = (dcomplex*)malloc(sizeof(dcomplex)*Port_len);
  for (k=0; k<Port_len; k++) {
    Port_zp2[k].r = Port_zp2[k].i = -1.0 - k;
    Port_Rp2[k].r = Port_Rp2[k].i = -2.0 - k;
  }
  atexit(Port_zero_cfrac2_dump);
  fflush(stdout);
  zero_cfrac2(n, Port_zp2, Port_Rp2);
  printf("zero_cfrac2 returned\n");
}

/* ---- TRAN_Print.c ------------------------------------------------------------ */

static void Port_fill_print(double *d, dcomplex *c, int n1, int n2)
{
  int i, j, Port_k;
  /* Values on both sides of the thresholds 1e-7 (the file statics), 1e-3
   * (after TRAN_Print2_set_eps), 1e-12 (binary) and 1e-30 (FPrint2_dcomplex). */
  static const double Port_levels[] = {0.0, 2e-31, 5e-29, 3e-13, 4e-12, 5e-8, 2e-7, -3e-7, 4e-4, -2e-3, 0.5, -7.25};
  for (j=0; j<n2; j++)
    for (i=0; i<n1; i++) {
      Port_k = (5*i + 3*j) % 12;
      d[n1*j+i] = Port_levels[Port_k];
      c[n1*j+i].r = Port_levels[(Port_k + 4) % 12];
      c[n1*j+i].i = Port_levels[(Port_k + 9) % 12];
    }
  /* one element with both parts below every threshold */
  c[n1*n2-1].r = 0.0;
  c[n1*n2-1].i = 2e-31;
}

static void Port_case_tran_print(void)
{
  int n1 = 7, n2 = 5, i, j;
  double d[35], *big, *bin;
  dcomplex c[35];
  FILE *fp;
  Port_fill_print(d, c, n1, n2);
  TRAN_Print2_dcomplex("c", n1, n2, c);
  TRAN_Print2_double("d", n1, n2, d);
  TRAN_Print2_dx_dcomplex("cdx", n1, 2, n2, 2, c);
  TRAN_Print2_dx_double("ddx", n1, 3, n2, 2, d);
  TRAN_FPrint2_double("Port_fprint_double.txt", n1, n2, d);
  TRAN_FPrint2_dcomplex("Port_fprint_dcomplex.txt", n1, n2, c);
  /* fopen failure */
  TRAN_FPrint2_double("Port_absent_directory/x.txt", n1, n2, d);
  TRAN_FPrint2_dcomplex("Port_absent_directory/y.txt", n1, n2, c);
  /* The binary writer: an empty column, leading and trailing zeros, one
   * value, and a full column. */
  bin = (double*)malloc(sizeof(double)*6*5);
  for (j=0; j<5; j++)
    for (i=0; i<6; i++) bin[6*j+i] = 0.0;
  bin[6*1+2] = 1.5; bin[6*1+4] = -2e-12;
  bin[6*2+0] = 3e-13; bin[6*2+5] = 4.0;
  bin[6*3+3] = -0.75;
  for (i=0; i<6; i++) bin[6*4+i] = Port_value(i);
  fp = fopen("Port_fprint_binary.bin", "wb");
  TRAN_FPrint2_binary_double(fp, 6, 5, bin);
  fclose(fp);
  free(bin);
  /* The file writer of doubles stops after its own static max (10000). */
  big = (double*)malloc(sizeof(double)*120*100);
  for (i=0; i<120*100; i++) big[i] = 1.0 + i;
  TRAN_FPrint2_double("Port_fprint_double_max.txt", 120, 100, big);
  free(big);
  /* Changed thresholds: eps 1e-3 and max 3 (each print then stops early). */
  TRAN_Print2_set_eps(1.0e-3);
  TRAN_Print2_set_max(3);
  TRAN_Print2_dcomplex("c", n1, n2, c);
  TRAN_Print2_double("d", n1, n2, d);
  TRAN_Print2_dx_dcomplex("cdx", n1, 1, n2, 1, c);
  TRAN_Print2_dx_double("ddx", n1, 1, n2, 1, d);
  TRAN_FPrint2_double("Port_fprint_double_eps.txt", n1, n2, d);
  TRAN_Print2_set_max(500);
  TRAN_Print2_dcomplex("c", n1, n2, c);
  TRAN_Print2_dx_double("ddx", n1, 2, n2, 1, d);
}

/* ---- TRAN_Print_Grid.c -------------------------------------------------------- */

static void Port_case_tran_print_grid(void)
{
  int n1 = 3, n2 = 2, n3s = 1, n3e = 4, n3 = n3e - n3s + 1, i, j, k;
  int My_Cell1[3] = {5, 7, 9}, Cell0[3] = {2, 0, 1};
  double origin[4] = {-1.0, 0.125, -2.5, 3.0}, R[4] = {-9.0, 1.5, 0.0, -0.25};
  double gtv[4][4];
  double realgrid[3*2*4], value[3*2*4];
  dcomplex cvalue[3*2*4];
  double ***v;
  for (i=0; i<4; i++)
    for (j=0; j<4; j++) gtv[i][j] = (i==j ? 0.5 : 0.0) + 0.01*(4*i + j);
  for (k=0; k<n1*n2*n3; k++) {
    realgrid[k] = (k%5==0) ? 5e-8 : Port_value(k);
    value[k] = Port_value(k + 50);
    cvalue[k].r = Port_value(k + 90);
    cvalue[k].i = -Port_value(k + 130);
  }
  TRAN_Print_Grid_Cell1("Port_grid_cell1.txt", n1, n2, n3, My_Cell1, realgrid);
  TRAN_Print_Grid_Cell0("Port_grid_cell0.txt", origin, gtv, n1, n2, n3s, n3e, R, Cell0, value);
  TRAN_Print_Grid("Port_grid.txt", origin, gtv, n1, n2, n3s, n3e, R, value);
  TRAN_Print_Grid_z("Port_grid_z.txt", origin, gtv, n1, n2, n3s, n3e, R, value);
  TRAN_Print_Grid_c("Port_grid_cr.txt", "Port_grid_ci.txt", origin, gtv, n1, n2, n3s, n3e, R, cvalue);
  /* grid_value[j][i][k] with k from Ngrid3s to Ngrid3e (v) and 0..Ngrid3-1 (Startv) */
  v = (double***)malloc(sizeof(double**)*n2);
  for (j=0; j<n2; j++) {
    PORT_ROWS(v[j], n1, n3e+1);
    for (i=0; i<n1; i++)
      for (k=0; k<=n3e; k++) v[j][i][k] = (k==2 && i==1) ? -3e-8 : Port_value(100*j + 10*i + k);
  }
  TRAN_Print_Grid_v("Port_grid_v.txt", origin, gtv, n1, n2, n3s, n3e, R, v);
  TRAN_Print_Grid_Startv("Port_grid_startv.txt", n1, n2, n3e + 1, 11, v);
}

/* ---- leakdetect.c ---------------------------------------------------------- */

#define PORT_LEAK_TABLE 65521u

/* The bucket of a pointer in leakdetect.c's table (used only to choose the
 * fixed addresses; the original computes it itself). */
static size_t Port_leak_bucket(uintptr_t x)
{
  x >>= 4;
  x ^= (x >> 7);
  x ^= (x >> 17);
  return (size_t)(x % PORT_LEAK_TABLE);
}

static uintptr_t Port_A, Port_B, Port_C, Port_D, Port_E;
static int Port_node_count;

static void Port_arena_setup(void)
{
  void *Port_map = mmap((void *)PORT_ARENA, PORT_ARENA_BYTES, PROT_READ | PROT_WRITE,
                        MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE | MAP_NORESERVE, -1, 0);
  uintptr_t Port_p;
  if (Port_map != (void *)PORT_ARENA) Port_stop("fixed arena unavailable");
  /* A and B share a bucket; D (never allocated) shares it too; C and E are
   * in other buckets, E's bucket stays empty. */
  Port_A = PORT_ARENA + 0x10000;
  for (Port_p = Port_A + 16; Port_leak_bucket(Port_p) != Port_leak_bucket(Port_A); Port_p += 16) ;
  Port_B = Port_p;
  for (Port_p = Port_B + 16; Port_leak_bucket(Port_p) != Port_leak_bucket(Port_A); Port_p += 16) ;
  Port_D = Port_p;
  Port_C = Port_A + 0x40;
  Port_E = Port_A + 0x80;
  if (Port_leak_bucket(Port_C) == Port_leak_bucket(Port_A) || Port_leak_bucket(Port_E) == Port_leak_bucket(Port_A)
      || Port_leak_bucket(Port_E) == Port_leak_bucket(Port_C) || Port_D >= PORT_NODES)
    Port_stop("arena address choice failed");
  printf("arena A=+%#lx B=+%#lx C=+%#lx D=+%#lx E=+%#lx buckets %zu %zu %zu %zu %zu\n",
         (unsigned long)(Port_A - PORT_ARENA), (unsigned long)(Port_B - PORT_ARENA),
         (unsigned long)(Port_C - PORT_ARENA), (unsigned long)(Port_D - PORT_ARENA),
         (unsigned long)(Port_E - PORT_ARENA), Port_leak_bucket(Port_A), Port_leak_bucket(Port_B),
         Port_leak_bucket(Port_C), Port_leak_bucket(Port_D), Port_leak_bucket(Port_E));
}

/* One leak_detect_malloc with the allocations it makes taken from the queue
 * (user block first, then the table node; 0 makes that malloc fail). */
static void *Port_leak_malloc(size_t Port_size, const char *Port_file, unsigned int Port_line,
                              uintptr_t Port_user, int Port_node)
{
  void *Port_p;
  int Port_k;
  Port_queue_len = 0;
  Port_queue_pos = 0;
  Port_queue[Port_queue_len++] = Port_user;
  if (Port_node >= 0) Port_queue[Port_queue_len++] = Port_node ? PORT_NODES + 64*(uintptr_t)(Port_node_count++) : 0;
  Port_p = leak_detect_malloc(Port_size, Port_file, Port_line);
  printf("leak_detect_malloc(%zu,%s,%u) = %s+%#lx; mallocs", Port_size, Port_file, Port_line,
         Port_p==NULL ? "NULL" : "arena", Port_p==NULL ? 0UL : (unsigned long)((uintptr_t)Port_p - PORT_ARENA));
  for (Port_k=0; Port_k<Port_queue_pos; Port_k++) printf(" %zu", Port_queue_size[Port_k]);
  printf(" (of %d)\n", Port_queue_len);
  Port_queue_len = -1;
  return Port_p;
}

static void Port_leak_status(const char *Port_label)
{
  printf("%s: arena frees %d, failed callocs %d\n", Port_label, Port_arena_frees, Port_calloc_failed);
  fflush(stdout);
}

static void Port_case_leak(int Port_mode)
{
  void *pa, *pb, *pc, *pd;
  Port_arena_setup();
  if (Port_mode==0) {
    /* Tracked allocations with a shared bucket, frees of the chain's middle,
     * of untracked and NULL pointers, re-initialization and finalization. */
    leak_detect_init();
    pa = Port_leak_malloc(24, "Port_A.c", 11, Port_A, 1);
    pb = Port_leak_malloc(40, "Port_B.c", 22, Port_B, 1);
    pc = Port_leak_malloc(8, "Port_C.c", 33, Port_C, 1);
    leak_detect_check();
    leak_detect_free(pa);                 /* not the head of its chain */
    leak_detect_check();
    leak_detect_free((void *)Port_D);     /* untracked, same bucket */
    leak_detect_free((void *)Port_E);     /* untracked, empty bucket */
    leak_detect_free(NULL);
    leak_detect_free(pb);                 /* head of its chain */
    leak_detect_free(pc);
    leak_detect_check();
    Port_leak_status("freed");
    leak_detect_init();                   /* lock and table exist */
    pd = Port_leak_malloc(16, "Port_D.c", 44, Port_A, 1);
    leak_detect_init();                   /* clears the remaining node */
    leak_detect_check();
    leak_detect_free(pd);
    leak_detect_finalize();
    leak_detect_finalize();               /* lock no longer initialized */
    Port_leak_status("finalized");
    leak_detect_check();                  /* lock again, no table */
    pa = Port_leak_malloc(32, "Port_E.c", 55, Port_B, 1);  /* table set up by the insert */
    leak_detect_check();
    leak_detect_free(pa);
    leak_detect_finalize();
  }
  else if (Port_mode==1) {
    /* Calls before leak_detect_init. */
    pa = malloc(16);
    leak_detect_free(pa);                 /* lock not initialized: plain free */
    leak_detect_finalize();               /* nothing to finalize */
    leak_detect_check();                  /* initializes the lock; no table */
    leak_detect_finalize();               /* clears an absent table */
    pb = Port_leak_malloc(24, "Port_A.c", 66, Port_C, 1);   /* lazy lock and table */
    leak_detect_check();
    leak_detect_init();                   /* keeps the table, clears the node */
    leak_detect_check();
    leak_detect_free(pb);
    leak_detect_finalize();
    Port_leak_status("uninitialized");
  }
  else if (Port_mode==2) {
    /* The hash table cannot be allocated: nothing is tracked. */
    Port_calloc_fail = 1;
    leak_detect_init();
    pa = Port_leak_malloc(24, "Port_A.c", 77, Port_A, 0);
    leak_detect_free(pa);
    leak_detect_check();
    pb = Port_leak_malloc(24, "Port_B.c", 88, Port_B, 0);
    leak_detect_check();
    leak_detect_finalize();
    Port_calloc_fail = 0;
    Port_leak_status("no table");
  }
  else if (Port_mode==3) {
    /* malloc failures: of the user block, and of the table node. */
    leak_detect_init();
    pa = Port_leak_malloc(1u << 20, "Port_A.c", 99, 0, -1);
    pb = Port_leak_malloc(24, "Port_B.c", 111, Port_B, 0);
    leak_detect_check();
    leak_detect_free(pb);
    leak_detect_check();
    leak_detect_finalize();
    Port_leak_status("malloc failures");
  }
  else {
    /* Every rank: rank 0 alone prints the init banner. */
    leak_detect_init();
    pa = Port_leak_malloc(24 + Port_rank, "Port_A.c", 123, Port_rank ? Port_C : Port_A, 1);
    leak_detect_check();
    leak_detect_free(pa);
    leak_detect_check();
    leak_detect_finalize();
    Port_leak_status("ranks");
  }
}

/* ---- dtime.c ----------------------------------------------------------------- */

/* Both clocks are armed: the default build of dtime.c reads omp_get_wtime,
 * the -Dnoomp build (Rust: --cfg noomp) gettimeofday. */
static void Port_start_clocks(int Port_first, int Port_count)
{
  static const double Port_w[] = {0.0, 1.5, 1.0e9 + 0.123, -0.0, 4503599627370497.0, 1e-300};
  static const long Port_s[][2] = {{0, 0}, {1700000000, 123456}, {1762500000, 999999},
                                   {2147483648L, 1}, {9007199254740993L, 500000}, {-5, 250000}};
  int k;
  PORT_REQUIRE(Port_first >= 0 && Port_first + Port_count <= PORT_RUNS(Port_w));
  for (k=0; k<Port_count; k++) {
    Port_tv_values[k].tv_sec = Port_s[Port_first+k][0];
    Port_tv_values[k].tv_usec = Port_s[Port_first+k][1];
    Port_wtime_values[k] = Port_w[Port_first+k];
  }
  Port_tv_len = Port_wtime_len = Port_count;
  Port_tv_pos = Port_wtime_pos = 0;
}

static void Port_stop_clocks(void)
{
  Port_tv_len = Port_wtime_len = -1;
  printf("clock calls: gettimeofday %d, omp_get_wtime %d\n", Port_tv_pos, Port_wtime_pos);
}

static void Port_case_dtime(void)
{
  double t;
  int k;
  Port_start_clocks(0, 6);
  for (k=0; k<6; k++) {
    t = -1.0;
    dtime(&t);
    printf("dtime %d = %a\n", k, t);
  }
  Port_stop_clocks();
}

/* ---- the preparation of the cluster calculation ------------------------------- */

#define PORT_ATOMS 9      /* atoms are numbered from 1 */
#define PORT_ORBITALS 4
#define PORT_RANKS 16
#define PORT_CELLS 18     /* length of the output arrays, longer than any use of them */
#define PORT_UNSET (-778899)
#define PORT_UNSET_VALUE (-776655.25)

/* One rank's atoms and neighbours, shared by all spin channels. */
typedef struct {
  int species[PORT_ATOMS], widths[PORT_ATOMS], neighbors[PORT_ATOMS];
  int rows[PORT_ATOMS][PORT_ATOMS], *row_ptrs[PORT_ATOMS];
  int order[PORT_ATOMS];                       /* the atoms, rank after rank */
  int rank_atoms[PORT_RANKS], rank_values[PORT_RANKS], mine[PORT_ATOMS];
  double ****atoms;
} Port_cluster;
static Port_cluster Port_sys;

typedef struct {
  double data[PORT_ATOMS][PORT_ATOMS][PORT_ORBITALS][PORT_ORBITALS];
  double *data_rows[PORT_ATOMS][PORT_ATOMS][PORT_ORBITALS], **data_blocks[PORT_ATOMS][PORT_ATOMS];
  double ***atoms[PORT_ATOMS];
} Port_atom_blocks;

static double Port_element(int ga, int gb, int i, int j)
{
  return (double)(ga*10000 + gb*100 + i*10 + j + 1)/128.0;
}

/* Kind 0: the basis widths of work/Methane.dat (C s1p1, H s1), every atom a
 * neighbour of every atom; 1: no atoms; 2: two atoms, both on the last rank;
 * 3 and 4: seven atoms of mixed widths with FNAN 1 and 3, the atom itself and
 * the next one in turn (kind 4 repeats both). The other kinds deal the atoms
 * out to the ranks from the last atom on, so that the order of the ranks is
 * not the order of the atoms. */
static void Port_set_atoms(int Port_kind, int Port_me, int Port_size)
{
  static const int Port_counts[] = {5, 0, 2, 7, 7}, Port_neighbors[] = {4, 0, 1, 1, 3};
  int ga, h, m, r, count = Port_counts[Port_kind], Port_dealt = 0;
  PORT_REQUIRE(Port_size <= PORT_RANKS);
  memset(&Port_sys, 0, sizeof(Port_sys));
  for (ga=1; ga<=count; ga++) {
    Port_sys.species[ga] = ga;
    Port_sys.widths[ga] = ga==1 ? PORT_ORBITALS : (Port_kind!=0 && ga%3==0) ? 2 : 1;
    Port_sys.neighbors[ga] = Port_neighbors[Port_kind];
    Port_sys.row_ptrs[ga] = Port_sys.rows[ga];
    for (h=0; h<=Port_neighbors[Port_kind]; h++)
      Port_sys.rows[ga][h] = Port_kind==0 ? (ga+h-1)%count + 1 : h%2==0 ? ga : ga%count + 1;
  }
  for (r=0, m=0; r<Port_size; r++)
    for (ga=count; ga>=1; ga--) {
      if ((Port_kind==2 ? Port_size-1 : (count-ga)%Port_size) != r) continue;
      Port_sys.order[++Port_dealt] = ga;
      Port_sys.rank_atoms[r]++;
      if (r==Port_me) Port_sys.mine[++m] = ga;
      for (h=0; h<=Port_sys.neighbors[ga]; h++)
        Port_sys.rank_values[r] += Port_sys.widths[ga]*Port_sys.widths[Port_sys.rows[ga][h]];
    }
  atomnum = count;
  Matomnum = Port_sys.rank_atoms[Port_me];
  M2G = Port_sys.mine;
  WhatSpecies = Port_sys.species;
  FNAN = Port_sys.neighbors;
  natn = Port_sys.row_ptrs;
}

static double ****Port_fill_blocks(Port_atom_blocks *Port_a)
{
  int ga, gb, h, i, j, m;
  memset(Port_a, 0, sizeof(*Port_a));
  for (m=1; m<=Matomnum; m++) {
    ga = M2G[m];
    Port_a->atoms[m] = Port_a->data_blocks[m];
    for (h=0; h<=FNAN[ga]; h++) {
      gb = natn[ga][h];
      Port_a->data_blocks[m][h] = Port_a->data_rows[m][h];
      for (i=0; i<Port_sys.widths[ga]; i++) {
        Port_a->data_rows[m][h][i] = Port_a->data[m][h][i];
        for (j=0; j<Port_sys.widths[gb]; j++) Port_a->data[m][h][i][j] = Port_element(ga, gb, i, j);
      }
    }
  }
  return Port_a->atoms;
}

static void Port_set_cluster(int Port_kind, int Port_me, int Port_size)
{
  static Port_atom_blocks Port_a;
  Port_set_atoms(Port_kind, Port_me, Port_size);
  Spe_Total_CNO = Port_sys.widths;
  Port_sys.atoms = Port_fill_blocks(&Port_a);
}

/* Set_Initial_DM.c is outside OBJS. Zero levels put the first iterate
 * exactly at half filling; system_charge alone then sets the residual.
 * Shifted levels distinguish atoms, orbitals and spins. */
static void Port_case_Set_Initial_DM(int Port_spin, int Port_kind, int Port_shift, double Port_charge)
{
  static struct {
    int widths[PORT_ATOMS];
    double core[PORT_ATOMS];
    Port_atom_blocks levels[4], density[4];
    double ****H[4], ****CDM[4];
  } Port_io, Port_before;
  Port_cluster Port_geometry;
  int spin, ga, gb, m, h, i, j, Port_count, Port_values = 0;
  double time0;
  PORT_REQUIRE(Port_spin==0 || Port_spin==1 || Port_spin==3);
  PORT_REQUIRE(Port_kind==2 || Port_kind==4);
  Port_set_atoms(Port_kind, Port_rank, Port_nproc);
  Port_count = atomnum;
  SpinP_switch = Port_spin;
  Beta = 0.75;
  system_charge = Port_charge;
  Spe_Total_NO = Port_io.widths;
  Spe_Core_Charge = Port_io.core;
  for (ga=1; ga<=atomnum; ga++) {
    WhatSpecies[ga] = atomnum - ga;
    Spe_Total_NO[WhatSpecies[ga]] = Port_sys.widths[ga];
    Spe_Core_Charge[WhatSpecies[ga]] = Port_sys.widths[ga] + (Port_shift>0 && ga==1 ? 0.375 : 0.0);
  }
  for (spin=0; spin<=SpinP_switch; spin++) {
    Port_io.H[spin] = Port_fill_blocks(&Port_io.levels[spin]);
    Port_io.CDM[spin] = Port_fill_blocks(&Port_io.density[spin]);
    /* A write past a short row must be visible even when the value is zero. */
    memset(Port_io.density[spin].data, 0xa5, sizeof(Port_io.density[spin].data));
    for (m=1; m<=Matomnum; m++) {
      ga = M2G[m];
      for (i=0; i<Port_sys.widths[ga]; i++)
        Port_io.H[spin][m][0][i][i] = Port_shift ? 2.0*Port_shift + Port_value(100*spin+10*ga+i) : 0.0;
    }
  }
  memcpy(&Port_geometry, &Port_sys, sizeof(Port_sys));
  memcpy(&Port_before, &Port_io, sizeof(Port_io));
  printf("Set_Initial_DM SpinP_switch=%d Matomnum=%d Beta=%a system_charge=%a\n",
         SpinP_switch, Matomnum, Beta, system_charge);
  PORT_REQUIRE(MPI_Comm_dup(MPI_COMM_WORLD, &Port_dm_comm)==MPI_SUCCESS && Port_dm_comm!=MPI_COMM_WORLD);
  mpi_comm_level1 = Port_dm_comm;
  Port_dm_barriers = Port_dm_reductions = 0;
  Port_start_clocks(1, 2);
  Port_dm_active = 1;
  time0 = Set_Initial_DM(Port_io.CDM, Port_io.H);
  Port_dm_active = 0;
  Port_stop_clocks();
  printf("MPI_Barrier=%d MPI_Allreduce=%d\n", Port_dm_barriers, Port_dm_reductions);
  PORT_REQUIRE(mpi_comm_level1==Port_dm_comm && Port_dm_barriers==2 && Port_dm_reductions>0);
  mpi_comm_level1 = MPI_COMM_WORLD;
  PORT_REQUIRE(MPI_Comm_free(&Port_dm_comm)==MPI_SUCCESS);
  PORT_REQUIRE((Port_wtime_pos==2 && Port_tv_pos==0) || (Port_tv_pos==2 && Port_wtime_pos==0));
  PORT_REQUIRE(isfinite(time0) && time0>0.0);
  PORT_REQUIRE(SpinP_switch==Port_spin && atomnum==Port_count);
  PORT_REQUIRE(Matomnum==Port_geometry.rank_atoms[Port_rank] && Beta==0.75 && system_charge==Port_charge);
  PORT_REQUIRE(M2G==Port_sys.mine && WhatSpecies==Port_sys.species && FNAN==Port_sys.neighbors &&
               natn==Port_sys.row_ptrs && Spe_Total_NO==Port_io.widths && Spe_Core_Charge==Port_io.core);
  PORT_REQUIRE(memcmp(&Port_geometry, &Port_sys, sizeof(Port_sys))==0);
  /* Observe every output row through the backing store. Exempt only its
   * active cells from the check of all inputs, pointer tables and padding. */
  for (spin=0; spin<=SpinP_switch; spin++)
    for (m=1; m<=Matomnum; m++) {
      ga = M2G[m];
      for (h=0; h<=FNAN[ga]; h++) {
        gb = natn[ga][h];
        for (i=0; i<Port_sys.widths[ga]; i++) {
          const double *Port_row = Port_io.density[spin].data[m][h][i];
          printf("spin=%d Mc_AN=%d h_AN=%d i=%d ", spin, m, h, i);
          Port_d("CDM", Port_row, Port_sys.widths[gb]);
          for (j=0; j<Port_sys.widths[gb]; j++) {
            if (spin<2 && h==0 && i==j) {
              PORT_REQUIRE(Port_row[j]>0.0 && Port_row[j]<1.0);
              if (!Port_shift && Port_charge==0.0) PORT_REQUIRE(Port_row[j]==0.5);
            }
            else PORT_REQUIRE(Port_row[j]==0.0);
            Port_values++;
          }
          memcpy(Port_before.density[spin].data[m][h][i], Port_row, Port_sys.widths[gb]*sizeof(double));
        }
      }
    }
  PORT_REQUIRE(Port_values==(Port_spin+1)*Port_sys.rank_values[Port_rank]);
  PORT_REQUIRE(memcmp(&Port_before, &Port_io, sizeof(Port_io))==0);
  printf("CDM elements=%d time0=%a\n", Port_values, time0);
}

/* mpi_comm_level1 has the ranks of MPI_COMM_WORLD in their order, then in the
 * reverse order. */
static void Port_in_both_orders(void (*Port_cluster_case)(int Port_me, int Port_size))
{
  int Port_reverse, Port_me;
  for (Port_reverse=0; Port_reverse<2; Port_reverse++) {
    MPI_Comm_split(MPI_COMM_WORLD, 0, Port_reverse ? Port_nproc-1-Port_rank : Port_rank, &mpi_comm_level1);
    MPI_Comm_rank(mpi_comm_level1, &Port_me);
    printf("mpi_comm_level1 rank %d of %d, reverse=%d\n", Port_me, Port_nproc, Port_reverse);
    Port_cluster_case(Port_me, Port_nproc);
    MPI_Comm_free(&mpi_comm_level1);
  }
}

static void Port_unset(int *Port_v)
{
  int Port_k;
  for (Port_k=0; Port_k<PORT_CELLS; Port_k++) Port_v[Port_k] = PORT_UNSET;
}

/* Cells from Port_from on, and cell 0 of an array numbered from 1, are untouched. */
static void Port_still_unset(const int *Port_v, int Port_from)
{
  for ( ; Port_from<PORT_CELLS; Port_from++) PORT_REQUIRE(Port_v[Port_from] == PORT_UNSET);
}

/* Get_OneD_HS_Col.c: the sizes alone (set_flag=0, which must not touch the
 * matrices: NULL) and the packed matrix (any other set_flag). */
static void Port_cluster_onedhs(int Port_me, int Port_size)
{
  static const int Port_flags[] = {0, 1, -3};
  static double H1[1024];
  int MP[PORT_CELLS], order_GA[PORT_CELLS], My_NZeros[PORT_CELLS], is1[PORT_CELLS], is2[PORT_CELLS];
  int Port_kind, Port_f, set_flag, tnum, Port_atoms, Port_values, Port_first, ga, gb, p, h, i, j, k, r;
  for (Port_kind=0; Port_kind<5; Port_kind++)
    for (Port_f=0; Port_f<PORT_RUNS(Port_flags); Port_f++) {
      set_flag = Port_flags[Port_f];
      Port_set_cluster(Port_kind, Port_me, Port_size);
      Port_unset(MP); Port_unset(order_GA); Port_unset(My_NZeros); Port_unset(is1); Port_unset(is2);
      for (k=0; k<1024; k++) H1[k] = PORT_UNSET_VALUE;
      Port_record_start();
      tnum = Get_OneD_HS_Col(set_flag, set_flag ? Port_sys.atoms : NULL, set_flag ? H1 : NULL,
                             MP, order_GA, My_NZeros, is1, is2);
      Port_record_stop();
      printf("Get_OneD_HS_Col kind=%d set_flag=%d = %d\n", Port_kind, set_flag, tnum);
      Port_i(" MP", MP, PORT_CELLS);
      Port_i(" order_GA", order_GA, PORT_CELLS);
      Port_i(" My_NZeros", My_NZeros, PORT_CELLS);
      Port_i(" is1", is1, PORT_CELLS);
      Port_i(" is2", is2, PORT_CELLS);
      Port_d(" H1", H1, tnum + 2);
      for (r=0, Port_values=0, Port_atoms=1; r<Port_size; r++) {
        PORT_REQUIRE(My_NZeros[r] == Port_sys.rank_values[r] && is1[r] == Port_values && is2[r] == Port_atoms);
        Port_values += Port_sys.rank_values[r];
        Port_atoms += Port_sys.rank_atoms[r];
      }
      PORT_REQUIRE(tnum == Port_values);
      for (ga=1, Port_first=1; ga<=atomnum; Port_first+=Port_sys.widths[ga++])
        PORT_REQUIRE(MP[ga] == Port_first && order_GA[ga] == Port_sys.order[ga]);
      for (p=1, k=0; set_flag && p<=atomnum; p++) {
        ga = Port_sys.order[p];
        for (h=0; h<=FNAN[ga]; h++) {
          gb = natn[ga][h];
          for (i=0; i<Port_sys.widths[ga]; i++)
            for (j=0; j<Port_sys.widths[gb]; j++) PORT_REQUIRE(H1[k++] == Port_element(ga, gb, i, j));
        }
      }
      PORT_REQUIRE(k == (set_flag ? tnum : 0) && MP[0] == PORT_UNSET && order_GA[0] == PORT_UNSET);
      for ( ; k<1024; k++) PORT_REQUIRE(H1[k] == PORT_UNSET_VALUE);
      Port_still_unset(MP, atomnum+1);
      Port_still_unset(order_GA, atomnum+1);
      Port_still_unset(My_NZeros, Port_size);
      Port_still_unset(is1, Port_size);
      Port_still_unset(is2, Port_size);
    }
}

/* Make_Comm_Worlds and Make_Comm_Worlds2 (Make_Comm_Worlds.c). World w holds
 * the ranks from numprocs0*w/Num_Comm_World to the first of the next world
 * (version 1), the ranks with remainder w (version 2), or everybody when
 * there are more worlds than ranks (version 1 only). */
static void Port_worlds(int Port_version, int Num_Comm_World, int Port_me, int Port_size)
{
  int myworld1 = PORT_UNSET, NPROCS1_ID[PORT_CELLS], Comm_World1[PORT_CELLS];
  int NPROCS1_WD[PORT_CELLS], Comm_World_StartID[PORT_CELLS];
  int w, r, k, Port_first, Port_members, Port_rank_there, Port_size_there, Port_belongs;
  int Port_all = Num_Comm_World > Port_size;
  MPI_Comm MPI_CommWD[PORT_CELLS];
  Port_unset(NPROCS1_ID); Port_unset(Comm_World1); Port_unset(NPROCS1_WD); Port_unset(Comm_World_StartID);
  Port_record_start();
  if (Port_version==1)
    Make_Comm_Worlds(mpi_comm_level1, Port_me, Port_size, Num_Comm_World, &myworld1, MPI_CommWD,
                     NPROCS1_ID, Comm_World1, NPROCS1_WD, Comm_World_StartID);
  else
    Make_Comm_Worlds2(mpi_comm_level1, Port_me, Port_size, Num_Comm_World, &myworld1, MPI_CommWD,
                      Comm_World1, NPROCS1_WD);
  Port_record_stop();
  printf("Make_Comm_Worlds version=%d Num_Comm_World=%d myworld1=%d\n", Port_version, Num_Comm_World, myworld1);
  Port_i(" NPROCS1_ID", NPROCS1_ID, PORT_CELLS);
  Port_i(" Comm_World1", Comm_World1, PORT_CELLS);
  Port_i(" NPROCS1_WD", NPROCS1_WD, PORT_CELLS);
  Port_i(" Comm_World_StartID", Comm_World_StartID, PORT_CELLS);
  for (w=0; w<Num_Comm_World; w++) {
    Port_first = Port_all ? 0 : Port_version==1 ? Port_size*w/Num_Comm_World : w;
    Port_members = Port_all ? Port_size : Port_version==1 ? Port_size*(w+1)/Num_Comm_World - Port_first
                                                          : Port_size/Num_Comm_World + (w < Port_size%Num_Comm_World);
    PORT_REQUIRE(NPROCS1_WD[w] == Port_members);
    PORT_REQUIRE(Comm_World_StartID[w] == (Port_version==1 ? Port_first : PORT_UNSET));
    Port_belongs = 0;
    for (k=0; k<Port_members; k++) {
      r = Port_first + k*(Port_version==1 ? 1 : Num_Comm_World);
      PORT_REQUIRE(Comm_World1[r] == (Port_all ? 0 : w));
      PORT_REQUIRE(NPROCS1_ID[r] == (Port_version==1 ? Port_members : PORT_UNSET));
      if (r != Port_me) continue;
      Port_belongs = 1;
      PORT_REQUIRE(myworld1 == (Port_all ? 0 : w));
      MPI_Comm_rank(MPI_CommWD[w], &Port_rank_there);
      MPI_Comm_size(MPI_CommWD[w], &Port_size_there);
      printf(" world %d: rank %d of %d\n", w, Port_rank_there, Port_size_there);
      PORT_REQUIRE(Port_rank_there == k && Port_size_there == Port_members);
      if (!Port_all) MPI_Comm_free(&MPI_CommWD[w]);
    }
    PORT_REQUIRE(Port_belongs || MPI_CommWD[w] == MPI_COMM_NULL);
  }
  Port_still_unset(Comm_World1, Port_size);
  Port_still_unset(NPROCS1_ID, Port_size);
  Port_still_unset(NPROCS1_WD, Num_Comm_World);
  Port_still_unset(Comm_World_StartID, Num_Comm_World);
}

static void Port_cluster_worlds(int Port_me, int Port_size)
{
  int w, Port_rank_there, Port_size_there;
  MPI_Comm MPI_New_Comm_WD;
  for (w=1; w<=Port_size+1; w++) {
    Port_worlds(1, w, Port_me, Port_size);
    if (w<=Port_size) Port_worlds(2, w, Port_me, Port_size);
  }
  /* Make_Comm_Worlds3: the first new_numprocs0 ranks, none included. */
  for (w=0; w<=Port_size; w++) {
    Port_record_start();
    Make_Comm_Worlds3(mpi_comm_level1, Port_me, Port_size, w, &MPI_New_Comm_WD);
    Port_record_stop();
    printf("Make_Comm_Worlds3 new_numprocs0=%d member=%d\n", w, MPI_New_Comm_WD != MPI_COMM_NULL);
    PORT_REQUIRE((MPI_New_Comm_WD != MPI_COMM_NULL) == (Port_me < w));
    if (MPI_New_Comm_WD == MPI_COMM_NULL) continue;
    MPI_Comm_rank(MPI_New_Comm_WD, &Port_rank_there);
    MPI_Comm_size(MPI_New_Comm_WD, &Port_size_there);
    PORT_REQUIRE(Port_rank_there == Port_me && Port_size_there == w);
    MPI_Comm_free(&MPI_New_Comm_WD);
  }
}

/* More worlds (more ranks) than there are ranks: the original prints its
 * message, finalizes MPI and calls exit(0). */
static void Port_case_worlds_invalid(int Port_version)
{
  int myworld1;
  MPI_Comm MPI_New_Comm_WD;
  Port_ends = 1;
  Port_record_start();
  if (Port_version==2)
    Make_Comm_Worlds2(MPI_COMM_WORLD, Port_rank, Port_nproc, Port_nproc+1, &myworld1, NULL, NULL, NULL);
  else
    Make_Comm_Worlds3(MPI_COMM_WORLD, Port_rank, Port_nproc, Port_nproc+1, &MPI_New_Comm_WD);
  printf("Make_Comm_Worlds%d returned\n", Port_version);
}

/* Of DFT.c, declared by no header. */
extern int n, n2, size_H1, myworld1, Num_Comm_World1;
extern int *MP, *order_GA, *My_NZeros, *SP_NZeros, *SP_Atoms;
extern int *NPROCS_ID1, *Comm_World1, *NPROCS_WD1, *Comm_World_StartID1;
extern MPI_Comm *MPI_CommWD1;
extern double *Ss_Re, *Hs_Re, **ko_col;
void Allocate_Free_Cluster_Col(int todo_flag);

static int Port_most_owned(int Port_parts)
{
  int Port_part, Port_most = 0;
  for (Port_part=0; Port_part<Port_parts; Port_part++) {
    int Port_count = Port_owned(n, nblk, Port_part, Port_parts);
    if (Port_count > Port_most) Port_most = Port_count;
  }
  return Port_most;
}

/* The global state that Allocate_Free_Cluster_Col(1) leaves; Port_first[ga] is
 * the first orbital of atom ga. */
static void Port_check_allocated(const int *Port_first, int Port_orbitals)
{
  int *Port_descs[3], Port_k, Port_e, Port_there, Port_members;
  Port_descs[0] = descS; Port_descs[1] = descH; Port_descs[2] = descC;
  printf("Allocate_Free_Cluster_Col n=%d n2=%d size_H1=%d myworld1=%d of %d; nblk=%d, grid %dx%d at %d,%d, "
         "local %dx%d, largest %dx%d\n", n, n2, size_H1, myworld1, Num_Comm_World1, nblk, np_rows, np_cols,
         my_prow, my_pcol, na_rows, na_cols, na_rows_max, na_cols_max);
  Port_i(" MP", MP+1, atomnum);
  Port_i(" order_GA", order_GA+1, atomnum);
  Port_i(" My_NZeros", My_NZeros, Port_nproc);
  Port_i(" SP_NZeros", SP_NZeros, Port_nproc);
  Port_i(" SP_Atoms", SP_Atoms, Port_nproc);
  Port_i(" NPROCS_ID1", NPROCS_ID1, Port_nproc);
  Port_i(" Comm_World1", Comm_World1, Port_nproc);
  Port_i(" NPROCS_WD1", NPROCS_WD1, Num_Comm_World1);
  Port_i(" Comm_World_StartID1", Comm_World_StartID1, Num_Comm_World1);
  PORT_REQUIRE(n == Port_orbitals && n2 == 2*Port_orbitals && Num_Comm_World1 == SpinP_switch+1);
  for (Port_k=1; Port_k<=atomnum; Port_k++) PORT_REQUIRE(MP[Port_k] == Port_first[Port_k]);
  MPI_Comm_size(MPI_CommWD1[myworld1], &Port_members);
  MPI_Comm_rank(MPI_CommWD1[myworld1], &Port_there);
  PORT_REQUIRE(np_rows*np_cols == Port_members && my_prow*np_cols + my_pcol == Port_there);
  PORT_REQUIRE(na_rows == Port_owned(n, nblk, my_prow, np_rows) && na_cols == Port_owned(n, nblk, my_pcol, np_cols));
  PORT_REQUIRE(na_rows_max == Port_most_owned(np_rows) && na_cols_max == Port_most_owned(np_cols));
  for (Port_k=0; Port_k<3; Port_k++) {
    /* DESCINIT raises a leading dimension of 0 (a rank without rows) to 1. */
    const int Port_desc[9] = {1, ictxt1, n, n, nblk, nblk, 0, 0, na_rows > 0 ? na_rows : 1};
    Port_i(" desc", Port_descs[Port_k], 9);
    for (Port_e=0; Port_e<9; Port_e++) PORT_REQUIRE(Port_descs[Port_k][Port_e] == Port_desc[Port_e]);
  }
  for (Port_k=0; Port_k<List_YOUSO[23]; Port_k++) {
    Port_d(" ko_col", ko_col[Port_k], n+1);
    for (Port_e=0; Port_e<=n; Port_e++) PORT_REQUIRE(ko_col[Port_k][Port_e] == 1.0e+5);
  }
}

/* Every element of the local part of the distributed matrix: the sum of the
 * blocks that the neighbour list of its row atom repeats. */
static void Port_check_scattered(const double *Port_local, const int *Port_first)
{
  int ga, gb, h, i, j, ig, jg, il = 0, jl;
  double Port_sum;
  for (ga=1; ga<=atomnum; ga++)
    for (i=0; i<Port_sys.widths[ga]; i++) {
      ig = Port_first[ga] - 1 + i;
      if ((ig/nblk)%np_rows != my_prow) continue;
      for (gb=1, jl=0; gb<=atomnum; gb++)
        for (j=0; j<Port_sys.widths[gb]; j++) {
          jg = Port_first[gb] - 1 + j;
          if ((jg/nblk)%np_cols != my_pcol) continue;
          for (h=0, Port_sum=0.0; h<=FNAN[ga]; h++)
            if (natn[ga][h] == gb) Port_sum += Port_element(ga, gb, i, j);
          PORT_REQUIRE(Port_local[jl*na_rows + il] == Port_sum);
          jl++;
        }
      il++;
    }
}

/* Both matrix cases use the orbital count of the same distributed atoms.
 * The collinear case also checks the first orbital of each atom. */
static int Port_distributed(int Port_kind, int Port_me, int Port_size, int *Port_first)
{
  int ga, Port_orbitals = 0;
  Port_set_cluster(Port_kind, Port_me, Port_size);
  for (ga=1; ga<=atomnum; ga++) {
    if (Port_first) Port_first[ga] = Port_orbitals + 1;
    Port_orbitals += Port_sys.widths[ga];
  }
  return Port_orbitals;
}

/* One cluster calculation's allocation, its two distributed matrices and the
 * release, with everything recorded in between. */
static void Port_distributed_col(const int *Port_first, int Port_orbitals)
{
  double ****Port_channels[4];
  int Port_k, spin, Port_local;
  for (Port_k=0; Port_k<4; Port_k++) Port_channels[Port_k] = Port_sys.atoms;
  H = Port_channels;
  List_YOUSO[1] = atomnum + 3;
  List_YOUSO[23] = 4;
  Port_record_start();
  Allocate_Free_Cluster_Col(0);
  Allocate_Free_Cluster_Col(1);
  Port_check_allocated(Port_first, Port_orbitals);
  Port_local = na_rows*na_cols;
  for (Port_k=0; Port_k<List_YOUSO[1]; Port_k++) MP[Port_k] = PORT_UNSET;
  Overlap_Cluster_Ss(Port_sys.atoms, Ss_Re, MP, myworld1);
  Port_d("Overlap_Cluster_Ss", Ss_Re, Port_local);
  Port_i(" MP", MP, List_YOUSO[1]);
  Port_check_scattered(Ss_Re, Port_first);
  for (Port_k=0; Port_k<List_YOUSO[1]; Port_k++)
    PORT_REQUIRE(MP[Port_k] == (Port_k>=1 && Port_k<=atomnum ? Port_first[Port_k] : PORT_UNSET));
  /* A rank writes the matrix of its own spin alone; for the other spins the
   * first round shows the untouched matrix and the second passes NULL. */
  for (spin=0; spin<=SpinP_switch; spin++) {
    for (Port_k=0; Port_k<Port_local; Port_k++) Hs_Re[Port_k] = PORT_UNSET_VALUE;
    Hamiltonian_Cluster_Hs(Port_sys.atoms, Hs_Re, MP, spin, myworld1);
    printf("Hamiltonian_Cluster_Hs spin=%d", spin);
    Port_d("", Hs_Re, Port_local);
    if (spin == myworld1) Port_check_scattered(Hs_Re, Port_first);
    else for (Port_k=0; Port_k<Port_local; Port_k++) PORT_REQUIRE(Hs_Re[Port_k] == PORT_UNSET_VALUE);
  }
  for (spin=0; spin<=SpinP_switch; spin++)
    Hamiltonian_Cluster_Hs(Port_sys.atoms, spin==myworld1 ? Hs_Re : NULL, MP, spin, myworld1);
  Port_check_scattered(Hs_Re, Port_first);
  Allocate_Free_Cluster_Col(2);
  Port_record_stop();
}

/* No atoms: Overlap_Cluster_Ss and Hamiltonian_Cluster_Hs with NULL matrices. */
static void Port_distributed_empty(int Port_me, int Port_size)
{
  int MP[PORT_CELLS];
  Port_unset(MP);
  np_rows = Port_size; np_cols = 1; my_prow = Port_me; my_pcol = 0;
  nblk = 1; na_rows = na_cols = 0;
  Port_record_start();
  Overlap_Cluster_Ss(Port_sys.atoms, NULL, MP, 0);
  Hamiltonian_Cluster_Hs(Port_sys.atoms, NULL, MP, 0, 0);
  Hamiltonian_Cluster_Hs(Port_sys.atoms, NULL, MP, 1, 0);
  Port_record_stop();
  Port_still_unset(MP, 0);
}

/* Allocate_Free_Cluster_Col calls PrintMemory in the first allocation of the
 * process alone, so its line for PDM1 needs a run that starts with
 * cal_partial_charge=1. */
static int Port_partial_first;

static void Port_cluster_distributed(int Port_me, int Port_size)
{
  static const int Port_spins[] = {0, 1, 3};
  int Port_kind, Port_s, Port_p;
  for (Port_kind=0; Port_kind<5; Port_kind++) {
    int Port_first[PORT_ATOMS] = {0};
    int Port_orbitals = Port_distributed(Port_kind, Port_me, Port_size, Port_first);
    if (atomnum==0) {
      Port_distributed_empty(Port_me, Port_size);
      continue;
    }
    for (Port_s=0; Port_s<PORT_RUNS(Port_spins); Port_s++)
      for (Port_p=0; Port_p<2; Port_p++) {
        SpinP_switch = Port_spins[Port_s];
        cal_partial_charge = Port_partial_first ? 1-Port_p : Port_p;
        printf("kind=%d SpinP_switch=%d cal_partial_charge=%d\n", Port_kind, SpinP_switch, cal_partial_charge);
        Port_distributed_col(Port_first, Port_orbitals);
      }
  }
}

/* One file of PrintMemory per rank, or none with memoryusage_fileout=0. */
static void Port_case_distributed(const char *Port_variant)
{
  static char Port_memory[64];
  Port_partial_first = !strcmp(Port_variant, "partial-first");
  memoryusage_fileout = strcmp(Port_variant, "no-memory-file") != 0;
  sprintf(Port_memory, "Port_memory_%d.txt", Port_rank);
  PrintMemory(Port_memory, 0, "init");
  Port_in_both_orders(Port_cluster_distributed);
  PrintMemory(Port_memory, 0, "sum");
}

/* ---- spin blocks on the doubled grid -------------------------------------- */

/* The same external test entry as in Port_source_variants_observer.c. */
__typeof__(Hamiltonian_Cluster_NC_Hs2) Port_Hamiltonian_NC_Hs2_Hamiltonian_NC_Hs2;

/* Reassemble only the received matrix with the observer's grid iterator.
 * Check its block symmetries independently of the sender's index conversion. */
static void Port_check_spinor(MPI_Comm Port_comm, const dcomplex *Port_out, int Port_overlap)
{
  int ig, jg, il, jl;
  if (n2==0) return;
  double Port_whole[n2][n2][2];
  memset(Port_whole, 0, sizeof(Port_whole));
  PORT_FOR_LOCAL(jg, jl, n2, nblk2, my_pcol2, np_cols2)
    PORT_FOR_LOCAL(ig, il, n2, nblk2, my_prow2, np_rows2) {
      dcomplex z = Port_out[jl*na_rows2+il];
      Port_whole[ig][jg][0] = z.r;
      Port_whole[ig][jg][1] = z.i;
    }
  MPI_Allreduce(MPI_IN_PLACE, Port_whole, 2*n2*n2, MPI_DOUBLE, MPI_SUM, Port_comm);
  for (ig=0; ig<n; ig++)
    for (jg=0; jg<n; jg++) {
      const double *a = Port_whole[ig][jg], *b = Port_whole[ig+n][jg+n];
      const double *u = Port_whole[ig][jg+n], *v = Port_whole[jg+n][ig];
      PORT_REQUIRE(a[0]>0 && b[0]>0);
      if (Port_overlap) {
        PORT_REQUIRE(a[0]==b[0] && a[1]==b[1]);
        PORT_REQUIRE(u[0]==0 && u[1]==0 && v[0]==0 && v[1]==0);
      }
      else {
        PORT_REQUIRE(u[0]>0 && u[1]!=0 && u[0]==v[0] && u[1]==-v[1]);
      }
    }
}

static void Port_spinor_matrices(MPI_Comm Port_comm, int Port_size, int Port_band_only, int Port_pad)
{
  enum { Port_cluster_h, Port_variant_h, Port_cluster_s, Port_band_h, Port_band_s };
  static const char *const Port_names[] = {
    "Hamiltonian_Cluster_NC_Hs2", "Hamiltonian_NC_Hs2", "Overlap_Cluster_NC_Ss2",
    "Hamiltonian_Band_NC_Hs2", "Overlap_Band_NC_Ss2"
  };
  const dcomplex Port_guard = {PORT_UNSET_VALUE, -PORT_UNSET_VALUE};
  int Port_in = na_rows*na_cols, Port_count = na_rows2*na_cols2;
  int k, b, op;
  double real[4][Port_in+2], imag[4][Port_in+2];
  dcomplex z[4][Port_in+2], out[Port_count+2];

  /* 11, 22, 12 and S. Every rank and local slot has its own exact values.
   * The planar and complex inputs also serve as checks on each other. */
  for (b=0; b<4; b++) {
    for (k=0; k<Port_in+2; k++) {
      double tag = 1 + k + 1024*(b + 4*Port_rank);
      z[b][k] = k==0 || k==Port_in+1 ? Port_guard : (dcomplex){tag, (k%2 ? 1 : -1)*(tag+0.25)};
      real[b][k] = z[b][k].r;
      imag[b][k] = z[b][k].i;
    }
    Port_z(" input", z[b], Port_in+2);
  }

  for (op=Port_band_only ? Port_band_h : Port_cluster_h; op<=Port_band_s; op++) {
    for (k=0; k<Port_count+2; k++) out[k] = Port_guard;
    Port_sizes_sent = Port_sizes_received = 0;
    Port_spinor_comm = &Port_comm;
    Port_record_start();
    switch (op) {
      case Port_cluster_h:
      case Port_variant_h:
        (op==Port_cluster_h ? Hamiltonian_Cluster_NC_Hs2 : Port_Hamiltonian_NC_Hs2_Hamiltonian_NC_Hs2)(
            real[0]+1, real[1]+1, real[2]+1, imag[0]+1, imag[1]+1, imag[2]+1, out+1);
        break;
      case Port_cluster_s:
        Overlap_Cluster_NC_Ss2(real[3]+1, out+1);
        break;
      case Port_band_h:
        Hamiltonian_Band_NC_Hs2(z[0]+1, z[1]+1, z[2]+1, out+1, Port_comm);
        break;
      case Port_band_s:
        Overlap_Band_NC_Ss2(z[3]+1, out+1, Port_comm);
        break;
    }
    Port_record_stop();
    Port_spinor_comm = NULL;
    PORT_REQUIRE(Port_sizes_sent==Port_size-1 && Port_sizes_received==Port_size-1);
    Port_z(Port_names[op], out, Port_count+2);
    for (b=0; b<4; b++)
      for (k=0; k<Port_in+2; k++)
        PORT_REQUIRE(real[b][k]==z[b][k].r && imag[b][k]==z[b][k].i);
    for (k=0; k<Port_count+2; k++) {
      if (k==0 || k==Port_count+1 || (Port_pad && k>Port_count-na_rows2 && op==Port_variant_h))
        PORT_REQUIRE(out[k].r==Port_guard.r && out[k].i==Port_guard.i);
      else if (Port_pad && k>Port_count-na_rows2)
        PORT_REQUIRE(out[k].r==0 && out[k].i==0);
      else
        PORT_REQUIRE(out[k].r!=Port_guard.r && out[k].i!=Port_guard.i);
    }
    Port_check_spinor(Port_comm, out+1, op==Port_cluster_s || op==Port_band_s);
  }
}

static void Port_spinor_grids(MPI_Comm Port_comm, int Port_band_only)
{
  /* The empty system sends no data. For kind 2 only rank zero has input,
   * while several ranks receive. Kind 4 has a spare local output column:
   * only the alternative Hamiltonian leaves its initial values in place. */
  static const int Port_blocksizes[][2] = {{1,3}, {1,1}, {8,2}, {2,4}, {3,5}};
  int Port_me, Port_size, kind;
  MPI_Comm_rank(Port_comm, &Port_me);
  MPI_Comm_size(Port_comm, &Port_size);
  SpinP_switch = 3;
  for (kind=0; kind<PORT_RUNS(Port_blocksizes); kind++) {
    n = Port_distributed(kind, Port_me, Port_size, NULL);
    n2 = 2*n;
    nblk = Port_blocksizes[kind][0];
    nblk2 = Port_blocksizes[kind][1];
    np_cols = kind==0 ? Port_size : 1;
    if (kind==3 && Port_size%2==0) np_cols = Port_size/2;
    np_rows = Port_size/np_cols;
    np_rows2 = np_cols;
    np_cols2 = np_rows;
    my_prow = Port_me/np_cols;
    my_pcol = Port_me%np_cols;
    my_prow2 = Port_me/np_cols2;
    my_pcol2 = Port_me%np_cols2;
    na_rows = Port_owned(n, nblk, my_prow, np_rows);
    na_cols = Port_owned(n, nblk, my_pcol, np_cols);
    na_rows2 = Port_owned(n2, nblk2, my_prow2, np_rows2);
    na_cols2 = Port_owned(n2, nblk2, my_pcol2, np_cols2) + (kind==4);
    printf("spinor kind=%d band_only=%d rank=%d/%d n=%d blocks=%d,%d grid=%dx%d -> %dx%d local=%dx%d -> %dx%d\n",
           kind, Port_band_only, Port_me, Port_size, n, nblk, nblk2, np_rows, np_cols, np_rows2, np_cols2,
           na_rows, na_cols, na_rows2, na_cols2);
    Port_spinor_matrices(Port_comm, Port_size, Port_band_only, kind==4);
  }
}

static void Port_cluster_spinor(int Port_me, int Port_size)
{
  MPI_Comm Port_band;
  Port_spinor_grids(mpi_comm_level1, 0);
  /* Keep mpi_comm_level1 intact while the band calls use reversed subgroups. */
  MPI_Comm_split(mpi_comm_level1, Port_me%2, Port_size-1-Port_me, &Port_band);
  Port_spinor_grids(Port_band, 1);
  MPI_Comm_free(&Port_band);
}

/* ---- openmx_common.c ----------------------------------------------------------- */

/* Characters as they are, other bytes by their numbers. */
static void Port_text(const char *Port_label, const char *Port_v, int Port_n)
{
  int Port_k;
  printf("%s[%d] ", Port_label, Port_n);
  for (Port_k=0; Port_k<Port_n; Port_k++)
    if (Port_v[Port_k] >= ' ' && Port_v[Port_k] <= '~') printf("%c", Port_v[Port_k]);
    else printf("<%d>", Port_v[Port_k]);
  printf("\n");
}

/* Both signs of zero, the smallest number, both sides of the threshold 1e-30
 * of Cabs and Csqrt, and numbers whose squares overflow. The squares of the
 * first PORT_NOTHING are zero: RCdiv divides by zero if both parts are. */
#define PORT_NOTHING 3
static const double Port_numbers[] = {0.0, -0.0, 5e-324, 9e-31, -9e-31, 1e-30, -1e-30, 0.3, -0.7, 2.5, -4.0, 3e150, -1e200};
static const double Port_factors[] = {0.0, 1.0, -2.5};

static void Port_case_complex(void)
{
  dcomplex a, b, c;
  double x;
  int Port_j, Port_k, Port_f;
  for (Port_j=0; Port_j<PORT_RUNS(Port_numbers); Port_j++)
    for (Port_k=0; Port_k<PORT_RUNS(Port_numbers); Port_k++) {
      a.r = Port_numbers[Port_j]; a.i = Port_numbers[Port_k];
      b.r = Port_value(Port_j); b.i = Port_value(Port_k + 50);
      printf("Cabs(%a,%a) = %a\n", a.r, a.i, Cabs(a));
      c = Csqrt(a); Port_z(" Csqrt", &c, 1);
      for (Port_f=0; Port_f<PORT_RUNS(Port_factors); Port_f++) {
        x = Port_factors[Port_f];
        c = RCadd(x, a); Port_z(" RCadd", &c, 1);
        c = RCsub(x, a); Port_z(" RCsub", &c, 1);
        c = CRC(a, x, b); Port_z(" CRC", &c, 1);
        if (Port_j < PORT_NOTHING && Port_k < PORT_NOTHING) continue;
        c = RCdiv(x, a); Port_z(" RCdiv", &c, 1);
      }
      Cswap(&a, &b);
      Port_z(" Cswap a", &a, 1);
      Port_z(" Cswap b", &b, 1);
    }
}

/* One x of asbessel for every n that it serves and one below them, for which
 * it leaves sbe as it is. */
static void Port_bessel(double x)
{
  double sbe[3];
  int n;
  for (n=-1; n<=6; n++) {
    sbe[0] = sbe[1] = sbe[2] = PORT_UNSET_VALUE;
    asbessel(n, x, sbe);
    printf("asbessel(%d,%a)", n, x);
    Port_d("", sbe, 3);
  }
}

static void Port_bessel_unsupported(void)
{
  double sbe[2];
  asbessel(7, 1.0, sbe);
}

static void Port_spline(double r, double r1, double rcut, double g, double dg)
{
  double value[3] = {PORT_UNSET_VALUE, PORT_UNSET_VALUE, PORT_UNSET_VALUE};
  spline3(r, r1, rcut, g, dg, value);
  printf("spline3(%a,%a,%a,%a,%a)", r, r1, rcut, g, dg);
  Port_d("", value, 3);
}

static void Port_copy(const char *Port_from)
{
  char name1[YOUSO10], name2[YOUSO10];
  memset(name1, '#', YOUSO10);
  strcpy(name2, Port_from);
  chcp(name1, name2);
  Port_text("chcp name1", name1, YOUSO10);
  PORT_REQUIRE(!strcmp(name2, Port_from));
}

static void Port_case_common(void)
{
  static const double Port_x[] = {1e-3, 0.4, 1.0, PI, 7.5, 40.0, -2.0};
  static const double Port_pairs[][2] = {{1.0, 2.0}, {2.0, 1.0}, {3.0, 3.0}, {0.0, -0.0}, {-0.0, 0.0},
                                         {NAN, 1.0}, {1.0, NAN}, {-INFINITY, INFINITY}};
  static const int Port_nu[] = {-2147483647-1, -3, -1, 0, 1, 7};
  /* For another N0 above 4 the original looks past the end of N[5] for a
   * number that is not smaller: N[4] is the largest power of two that is not
   * larger than N0 (0 below 8). */
  static const int Port_N0[] = {-3, 0, 4, 8, 16, 1024, 1 << 29};
  char Port_long[YOUSO10];
  int Port_k;
  Port_case_complex();
  for (Port_k=0; Port_k<PORT_RUNS(Port_x); Port_k++) {
    Port_bessel(Port_x[Port_k]);
    Port_spline(Port_x[Port_k], 0.25, 3.0, Port_value(Port_k), Port_value(Port_k + 9));
    Port_spline(-0.5, Port_x[Port_k], 0.6, -1.5, Port_x[Port_k]);
  }
  for (Port_k=0; Port_k<PORT_RUNS(Port_pairs); Port_k++)
    printf("smallest(%a,%a) = %a\n", Port_pairs[Port_k][0], Port_pairs[Port_k][1],
           smallest(Port_pairs[Port_k][0], Port_pairs[Port_k][1]));
  for (Port_k=0; Port_k<PORT_RUNS(Port_nu); Port_k++) printf("isgn(%d) = %a\n", Port_nu[Port_k], isgn(Port_nu[Port_k]));
  for (Port_k=0; Port_k<PORT_RUNS(Port_N0); Port_k++) printf("AproxFactN = %d\n", AproxFactN(Port_N0[Port_k]));
  srand(27);
  for (Port_k=0; Port_k<20; Port_k++) printf("rnd0to1 = %a\n", rnd0to1());
  memset(Port_long, 'x', YOUSO10);
  Port_long[YOUSO10-1] = '\0';
  Port_copy("");
  Port_copy("./work/Methane.dat");
  Port_copy(Port_long);
}

/* Divisions by zero. */
static void Port_case_common_singular(void)
{
  dcomplex a, c;
  int Port_j, Port_k, Port_f;
  for (Port_j=0; Port_j<PORT_NOTHING; Port_j++)
    for (Port_k=0; Port_k<PORT_NOTHING; Port_k++)
      for (Port_f=0; Port_f<PORT_RUNS(Port_factors); Port_f++) {
        a.r = Port_numbers[Port_j]; a.i = Port_numbers[Port_k];
        c = RCdiv(Port_factors[Port_f], a);
        printf("RCdiv(%a,(%a,%a))", Port_factors[Port_f], a.r, a.i);
        Port_z("", &c, 1);
      }
  Port_bessel(0.0);
  /* r1=rcut with g and dg of opposite signs: a0 is the only NaN in value[0].
   * Otherwise a1 is one too, and the sum of two NaNs has the sign of either, as
   * the compiler orders the operands. */
  Port_spline(0.5, 0.75, 0.75, 1.0, -2.0);
}

/* ---- a matrix in one array: inverse_LU of openmx_common.c and
 *      LU_Zinverse_Ozaki of Lapack_LU_inverse.c ------------------------------------ */

/* The size of a run is the number of cells behind the matrix that have to stay
 * as they are. inverse_LU exchanges rows and reports a singular matrix;
 * LU_Zinverse_Ozaki does neither (zero pivots apart, as above). */
static const Port_inverse_run Port_flat_real[] = {
  {1, 2, 0}, {2, 2, 0}, {3, 2, 3}, {4, 2, 1}, {6, 2, 0}, {2, 2, 4}, {4, 2, 4}, {1, 2, 1}, {2, 2, 2}
};
static const Port_inverse_run Port_flat_complex[] = {
  {-1, 2, 0}, {0, 2, 0}, {1, 2, 0}, {2, 2, 0}, {3, 2, 0}, {6, 2, 0}, {2, 2, 4}, {4, 2, 4}
};
static const Port_inverse_run Port_flat_singular[] = {{1, 2, 1}, {2, 2, 1}, {3, 2, 2}, {4, 2, 3}};

static void Port_case_flat(int Port_parts, const Port_inverse_run *Port_inverse_runs, int Port_runs)
{
  double A[2*36 + 2];
  int Port_r, Port_k, Port_e, n, Port_kind;
  for (Port_r=0; Port_r<Port_runs; Port_r++) {
    n = Port_inverse_runs[Port_r].n;
    Port_kind = Port_inverse_runs[Port_r].kind;
    for (Port_k=0; Port_k<Port_parts*n*n; Port_k++) {
      Port_e = Port_k/Port_parts;
      A[Port_k] = Port_matrix_entry(Port_kind, n-1, Port_e/n, Port_e%n, Port_k%Port_parts);
    }
    for ( ; Port_k<Port_parts*n*n+Port_inverse_runs[Port_r].size; Port_k++) A[Port_k] = PORT_UNSET_VALUE;
    if (Port_parts==1) {
      inverse_LU(n, A);
      printf("inverse_LU n=%d kind=%d", n, Port_kind);
    }
#ifndef PORT_COMMON_MAIN
    else printf("LU_Zinverse_Ozaki n=%d kind=%d returns %d", n, Port_kind, LU_Zinverse_Ozaki(n, (dcomplex*)A));
#endif
    Port_d("", A, Port_k);
  }
}

/* ---- lapack_dstedc3.c, lapack_dstegr3.c, lapack_dstevx3.c ------------------------ */

/* Kinds of a tridiagonal matrix: 0 general, 1 a multiple of the unit matrix,
 * 2 two equal halves without an element between them, 3 Wilkinson's matrix,
 * whose larger eigenvalues are nearly equal in pairs. */
typedef struct { int N, EVmax, csize, kind; } Port_tridiagonal_run;
static const Port_tridiagonal_run Port_tridiagonal_runs[] = {
  {1, 1, 2, 0}, {2, 1, 3, 0}, {3, 3, 4, 0}, {6, 2, 9, 1}, {8, 8, 9, 2}, {21, 5, 22, 3}, {40, 40, 41, 0}, {40, 7, 45, 2}
};
/* An argument that LAPACK rejects, for each of the three routines. */
static const Port_tridiagonal_run Port_tridiagonal_invalid[] = {{0, 0, 1, 0}, {0, 0, 1, 0}, {3, 0, 4, 0}};

static void Port_tridiagonal(int Port_routine, Port_tridiagonal_run Port_run)
{
  static const char *Port_names[] = {"lapack_dstedc3", "lapack_dstegr3", "lapack_dstevx3"};
  int N = Port_run.N, csize = Port_run.csize, Port_k, Port_e;
  double *D = malloc(sizeof(double)*(N+2)), *E = malloc(sizeof(double)*(N+2)), *W = malloc(sizeof(double)*(N+2));
  double *ev = malloc(sizeof(double)*(N+2)*csize);
  for (Port_k=0; Port_k<(N+2)*csize; Port_k++) ev[Port_k] = PORT_UNSET_VALUE;
  for (Port_k=0; Port_k<N+2; Port_k++) D[Port_k] = E[Port_k] = W[Port_k] = PORT_UNSET_VALUE;
  for (Port_k=0; Port_k<N; Port_k++) {
    Port_e = Port_run.kind==2 ? Port_k%(N/2) : Port_k;
    D[Port_k] = Port_run.kind==1 ? 0.75 : Port_run.kind==3 ? fabs(Port_k - 0.5*(N-1)) : Port_value(3*Port_e);
    if (Port_k < N-1)
      E[Port_k] = Port_run.kind==1 || (Port_run.kind==2 && Port_k==N/2-1) ? 0.0 :
                  Port_run.kind==3 ? 1.0 : Port_value(5*Port_e + 2);
  }
  if (Port_routine==0) lapack_dstedc3(N, D, E, W, ev, csize);
  if (Port_routine==1) lapack_dstegr3(N, Port_run.EVmax, D, E, W, ev, csize);
  if (Port_routine==2) lapack_dstevx3(N, Port_run.EVmax, D, E, W, ev, csize);
  printf("%s N=%d EVmax=%d csize=%d kind=%d\n", Port_names[Port_routine], N, Port_run.EVmax, csize, Port_run.kind);
  Port_d(" D", D, N+2);
  Port_d(" E", E, N+2);
  Port_d(" W", W, N+2);
  Port_d(" ev", ev, (N+2)*csize);
  free(D); free(E); free(W); free(ev);
}

static void Port_case_tridiagonal(void)
{
  int Port_routine, Port_r;
  for (Port_routine=0; Port_routine<3; Port_routine++)
    for (Port_r=0; Port_r<PORT_RUNS(Port_tridiagonal_runs); Port_r++)
      Port_tridiagonal(Port_routine, Port_tridiagonal_runs[Port_r]);
}

/* ---- input_stringv of Inputtools.c ------------------------------------------------ */

static void Port_case_input_stringv(void)
{
  static const char Port_input[] =
    "\n# System.Name in a comment\nSystem.Name   Port unit \t harness\nTwo.Tokens one\nShort\n"
    "\tTabbed\tfirst\t second\t third\nSAME.KEY same.key found\nLast.Key end";
  /* The key and the number of the strings. After "" (the blank first line) one
   * character is passed over; "same.key" is not the first word of its line as
   * it is written there. A key that its line writes in another way only is
   * sought beyond the null pointer of strstr. */
  static const struct { const char *key; int nret; } Port_keys[] = {
    {"System.Name", 1}, {"System.Name", 3}, {"System.Name", 0}, {"System.Nome", 2}, {"Two.Tokens", 1}, {"Two.Tokens", 2},
    {"Short", 1}, {"Short ", 1}, {"Absent", 2}, {"Tabbed", 2}, {"Tabbed", 3}, {"same.key", 1}, {"", 0}, {"", 1}, {"Last.Key", 1}
  };
  char Port_strings[4][16], *ret[4], *defval[4] = {"default 0", "default 1", "", "default 3"};
  int Port_k, Port_s, Port_returned;
  FILE *Port_file = fopen("Port_input.txt", "w");
  fputs(Port_input, Port_file);
  fclose(Port_file);
  printf("input_open %d\n", input_open("Port_input.txt"));
  for (Port_k=0; Port_k<PORT_RUNS(Port_keys); Port_k++) {
    memset(Port_strings, '#', sizeof(Port_strings));
    for (Port_s=0; Port_s<4; Port_s++) ret[Port_s] = Port_strings[Port_s];
    Port_returned = input_stringv(Port_keys[Port_k].key, Port_keys[Port_k].nret, ret, defval);
    printf("input_stringv(%s,%d) returns %d, errors %d\n", Port_keys[Port_k].key, Port_keys[Port_k].nret,
           Port_returned, input_errorCount());
    for (Port_s=0; Port_s<4; Port_s++) Port_text(" ret", Port_strings[Port_s], 16);
  }
  printf("input_close %d\n", input_close());
}

/* ---- malloc_multidimarray.c -------------------------------------------------------- */

static void Port_case_multidimarray(void)
{
  static char *Port_types[] = {"double", "DComplex", "Float", "INT", "char"};
  static int Port_sizes[][4] = {{3, 2, 4, 2}, {2, 0, 1, 1}};
  int Port_t, Port_s, N;
  for (Port_t=0; Port_t<PORT_RUNS(Port_types); Port_t++)
    for (Port_s=0; Port_s<PORT_RUNS(Port_sizes); Port_s++)
      for (N=1; N<=4; N++) {
        printf("malloc_multidimarray(%s,%d) sizes %d\n", Port_types[Port_t], N, Port_s);
        Port_record_start();
        free_multidimarray(malloc_multidimarray(Port_types[Port_t], N, Port_sizes[Port_s]), N, Port_sizes[Port_s]);
        Port_record_stop();
      }
}

static void Port_case_multidimarray_unsupported(void)
{
  int size[] = {2, 3};
  Port_ends = 1;
  malloc_multidimarray("long", 2, size);
  printf("malloc_multidimarray returned\n");
}

/* ---- Pot_NeutralAtom.c ---------------------------------------------------------------- */

static void Port_case_neutral_atom(void)
{
  static double Port_cut[2] = {3.0, 4.5};
  static int Port_cells[PORT_ATOMS][PORT_ATOMS], *Port_cell_rows[PORT_ATOMS];
  static const double Port_offsets[] = {0.0, 0.002, 0.4, 1.7, 2.6, 30.0};
  int ct_AN, h_AN, Port_k;
  Port_set_vps();
  Port_set_cluster(4, 0, 1);
  Spe_Atom_Cut1 = Port_cut;
  PORT_ROWS(Spe_Vna, 2, 47);
  for (Port_k=0; Port_k<2; Port_k++) Port_radial(Spe_Vna[Port_k], Spe_Num_Mesh_VPS[Port_k], 300*Port_k, 0.05);
  PORT_ROWS(atv, 3, 4);
  PORT_ROWS(Gxyz, PORT_ATOMS, 4);
  ncn = Port_cell_rows;
  for (Port_k=1; Port_k<=3; Port_k++) {
    atv[0][Port_k] = 0.0;
    atv[1][Port_k] = 2.0*Port_value(Port_k);
    atv[2][Port_k] = -atv[1][Port_k];
  }
  for (ct_AN=1; ct_AN<=atomnum; ct_AN++) {
    Port_cell_rows[ct_AN] = Port_cells[ct_AN];
    WhatSpecies[ct_AN] = ct_AN%2;
    for (h_AN=0; h_AN<=FNAN[ct_AN]; h_AN++) Port_cells[ct_AN][h_AN] = (ct_AN+h_AN)%3;
    for (Port_k=1; Port_k<=3; Port_k++) Gxyz[ct_AN][Port_k] = 1.5*Port_value(10*ct_AN + Port_k);
  }
  for (ct_AN=1; ct_AN<=atomnum; ct_AN++)
    for (Port_k=0; Port_k<PORT_RUNS(Port_offsets); Port_k++)
      printf("Pot_NeutralAtom(%d,%d) = %a\n", ct_AN, Port_k,
             Pot_NeutralAtom(ct_AN, Gxyz[ct_AN][1] + Port_offsets[Port_k], Gxyz[ct_AN][2] - 0.5*Port_offsets[Port_k],
                             Gxyz[ct_AN][3] + 0.25*Port_offsets[Port_k]));
}

/* ---- limit_c6 of DFTD3vdW_init.c, getStress of MD_pac.c, Free_Arrays.c, Set_OLP_p.c ---- */

static void Port_case_small(void)
{
  static const double Port_volumes[] = {1.0, 331.7, -0.25, 0.0};
  int Port_k, al, be;
  Port_case_limit_c6();
  for (Port_k=0; Port_k<9; Port_k++) Stress_Tensor[Port_k] = Port_value(Port_k + 3);
  for (Port_k=0; Port_k<PORT_RUNS(Port_volumes); Port_k++)
    for (al=1; al<=3; al++)
      for (be=1; be<=3; be++)
        printf("getStress(%d,%d,%a) = %a\n", al, be, Port_volumes[Port_k], getStress(al, be, Port_volumes[Port_k]));
  Port_d("Stress_Tensor", Stress_Tensor, 9);
  /* Free_Arrays(0) releases the arrays of a whole run. */
  Port_record_start();
  Free_Arrays(1);
  Free_Arrays(2);
  array1();
  Port_record_stop();
  printf("Set_OLP_p = %a\n", Set_OLP_p(NULL));
  /* A file that cannot be opened. */
  memoryusage_fileout = 1;
  PrintMemory("absent/memory", 0, "init");
}

/* ---- elpa1.f90 -------------------------------------------------------------------------- */

/* Public procedures of the module ELPA1 (GNU Fortran ABI: the lengths of the
 * characters follow). A complex matrix is passed as pairs of numbers. */
typedef void Port_elpa1_square(int *na, double *a, int *lda, int *nblk, int *mpi_comm_rows, int *mpi_comm_cols);
typedef void Port_elpa1_product(char *uplo_a, char *uplo_c, int *na, int *ncb, double *a, int *lda, double *b, int *ldb,
                                int *nblk, int *mpi_comm_rows, int *mpi_comm_cols, double *c, int *ldc, size_t, size_t);
Port_elpa1_square __elpa1_MOD_cholesky_real, __elpa1_MOD_cholesky_complex, __elpa1_MOD_invert_trm_real,
                  __elpa1_MOD_invert_trm_complex;
Port_elpa1_product __elpa1_MOD_mult_at_b_real, __elpa1_MOD_mult_ah_b_complex;

static const struct { const char *name; Port_elpa1_square *routine; int parts; } Port_squares[] = {
  {"cholesky_real", __elpa1_MOD_cholesky_real, 1}, {"cholesky_complex", __elpa1_MOD_cholesky_complex, 2},
  {"invert_trm_real", __elpa1_MOD_invert_trm_real, 1}, {"invert_trm_complex", __elpa1_MOD_invert_trm_complex, 2}
};
static int Port_comm_rows, Port_comm_cols;

/* The ranks as a grid of np_rows x np_cols, with the communicators of a column
 * (its rows) and of a row (its columns), for every such grid in turn. */
static void Port_on_grids(void (*Port_elpa1_case)(void))
{
  MPI_Comm Port_column, Port_row;
  for (np_cols=1; np_cols<=Port_nproc; np_cols++) {
    if (Port_nproc%np_cols != 0) continue;
    np_rows = Port_nproc/np_cols;
    my_prow = Port_rank/np_cols;
    my_pcol = Port_rank%np_cols;
    printf("grid %dx%d at %d,%d\n", np_rows, np_cols, my_prow, my_pcol);
    Port_split_grid(&Port_column, &Port_row, &Port_comm_rows, &Port_comm_cols);
    Port_elpa1_case();
    PORT_REQUIRE(Port_comm_rows==MPI_Comm_c2f(Port_column) && Port_comm_cols==MPI_Comm_c2f(Port_row));
    MPI_Comm_free(&Port_column);
    MPI_Comm_free(&Port_row);
  }
}

/* The local part, in columns of ld elements, of a matrix of na rows whose
 * columns are those of Port_matrix_entry from Port_first on. The cells below it
 * and those of a column behind it are unset. */
static double *Port_local_matrix(int Port_kind, int Port_parts, int na, int Port_first, int Port_cols, int ld,
                                 int *Port_count)
{
  int ig, jg, il, jl, Port_k;
  double *Port_matrix;
  *Port_count = Port_parts*ld*(Port_owned(Port_cols, nblk, my_pcol, np_cols)+1);
  Port_matrix = malloc(sizeof(double)*(*Port_count));
  for (Port_k=0; Port_k<*Port_count; Port_k++) Port_matrix[Port_k] = PORT_UNSET_VALUE;
  PORT_FOR_LOCAL(jg, jl, Port_cols, nblk, my_pcol, np_cols)
    PORT_FOR_LOCAL(ig, il, na, nblk, my_prow, np_rows)
      for (Port_k=0; Port_k<Port_parts; Port_k++)
        Port_matrix[Port_parts*(jl*ld+il)+Port_k] = Port_matrix_entry(Port_kind, na-1, ig, Port_first+jg, Port_k);
  return Port_matrix;
}

/* cholesky_* and invert_trm_* read the upper triangle alone; the lower one holds
 * other numbers. */
static void Port_elpa1_squares(void)
{
  /* na, nblk, the rows of a below the local ones and the kind of the matrix.
   * PORT_TILES: one tile of cholesky_* (128 for each process along the longer
   * side of the grid) and two rows more, for grids up to 2x2. For nblk=-1 the
   * loop over the blocks has no trip; one process alone holds the matrix then. */
  enum { PORT_TILES = -1000 };
  static const int Port_shapes[][4] = {
    {-2, 1, 0, 0}, {0, 1, 0, 0}, {0, 4, 1, 0}, {3, -1, 0, 0}, {1, 1, 0, 0}, {2, 1, 0, 4}, {5, 1, 1, 0}, {7, 2, 0, 0},
    {8, 4, 2, 0}, {3, 16, 1, 0}, {33, 3, 1, 0}, {PORT_TILES, 16, 1, 0}
  };
  int Port_s, Port_r, Port_count, na, lda;
  double *a;
  for (Port_s=0; Port_s<PORT_RUNS(Port_shapes); Port_s++)
    for (Port_r=0; Port_r<PORT_RUNS(Port_squares); Port_r++) {
      na = Port_shapes[Port_s][0];
      nblk = Port_shapes[Port_s][1];
      if (nblk<0 && Port_nproc>1) continue;
      if (na==PORT_TILES) {
        if (np_rows>2 || np_cols>2 || Port_r>1) continue;
        na = 128*(np_rows>np_cols ? np_rows : np_cols) + 2;
      }
      lda = Port_owned(na, nblk, my_prow, np_rows) + Port_shapes[Port_s][2];
      if (lda==0) lda = 1;
      a = Port_local_matrix(Port_shapes[Port_s][3], Port_squares[Port_r].parts, na, 0, na, lda, &Port_count);
      Port_squares[Port_r].routine(&na, a, &lda, &nblk, &Port_comm_rows, &Port_comm_cols);
      printf("%s na=%d nblk=%d lda=%d", Port_squares[Port_r].name, na, nblk, lda);
      Port_d("", a, Port_count);
      free(a);
    }
}

static void Port_elpa1_products(void)
{
  /* na, ncb and nblk. PORT_WIDE: 257 rows for each process of a column, from
   * which on more columns are multiplied at once. One process alone holds the
   * matrices for a negative nblk. PORT_FIRST_ROW, as nblk: only the first row of
   * the grid has rows, and in the turns of the other rows the original passes 0
   * as LDC, which dgemm and zgemm refuse. */
  enum { PORT_WIDE = -1000, PORT_FIRST_ROW = 16 };
  static const int Port_shapes[][3] = {
    {-2, 2, 1}, {0, 2, 1}, {3, -1, 1}, {3, 2, -1}, {3, 2, -40}, {3, 1, 1}, {5, 0, 1}, {3, 2, PORT_FIRST_ROW}, {9, 12, 2},
    {13, 5, 4}, {140, 3, 1}, {PORT_WIDE, 2, 32}
  };
  static char Port_uplo[] = "NUuLl";
  int Port_s, Port_k, Port_parts, na, ncb, lda, ldb, ldc, Port_a, Port_b, Port_c;
  double *a, *b, *c, *Port_given;
  for (Port_s=0; Port_s<PORT_RUNS(Port_shapes); Port_s++)
    for (Port_parts=1; Port_parts<=2; Port_parts++) {
      na = Port_shapes[Port_s][0]==PORT_WIDE ? 257*np_rows : Port_shapes[Port_s][0];
      ncb = Port_shapes[Port_s][1];
      nblk = Port_shapes[Port_s][2];
      if (nblk<0 && Port_nproc>1) continue;
      lda = Port_owned(na, nblk, my_prow, np_rows) + 1;
      ldb = lda + 1;
      ldc = lda + 2;
      a = Port_local_matrix(0, Port_parts, na, 0, na, lda, &Port_a);
      b = Port_local_matrix(0, Port_parts, na, na, ncb, ldb, &Port_b);
      Port_ends = nblk==PORT_FIRST_ROW;
      for (Port_k=0; Port_k<25; Port_k++) {
        c = Port_local_matrix(0, Port_parts, na, 2*na, ncb, ldc, &Port_c);
        (Port_parts==1 ? __elpa1_MOD_mult_at_b_real : __elpa1_MOD_mult_ah_b_complex)(
          &Port_uplo[Port_k/5], &Port_uplo[Port_k%5], &na, &ncb, a, &lda, b, &ldb, &nblk, &Port_comm_rows, &Port_comm_cols,
          c, &ldc, 1, 1);
        printf("mult_%s uplo_a=%c uplo_c=%c na=%d ncb=%d nblk=%d lda=%d ldb=%d ldc=%d",
               Port_parts==1 ? "at_b_real" : "ah_b_complex", Port_uplo[Port_k/5], Port_uplo[Port_k%5], na, ncb, nblk,
               lda, ldb, ldc);
        Port_d("", c, Port_c);
        free(c);
      }
      Port_ends = 0;
      Port_given = Port_local_matrix(0, Port_parts, na, 0, na, lda, &Port_a);
      PORT_REQUIRE(!memcmp(a, Port_given, sizeof(double)*Port_a));
      free(Port_given);
      Port_given = Port_local_matrix(0, Port_parts, na, na, ncb, ldb, &Port_b);
      PORT_REQUIRE(!memcmp(b, Port_given, sizeof(double)*Port_b));
      free(Port_given); free(a); free(b);
    }
}

/* One of the four routines on a matrix whose first pivot is zero, or with a
 * negative nblk, which LAPACK rejects as the size of the block. cholesky_*
 * treats the last block (na<=nblk) apart from those before it. */
static void Port_elpa1_stop(int Port_routine, int na, int Port_nblk)
{
  int lda = na, Port_count;
  double *a;
  np_rows = np_cols = 1;
  my_prow = my_pcol = 0;
  nblk = Port_nblk;
  Port_comm_rows = Port_comm_cols = MPI_Comm_c2f(MPI_COMM_SELF);
  a = Port_local_matrix(1, Port_squares[Port_routine].parts, na, 0, na, lda, &Port_count);
  printf("%s na=%d nblk=%d\n", Port_squares[Port_routine].name, na, nblk);
  Port_ends = 1;
  Port_squares[Port_routine].routine(&na, a, &lda, &nblk, &Port_comm_rows, &Port_comm_cols);
  printf("%s returned\n", Port_squares[Port_routine].name);
}

/* ---- main ---------------------------------------------------------------------- */

#ifdef PORT_COMMON_MAIN
/* These calls exit with status zero. Run them in children before MPI_Init.
 * A return to the caller, abnormal exit or different status fails the run. */
static void Port_common_exits(void)
{
  int k, status;
  double ALeg[2];
  for (k=0; k<5; k++) {
    fflush(stdout);
    pid_t pid = fork();
    if (pid==0) {
      switch (k) {
      case 0: Port_bessel_unsupported(); break;
      case 1: Associated_Legendre(2, -1, 0.5, ALeg); break;
      case 2: Associated_Legendre(2, 3, 0.5, ALeg); break;
      case 3: Associated_Legendre(2, 1, 1.25, ALeg); break;
      case 4: Im_pow(0, 3); break;
      }
      _exit(1);
    }
    if (pid<0 || waitpid(pid, &status, 0)!=pid || !WIFEXITED(status) || WEXITSTATUS(status)!=0)
      Port_stop("unexpected exit in openmx_common");
    printf("\nexit case=%d status=0\n", k);
  }
}

static void Port_common_products(void)
{
  double a[] = {-1.0, 3.0, 2.0, -0.25}, b[] = {2.0, -4.5, 1.25, 7.0}, c[4] = {PORT_UNSET_VALUE};
  static const dcomplex z[] = {{0.0, -0.5}, {-0.25, 1.5}, {2.0*PI, 0.0}, {7.25, 7.25}, {-13.0, 0.75}};
  int i;
  printf("Dot_Product %a\n", Dot_Product(a, b));
  Cross_Product(a, b, c);
  Port_d("Cross_Product", c, 4);
  Cross_Product(a, b, a);
  Port_d("Cross_Product alias", a, 4);
  for (i=0; i<PORT_RUNS(z); i++) {
    dcomplex y = Complex(0.125, -0.75);
    dcomplex values[] = {y, Cadd(z[i], y), Csub(z[i], y), Cmul(z[i], y), Conjg(z[i]),
                         Cdiv(y, z[i]), Csin(z[i]), Ccos(z[i]), Cexp(z[i]),
                         RCmul(-1.25, z[i]), CRmul(z[i], 0.625)};
    Port_z("complex", values, PORT_RUNS(values));
  }
  /* Include both boundaries and interior points of unequal transition windows. */
  for (i=-9; i<=13; i++) {
    double x = 0.25*i;
    printf("scalar i=%d rnd=%a sgn=%a largest=%a weight=%a\n", i, rnd(x), sgn(x),
           largest(x, 0.0), weight_CWF2(0.25+x, 0.25, -1.0, 0.75, -2.0, 3.0));
  }
}

static void Port_common_strings(void)
{
  char path[YOUSO10] = "Dir/", name[YOUSO10] = "CaSe", suffix[YOUSO10] = ".DaT";
  char joined[YOUSO10] = {0}, lower[YOUSO10];
  fnjoint2(path, name, suffix, joined);
  fnjoint(path, name, suffix);
  Port_text("fnjoint", suffix, 16);
  Port_text("fnjoint2", joined, 16);
  memset(lower, '#', sizeof(lower));
  PORT_REQUIRE(string_tolower(joined, lower)==joined);
  Port_text("string_tolower", lower, 16);
  lower[strlen(joined)] = '\0';
  printf("SEQ %d %d %d\n", SEQ(joined, suffix), SEQ(joined, lower), SEQ(joined, name));
  PORT_REQUIRE(string_tolower(joined, joined)==joined);
  Port_text("in-place", joined, 16);
  path[0] = name[0] = suffix[0] = '\0';
  fnjoint2(path, name, suffix, joined);
  fnjoint(path, name, suffix);
  Port_text("empty", joined, 16);
  printf("empty SEQ %d\n", SEQ(joined, suffix));
}

static void Port_common_grid(void)
{
  static double vectors[27][4], *rows[27];
  static int indices[27][4], *cells[27], reverse[3][3][3], *lines[3][3], **planes[3];
  int i, j, k, GN, points[4] = {PORT_UNSET}, inverted[3];
  double xyz[4] = {PORT_UNSET_VALUE};
  for (i=0; i<27; i++) {
    rows[i] = vectors[i];
    cells[i] = indices[i];
    for (j=0; j<4; j++) {
      vectors[i][j] = PORT_UNSET_VALUE;
      indices[i][j] = PORT_UNSET;
    }
  }
  for (i=0; i<3; i++) {
    planes[i] = lines[i];
    Grid_Origin[i+1] = Port_value(i);
    for (j=0; j<3; j++) {
      lines[i][j] = reverse[i][j];
      for (k=0; k<3; k++) reverse[i][j][k] = PORT_UNSET;
      tv[i+1][j+1] = Port_value(5*i+j);
      gtv[i+1][j+1] = Port_value(3*i+j+13);
    }
  }
  atv = rows;
  atv_ijk = cells;
  ratv = planes;
  Generation_ATV(1);
  for (i=0; i<27; i++) {
    Port_d("atv", atv[i], 4);
    Port_i("atv_ijk", atv_ijk[i], 4);
  }
  for (i=-1; i<=1; i++)
    for (j=-1; j<=1; j++)
      for (k=-1; k<=1; k++)
        printf("R_atv %d %d\n", ratv[i+1][j+1][k+1], R_atv(1, i, j, k));
  Ngrid1 = 2; Ngrid2 = 3; Ngrid3 = 4;
  atomnum = 3; SpinP_switch = 1; EGAC_Npoles = 4;
  for (GN=0; GN<Ngrid1*Ngrid2*Ngrid3; GN++) {
    GN2N(GN, points);
    Port_i("GN2N", points, 4);
    k_inversion(points[1], points[2], points[3], Ngrid1, Ngrid2, Ngrid3,
                &inverted[0], &inverted[1], &inverted[2]);
    Port_i("k_inversion", inverted, 3);
    Get_Grid_XYZ(GN, xyz);
    Port_d("Get_Grid_XYZ", xyz, 4);
    GN2N_EGAC(GN, points);
    Port_i("GN2N_EGAC", points, 4);
  }
}

static void Port_common_harmonics(void)
{
  static const double theta[] = {0.0, 0.47, PI};
  int i, l, m;
  double values[8];
  for (i=0; i<PORT_RUNS(theta); i++)
    for (l=0; l<=8; l++)
      for (m=-l; m<=l; m++) {
        Associated_Legendre(l, abs(m), cos(theta[i]), values);
        ComplexSH(l, m, theta[i], 0.83, values+2, values+4, values+6);
        printf("harmonics i=%d l=%d m=%d", i, l, m);
        Port_d("", values, PORT_RUNS(values));
      }
  /* Both factorials exceed the exact integer range of binary64. */
  ComplexSH(32, -3, 2.17, 0.36, values, values+2, values+4);
  Port_d("ComplexSH extended", values, 6);
  for (i=-1; i<=1; i+=2)
    for (l=0; l<8; l++) {
      dcomplex z = Im_pow(i, l);
      Port_z("Im_pow", &z, 1);
    }
}

static void Port_common_fermi(void)
{
  static int spins[] = {0, 1}, orbitals[] = {2, 3};
  /* Match in the first, middle or last slot, twice, or never. */
  int index[] = {1, 4, 2, 5, 4, 3};
  double popn[] = {0.42, 0.55, 0.5, 0.7, 0.48, 0.49};
  int spin, orb;
  empty_occupation_spin = spins;
  empty_occupation_orbital = orbitals;
  empty_occupation_num = PORT_RUNS(orbitals);
  empty_states_orbitals_num = 2;
  for (empty_occupation_flag=0; empty_occupation_flag<=1; empty_occupation_flag++)
    for (empty_states_flag=0; empty_states_flag<=1; empty_states_flag++)
      for (spin=0; spin<2; spin++)
        for (orb=1; orb<=6; orb++) {
          double x = 0.75*(orb-3);
          printf("Fermi occupation=%d states=%d spin=%d orb=%d %a %a\n",
                 empty_occupation_flag, empty_states_flag, spin, orb,
                 FermiFunc(x, spin, orb, empty_states_flag ? index : NULL, empty_states_flag ? popn : NULL),
                 FermiFunc_NC(x, orb));
        }
  empty_states_flag = 0;
  empty_occupation_flag = 1;
  empty_occupation_spin = NULL;
  printf("noncollinear %a\n", FermiFunc_NC(-1.0, 3));
  empty_occupation_num = 0;
  empty_occupation_orbital = NULL;
  printf("empty list %a %a\n", FermiFunc(1.0, 0, 1, NULL, NULL), FermiFunc_NC(1.0, 1));
  empty_occupation_flag = 0;
}

static void Port_common_lebedev(void)
{
  static const int sizes[] = {590, 1202, 2030, 0};
  static double values[2031][4], *rows[2031];
  int i, j, k;
  for (i=0; i<PORT_RUNS(rows); i++) rows[i] = values[i];
  for (k=0; k<PORT_RUNS(sizes); k++) {
    int Np = sizes[k];
    for (i=0; i<PORT_RUNS(rows); i++)
      for (j=0; j<4; j++) rows[i][j] = PORT_UNSET_VALUE;
    Set_Lebedev_Grid(Np, rows);
    for (i=0; i<Np; i++) {
      for (j=0; j<4; j++) PORT_REQUIRE(isfinite(rows[i][j]) && rows[i][j]!=PORT_UNSET_VALUE);
      printf("Lebedev Np=%d row=%d", Np, i);
      Port_d("", rows[i], 4);
    }
    for (i=Np; i<PORT_RUNS(rows); i++)
      for (j=0; j<4; j++) PORT_REQUIRE(rows[i][j]==PORT_UNSET_VALUE);
  }
  Port_d("Lebedev unchanged", rows[0], 4);
}

static void Port_common_blacs(void)
{
  /* An empty column dimension stops the halving loop at block size one. */
  static const int sizes[][2] = {{1, 1}, {19, 0}, {600, 7}, {512, 256}};
  int i;
  for (i=0; i<PORT_RUNS(sizes); i++) {
    int out[11], desc[9];
    Set_BLACS_variables(MPI_COMM_WORLD, Port_nproc, Port_rank, sizes[i][0], sizes[i][1],
                        &out[0], &out[1], &out[2], &out[3], &out[4], &out[5], &out[6],
                        &out[7], &out[8], &out[9], &out[10], desc);
    Port_i("BLACS", out, PORT_RUNS(out));
    Port_i("desc", desc, PORT_RUNS(desc));
    Cfree_blacs_system_handle(out[7]);
    Cblacs_gridexit(out[8]);
  }
}

int main(int argc, char *argv[])
{
  Port_common_exits();
  Port_start(&argc, &argv);
  PORT_REQUIRE(Port_nproc==1);
  Port_case_common();
  Port_case_common_singular();
  Port_common_products();
  Port_common_strings();
  Port_common_grid();
  Port_common_harmonics();
  Port_common_fermi();
  Port_common_lebedev();
  Port_case_flat(1, Port_flat_real, PORT_RUNS(Port_flat_real));
  Port_common_blacs();
  MPI_Finalize();
  puts("END Port_common");
  return 0;
}
#else
#include "Port_matrix_units.h"
#include "Port_lno_units.h"
#include "Port_broadcast_units.h"
#include "Port_hubbard_units.h"
#include "Port_orbital_units.h"
#include "Port_allocate_units.h"
#include "Port_scf_file_units.h"
#include "Port_nonlocal_units.h"
#include "Port_corehole_units.h"

/* Observe both early exits before entering SCF. The normal cases also
 * observe the flag when it starts with a value other than zero. */
static void Port_case_precheck(const char *mode)
{
  char *args[] = {"openmx", "input.dat", NULL};
  Port_ends = 1;
  if (!strcmp(mode, "read-missing")) {
    readfile(args);
    PORT_REQUIRE(0);
  }
  if (strcmp(mode, "missing")) {
    FILE *input = fopen(args[1], "w");
    PORT_REQUIRE(input);
    if (strcmp(mode, "default")) fprintf(input, "MD.Type %s\n", mode);
    PORT_REQUIRE(!fclose(input));
  }
  MD_switch = -1;
  neb_type_switch = 7;
  int neb = neb_check(args);
  PORT_REQUIRE(strcmp(mode, "invalid") && strcmp(mode, "missing"));
  printf("neb=%d MD=%d type=%d\n", neb, MD_switch, neb_type_switch);
  PORT_REQUIRE(neb==(!strcmp(mode, "NEB")) && neb_type_switch==(neb ? 1 : 7));
  Port_ends = 0;
}

/* Distinct, exactly representable timings keep both extrema and the time
 * outside the named phases in the range used by Output_CompTime. */
static void Port_timing(int me, int size)
{
  double data[size][22], *rows[size];
  CompTime = rows;
  for (int id=0; id<size; id++) {
    rows[id] = data[id];
    for (int j=0; j<22; j++)
      rows[id][j] = id==me ? ((j==3 ? 1024 : j) + (j%2 ? id : size-id))/32.0 : -1.0;
  }
  for (int mode=0; mode<3; mode++) {
    level_stdout = mode!=0;
    strcpy(filepath, mode==2 ? "./absent/" : "./");
    sprintf(filename, "timings-%d-%d", Port_rank, mode);
    Output_CompTime();
    for (int id=0; id<size; id++) Port_d("time", rows[id], 22);
  }
  CompTime = NULL;
}

static void Port_case_md_output(void)
{
  char name[YOUSO10] = "trace.ene", missing[YOUSO10] = "./absent/trace.ene";
  double atom[18] = {0}, *atoms[] = {NULL, atom};
  Gxyz = atoms;
  Gxyz[1][17] = -0.375;
  atomnum = 1;
  /* Check that each of the distinct fields written to the log survives each call. */
  struct { const char *name; double *field; } values[] = {
    {"Uele_OS0", &Uele_OS0},
    {"Uele_IS0", &Uele_IS0},
    {"Uele_OS1", &Uele_OS1},
    {"Uele", &Uele},
    {"Uxc0", &Uxc0},
    {"Uxc1", &Uxc1},
    {"UH0", &UH0},
    {"UH1", &UH1},
    {"Ucore", &Ucore},
    {"Udc", &Udc},
    {"Ucoh", &Ucoh},
    {"Ukc", &Ukc},
    {"Utot", &Utot},
    {"ChemP", &ChemP},
    {"GivenTemp", &GivenTemp},
    {"Temp", &Temp},
    {"NH_czeta", &NH_czeta},
    {"NH_nzeta", &NH_nzeta},
    {"NH_Ham", &NH_Ham},
    {"Weight", &Weight},
    {"Cell_Volume", &Cell_Volume},
    {"GP", &GP},
    {"GT", &GT},
    {"Max_Force", &Max_Force},
    {"Total_SpinS", &Total_SpinS},
    {"tv[1][1]", &tv[1][1]},
    {"tv[1][2]", &tv[1][2]},
    {"tv[1][3]", &tv[1][3]},
    {"tv[3][3]", &tv[3][3]},
  };
  for (int i=0; i<PORT_RUNS(values); i++) *values[i].field = (i+1)/16.0;
  const int modes[] = {0, 12, 16};
  for (int i=0; i<PORT_RUNS(modes); i++) {
    MD_switch = modes[i];
    strcpy(filename, "cell");
    strcpy(filepath, "./");
    iterout_md(i+1, i/8.0, name);
    strcpy(filepath, "./absent/");
    iterout_md(i+1, i/8.0, missing);
    for (int j=0; j<PORT_RUNS(values); j++) {
      printf("%s %a\n", values[j].name, *values[j].field);
      PORT_REQUIRE(*values[j].field==(j+1)/16.0);
    }
  }
  Gxyz = NULL;
}

int main(int argc, char *argv[])
{
  const char *c;
  if (argc < 3) { fprintf(stderr, "usage: %s case directory [argument ...]\n", argv[0]); return 2; }
  Port_start(&argc, &argv);
  c = argv[1];
  setvbuf(stdout, NULL, _IOLBF, 0);
  if (!strcmp(c, "precheck") && argc==4) Port_case_precheck(argv[3]);
  else if (!strcmp(c, "voronoi")) Port_in_both_orders(Port_voronoi);
  else if (!strcmp(c, "timing")) Port_in_both_orders(Port_timing);
  else if (!strcmp(c, "md-output")) Port_case_md_output();
  else if (!strcmp(c, "matrix-dense")) Port_matrix_units();
  else if (!strcmp(c, "cluster-lno")) Port_in_both_orders(Port_cluster_lno);
  else if (!strcmp(c, "broadcast")) Port_broadcast_units();
  else if (!strcmp(c, "corehole")) Port_corehole_units();
  else if (!strcmp(c, "corehole-controls")) Port_corehole_controls();
  else if (!strcmp(c, "tran-transport")) Port_in_both_orders(Port_transport_order);
  else if (!strcmp(c, "hubbard")) Port_hubbard_units();
  else if (!strcmp(c, "orbital-moment")) Port_orbital_units();
  else if (!strcmp(c, "allocate-arrays")) Port_allocate_units();
  else if (!strcmp(c, "lnao")) Port_lnao_units(0);
  else if (!strcmp(c, "lnao-diagnostic")) Port_lnao_units(1);
  else if (!strcmp(c, "lnao-invalid")) Port_lnao_invalid();
  else if (!strcmp(c, "scf-file")) Port_scf_file_units();
  else if (!strcmp(c, "scf-file-release")) Port_in_both_orders(Port_scf_file_release);
  else if (!strcmp(c, "nonlocal")) Port_nonlocal_units();
  else if (!strcmp(c, "proexpn-vna")) Port_vna_units();
  else if (!strcmp(c, "vna-bessel")) Port_vna_bessel_units(argc > 3 ? argv[3] : NULL);
  else if (!strcmp(c, "lu")) Port_case_lu(Port_inverse_regular, PORT_RUNS(Port_inverse_regular));
  else if (!strcmp(c, "lu-singular")) Port_case_lu(Port_inverse_singular, PORT_RUNS(Port_inverse_singular));
  else if (!strcmp(c, "relu"))
    Port_case_inverse("ReLU_inverse", ReLU_inverse, NULL, &List_YOUSO[7], 0, Port_inverse_regular,
                      PORT_RUNS(Port_inverse_regular));
  else if (!strcmp(c, "relu-singular"))
    Port_case_inverse("ReLU_inverse", ReLU_inverse, NULL, &List_YOUSO[7], 0, Port_inverse_singular,
                      PORT_RUNS(Port_inverse_singular));
  else if (!strcmp(c, "inverse0")) Port_real_inverses("Inverse0", Inverse0, &List_YOUSO[39], 0, 0);
  else if (!strcmp(c, "inverse0-singular"))
    Port_case_inverse("Inverse0", Inverse0, NULL, &List_YOUSO[39], 0, Port_inverse_singular,
                      PORT_RUNS(Port_inverse_singular));
  else if (!strcmp(c, "inverse2")) Port_real_inverses("Inverse2", Inverse2, &List_YOUSO[38], 0, 1);
  else if (!strcmp(c, "inverse2-singular"))
    Port_case_inverse("Inverse2", Inverse2, NULL, &List_YOUSO[38], 0, Port_inverse_singular,
                      PORT_RUNS(Port_inverse_singular));
  else if (!strcmp(c, "inverse-lu")) Port_case_flat(1, Port_flat_real, PORT_RUNS(Port_flat_real));
  else if (!strcmp(c, "zinverse-ozaki")) Port_case_flat(2, Port_flat_complex, PORT_RUNS(Port_flat_complex));
  else if (!strcmp(c, "zinverse-ozaki-singular")) Port_case_flat(2, Port_flat_singular, PORT_RUNS(Port_flat_singular));
  else if (!strcmp(c, "smoothing")) Port_case_smoothing();
  else if (!strcmp(c, "angular")) Port_case_angular();
  else if (!strcmp(c, "nonlocal-basis")) Port_case_nonlocal_basis();
  else if (!strcmp(c, "dr-radialf")) Port_case_dr_radialf();
  else if (!strcmp(c, "gauss")) Port_case_gauss();
  else if (!strcmp(c, "zero-cfrac")) Port_case_zero_cfrac();
  else if (!strcmp(c, "zero-cfrac2") && argc > 3) {
    Port_dggevx_fails = argc > 4;
    Port_case_zero_cfrac2(atoi(argv[3]));
  }
  else if (!strcmp(c, "tran-print")) Port_case_tran_print();
  else if (!strcmp(c, "tran-print-grid")) Port_case_tran_print_grid();
  else if (!strcmp(c, "leak")) Port_case_leak(0);
  else if (!strcmp(c, "leak-uninit")) Port_case_leak(1);
  else if (!strcmp(c, "leak-calloc-fail")) Port_case_leak(2);
  else if (!strcmp(c, "leak-malloc-fail")) Port_case_leak(3);
  else if (!strcmp(c, "leak-ranks")) Port_case_leak(4);
  else if (!strcmp(c, "dtime")) Port_case_dtime();
  else if (!strcmp(c, "set-initial-dm") && argc==7)
    Port_case_Set_Initial_DM(atoi(argv[3]), atoi(argv[4]), atoi(argv[5]), strtod(argv[6], NULL));
  else if (!strcmp(c, "map-global")) Port_case_map_global();
  else if (!strcmp(c, "cluster-onedhs")) Port_in_both_orders(Port_cluster_onedhs);
  else if (!strcmp(c, "cluster-worlds")) Port_in_both_orders(Port_cluster_worlds);
  else if (!strcmp(c, "cluster-worlds2-invalid")) Port_case_worlds_invalid(2);
  else if (!strcmp(c, "cluster-worlds3-invalid")) Port_case_worlds_invalid(3);
  else if (!strcmp(c, "cluster-distributed")) Port_case_distributed(argc > 3 ? argv[3] : "");
  else if (!strcmp(c, "cluster-spinor")) Port_in_both_orders(Port_cluster_spinor);
  else if (!strcmp(c, "common")) Port_case_common();
  else if (!strcmp(c, "common-singular")) Port_case_common_singular();
  else if (!strcmp(c, "asbessel-unsupported")) {
    Port_ends = 1;
    Port_bessel_unsupported();
  }
  else if (!strcmp(c, "tridiagonal")) Port_case_tridiagonal();
  else if (!strcmp(c, "tridiagonal-invalid") && argc > 3) {
    Port_ends = 1;
    Port_tridiagonal(atoi(argv[3]), Port_tridiagonal_invalid[atoi(argv[3])]);
  }
  else if (!strcmp(c, "input-stringv")) Port_case_input_stringv();
  else if (!strcmp(c, "multidimarray")) Port_case_multidimarray();
  else if (!strcmp(c, "multidimarray-unsupported")) Port_case_multidimarray_unsupported();
  else if (!strcmp(c, "neutral-atom")) Port_case_neutral_atom();
  else if (!strcmp(c, "small")) Port_case_small();
  else if (!strcmp(c, "elpa1-squares")) Port_on_grids(Port_elpa1_squares);
  else if (!strcmp(c, "elpa1-products")) Port_on_grids(Port_elpa1_products);
  else if (!strcmp(c, "elpa1-stop") && argc > 5) Port_elpa1_stop(atoi(argv[3]), atoi(argv[4]), atoi(argv[5]));
  else if (!Port_numeric_case(c, argc, argv) && !Port_tran_case(c, argc, argv) && !Port_eigen_case(c, argc, argv) &&
           !Port_kpoints_case(c, argc, argv)) {
    fprintf(stderr, "unknown case %s\n", c);
    MPI_Finalize();
    return 2;
  }
  printf("done %s\n", c);
  fflush(stdout);
  MPI_Finalize();
  return 0;
}
#endif
