/* Reuse the accepted density fixture's small partition maps and grid setup.
 * Atomic/PCC interpolation and every density/communication operation remain
 * calls to the actual C or Rust implementation. These are finite artificial
 * input states, not a real-input SCF acceptance. */
#define Port_density_main Port_aden_unused_density_main
#define __wrap_PrintMemory Port_density_PrintMemory
#define __wrap_port_PrintMemory Port_density_port_PrintMemory
#include "Port_Set_Density_Grid.c"
#undef Port_density_main
#undef __wrap_PrintMemory
#undef __wrap_port_PrintMemory

extern int PCC_switch, **atv_ijk, *Spe_OpenCore_flag, *Spe_Num_Mesh_VPS;
extern double Grid_Origin[4], *ADensity_Grid_B, **Density_Grid_B, **Density_Grid;
extern double **PCCDensity_Grid_B, **PCCDensity_Grid_D;
extern double *InitN_USpin, *InitN_DSpin, *Spe_Core_Charge, *Angle0_Spin, *Angle1_Spin;
extern double **Spe_PAO_XV, **Spe_Atomic_Den, **Spe_VPS_XV, **Spe_VPS_RV, **Spe_Atomic_PCC;
extern double Set_Aden_Grid(void);
extern double __real_KumoF(int, double, double *, double *, double *);
extern void __real_GOMP_parallel(void (*)(void *), void *, unsigned, unsigned);
extern int __real_MPI_Isend(const void *, int, MPI_Datatype, int, int, MPI_Comm, MPI_Request *);
extern int __real_MPI_Irecv(void *, int, MPI_Datatype, int, int, MPI_Comm, MPI_Request *);
extern int __real_MPI_Waitall(int, MPI_Request *, MPI_Status *);

enum { Port_aden_calls = 128, Port_message_capacity = 8 };
static int Port_aden_active, Port_regions, Port_seen[Port_local][Port_workers];
static int Port_kumo_calls[Port_workers];
static double Port_kumo_x[Port_workers][Port_aden_calls], Port_kumo_y[Port_workers][Port_aden_calls];
static int Port_sends, Port_receives, Port_waits;
static int Port_sent[Port_message_capacity][2], Port_received[Port_message_capacity][2];
static int Port_memory_calls;
static char Port_memory_names[10][80];
static long Port_memory_sizes[10];

struct Port_region {
  void (*Port_function)(void *);
  void *Port_data;
  int Port_index;
};

static void Port_worker(void *Port_raw) {
  struct Port_region *Port_region = Port_raw;
  int OMPID = omp_get_thread_num();
  Port_require(omp_get_num_threads() == Port_workers_expected);
  Port_require(omp_get_level() == 1 && OMPID < Port_workers_expected);
  Port_seen[Port_region->Port_index][OMPID]++;
  Port_region->Port_function(Port_region->Port_data);
}

void __wrap_GOMP_parallel(void (*Port_function)(void *), void *Port_data,
                          unsigned Port_threads, unsigned Port_flags) {
  if (!Port_aden_active) {
    __real_GOMP_parallel(Port_function, Port_data, Port_threads, Port_flags);
    return;
  }
  Port_require(Port_regions < Port_local && Port_threads == 0 && Port_flags == 0);
  struct Port_region Port_region = {Port_function, Port_data, Port_regions++};
  __real_GOMP_parallel(Port_worker, &Port_region, Port_threads, Port_flags);
  for (int OMPID = 0; OMPID < Port_workers_expected; OMPID++)
    Port_require(Port_seen[Port_region.Port_index][OMPID] == 1);
}

double __wrap_KumoF(int N, double x, double *xv, double *rv, double *yv) {
  int OMPID = omp_get_thread_num(), Port_n = Port_kumo_calls[OMPID]++;
  Port_require(Port_aden_active && OMPID < Port_workers_expected && Port_n < Port_aden_calls);
  double Port_y = __real_KumoF(N, x, xv, rv, yv);
  Port_require(isfinite(x) && isfinite(Port_y));
  Port_kumo_x[OMPID][Port_n] = x;
  Port_kumo_y[OMPID][Port_n] = Port_y;
  return Port_y;
}

void __wrap_PrintMemory(char *Port_name, long Port_size, char *Port_mode) {
  Port_require(Port_aden_active && Port_memory_calls < 10 && Port_mode == NULL);
  Port_require(strlen(Port_name) < sizeof(Port_memory_names[0]));
  strcpy(Port_memory_names[Port_memory_calls], Port_name);
  Port_memory_sizes[Port_memory_calls++] = Port_size;
}
void __wrap_port_PrintMemory(char *Port_name, long Port_size, char *Port_mode) {
  __wrap_PrintMemory(Port_name, Port_size, Port_mode);
}

int __wrap_MPI_Isend(const void *Port_data, int Port_count, MPI_Datatype Port_type,
                     int Port_peer, int Port_tag, MPI_Comm Port_comm, MPI_Request *Port_request) {
  Port_require(Port_aden_active && !omp_get_level() && Port_sends < Port_message_capacity);
  Port_require(Port_type == MPI_DOUBLE && Port_tag == 999 && Port_comm == mpi_comm_level1);
  Port_sent[Port_sends][0] = Port_peer;
  Port_sent[Port_sends++][1] = Port_count;
  return __real_MPI_Isend(Port_data, Port_count, Port_type, Port_peer, Port_tag, Port_comm, Port_request);
}
int __wrap_MPI_Irecv(void *Port_data, int Port_count, MPI_Datatype Port_type,
                     int Port_peer, int Port_tag, MPI_Comm Port_comm, MPI_Request *Port_request) {
  Port_require(Port_aden_active && !omp_get_level() && Port_receives < Port_message_capacity);
  Port_require(Port_type == MPI_DOUBLE && Port_tag == 999 && Port_comm == mpi_comm_level1);
  Port_received[Port_receives][0] = Port_peer;
  Port_received[Port_receives++][1] = Port_count;
  return __real_MPI_Irecv(Port_data, Port_count, Port_type, Port_peer, Port_tag, Port_comm, Port_request);
}
int __wrap_MPI_Waitall(int Port_count, MPI_Request *Port_requests, MPI_Status *Port_statuses) {
  Port_require(Port_aden_active && !omp_get_level() && Port_count == 1);
  Port_waits++;
  return __real_MPI_Waitall(Port_count, Port_requests, Port_statuses);
}

static void Port_aden_setup(int myid, int numprocs) {
  /* The shared setup also prepares unused orbital/CDM inputs; no orbital or
   * density result from those inputs is used by the atomic-density oracle. */
  (void)Port_density_setup(myid, numprocs);
  Grid_Origin[3] = .0078125;
  ADensity_Grid_B = Port_zero(Port_B + 2, sizeof(double));
  Density_Grid_B = Port_rows(Port_B);
  Density_Grid = Port_rows(My_NumGridC);
  PCCDensity_Grid_B = Port_rows(Port_B);
  PCCDensity_Grid_D = Port_rows(My_NumGridD);
  atv_ijk = Port_zero(2, sizeof(*atv_ijk));
  for (int i = 0; i < 2; i++) atv_ijk[i] = Port_zero(4, sizeof(**atv_ijk));
  atv_ijk[1][1] = 1;
  InitN_USpin = Port_zero(atomnum + 1, sizeof(double));
  InitN_DSpin = Port_zero(atomnum + 1, sizeof(double));
  Angle0_Spin = Port_zero(atomnum + 1, sizeof(double));
  Angle1_Spin = Port_zero(atomnum + 1, sizeof(double));
  for (int Gc_AN = 1; Gc_AN <= atomnum; Gc_AN++) {
    InitN_USpin[Gc_AN] = 2. + Gc_AN / 17.;
    InitN_DSpin[Gc_AN] = .5 + Gc_AN / 31.;
    Angle0_Spin[Gc_AN] = .31 * Gc_AN;
    Angle1_Spin[Gc_AN] = .47 * Gc_AN;
  }
  Spe_OpenCore_flag = Port_zero(1, sizeof(int));
  Spe_Core_Charge = Port_zero(1, sizeof(double));
  Spe_Core_Charge[0] = 5.;
  Spe_PAO_XV = Port_zero(1, sizeof(*Spe_PAO_XV));
  Spe_Atomic_Den = Port_zero(1, sizeof(*Spe_Atomic_Den));
  Spe_Num_Mesh_VPS = Port_zero(1, sizeof(int));
  Spe_Num_Mesh_VPS[0] = Port_mesh;
  Spe_VPS_XV = Port_zero(1, sizeof(*Spe_VPS_XV));
  Spe_VPS_RV = Port_zero(1, sizeof(*Spe_VPS_RV));
  Spe_Atomic_PCC = Port_zero(1, sizeof(*Spe_Atomic_PCC));
  Spe_PAO_XV[0] = Port_zero(Port_mesh, sizeof(double));
  Spe_Atomic_Den[0] = Port_zero(Port_mesh + 3, sizeof(double));
  Spe_VPS_XV[0] = Port_zero(Port_mesh, sizeof(double));
  Spe_VPS_RV[0] = Port_zero(Port_mesh, sizeof(double));
  Spe_Atomic_PCC[0] = Port_zero(Port_mesh + 3, sizeof(double));
  for (int m = 0; m < Port_mesh; m++) {
    Spe_PAO_XV[0][m] = log(Spe_PAO_RV[0][m]);
    Spe_VPS_RV[0][m] = 2. * Spe_PAO_RV[0][m];
    Spe_VPS_XV[0][m] = log(Spe_VPS_RV[0][m]);
  }
  /* KumoF's original four-point indexing uses three padded yv entries. */
  for (int m = 0; m < Port_mesh + 3; m++) {
    Spe_Atomic_Den[0][m] = (1. + (m + 1.) * (m + 1.) / 257.) / (m + 2.);
    Spe_Atomic_PCC[0][m] = (2. + (m + 2.) * (m + 1.) / 263.) / (m + 3.);
  }
}

static void Port_bits(double Port_value) {
  uint64_t Port_raw;
  Port_require(isfinite(Port_value));
  memcpy(&Port_raw, &Port_value, sizeof(Port_raw));
  printf(" %016" PRIx64, Port_raw);
}

static void Port_aden_case(int Port_case, const int Port_profile[5], int myid, int numprocs) {
  const int Port_sizes[3][2] = {{11, 9}, {3, 0}, {0, 0}};
  int Port_shape = Port_profile[0];
  PCC_switch = Port_profile[1]; SpinP_switch = Port_profile[2];
  Spe_OpenCore_flag[0] = Port_profile[3]; Solver = Port_profile[4];
  memset(Port_count, 0, sizeof(Port_count));
  memset(Port_seen, 0, sizeof(Port_seen));
  memset(Port_kumo_calls, 0, sizeof(Port_kumo_calls));
  Port_regions = Port_sends = Port_receives = Port_waits = Port_memory_calls = 0;
  for (int Gc_AN = 1; Gc_AN <= atomnum; Gc_AN++)
    GridN_Atom[Gc_AN] = Port_sizes[Port_shape][(Gc_AN - 1) % Port_local];
  for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++) for (int Nc = 0; Nc < Port_points; Nc++) {
    /* Both atoms contribute to each selected B point, testing superposition. */
    GridListAtom[Mc_AN][Nc] = Port_GN(myid, 1, Nc, numprocs);
    CellListAtom[Mc_AN][Nc] = Nc % 2;
  }
  for (int ID = 0; ID < numprocs; ID++) Num_Snd_Grid_A2B[ID] = Num_Rcv_Grid_A2B[ID] = 0;
  for (int ID = 0; ID < numprocs; ID++) for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++)
    for (int Nc = 0; Nc < Port_sizes[Port_shape][Mc_AN - 1]; Nc++) {
      int GN = Port_GN(ID, 1, Nc, numprocs), Port_dest = (GN / Port_B) * numprocs / 2;
      if (ID == myid) Num_Snd_Grid_A2B[Port_dest]++;
      if (Port_dest == myid) {
        int LN = Num_Rcv_Grid_A2B[ID]++;
        Index_Rcv_Grid_A2B[ID][3 * LN] = GN % Port_B;
        Index_Rcv_Grid_A2B[ID][3 * LN + 1] = ID * Port_local + Mc_AN;
        Index_Rcv_Grid_A2B[ID][3 * LN + 2] = Nc % 2;
      }
    }
  for (int BN = 0; BN < Port_B + 2; BN++) ADensity_Grid_B[BN] = -4000.;
  for (int spin = 0; spin < 4; spin++) {
    for (int BN = 0; BN < Port_B + 2; BN++) {
      Density_Grid_B[spin][BN] = -1000. - spin;
      /* PCC off preserves these defined inputs and still copies them to D. */
      PCCDensity_Grid_B[spin][BN] = (spin + 1.) / 8. + (BN + 1.) / 257.;
    }
    for (int CN = 0; CN < My_NumGridC + 2; CN++) Density_Grid[spin][CN] = -2000. - spin;
    for (int DN = 0; DN < My_NumGridD + 2; DN++) {
      Density_Grid_D[spin][DN] = -3000. - spin;
      PCCDensity_Grid_D[spin][DN] = -5000. - spin;
    }
  }
  Port_aden_active = 1;
  Set_Aden_Grid();
  Port_aden_active = 0;
  Port_require(Port_regions == Port_local && Port_memory_calls == (Port_case == 0 ? 10 : 0));
  int Port_messages = numprocs == 1 ? 0 : 2 + (Port_shape == 2 ? 0 : 1 + PCC_switch);
  Port_require(Port_sends == Port_messages && Port_receives == Port_messages && Port_waits == 2 * Port_messages);
  printf("CASE %d %d %d %d %d %d %d %d %d\n", Port_case, Port_shape, PCC_switch, SpinP_switch,
         Spe_OpenCore_flag[0], Solver, myid, numprocs, Port_workers_expected);
  for (int Mc_AN = 0; Mc_AN < Port_local; Mc_AN++) {
    printf("TEAM %d", Mc_AN);
    for (int OMPID = 0; OMPID < Port_workers_expected; OMPID++) printf(" %d", Port_seen[Mc_AN][OMPID]);
    putchar('\n');
  }
  for (int OMPID = 0; OMPID < Port_workers_expected; OMPID++) {
    int Port_n = 0;
    for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++)
      for (int Nc = OMPID; Nc < Port_sizes[Port_shape][Mc_AN - 1]; Nc += Port_workers_expected) {
        Port_require(Port_grid[OMPID][Port_n] == Port_GN(myid, 1, Nc, numprocs));
        Port_require(Port_team[OMPID][Port_n++] == Port_workers_expected);
      }
    Port_require(Port_count[OMPID] == Port_n && Port_kumo_calls[OMPID] == Port_n * (1 + PCC_switch));
    printf("GRID %d %d", OMPID, Port_n);
    for (int i = 0; i < Port_n; i++) printf(" %d", Port_grid[OMPID][i]);
    printf("\nKUMO %d %d", OMPID, Port_kumo_calls[OMPID]);
    for (int i = 0; i < Port_kumo_calls[OMPID]; i++) {
      Port_bits(Port_kumo_x[OMPID][i]); Port_bits(Port_kumo_y[OMPID][i]);
    }
    putchar('\n');
  }
  for (int i = 0; i < Port_memory_calls; i++) printf("MEMORY %s %ld\n", Port_memory_names[i], Port_memory_sizes[i]);
  printf("MPI %d %d %d\n", Port_sends, Port_receives, Port_waits);
  for (int i = 0; i < Port_sends; i++) printf("SEND %d %d\n", Port_sent[i][0], Port_sent[i][1]);
  for (int i = 0; i < Port_receives; i++) printf("RECEIVE %d %d\n", Port_received[i][0], Port_received[i][1]);
  int Port_self_copies = 0, Port_channels = SpinP_switch == 3 ? 4 : 2;
  for (int LN = 0; LN < Port_copy; LN++) {
    int CN = Index_Rcv_Grid_B2C[myid][LN], DN = Index_Rcv_Grid_B2D[myid][LN];
    for (int spin = 0; spin < Port_channels; spin++) {
      Port_require(Density_Grid[spin][CN] == Density_Grid_B[spin][Index_Snd_Grid_B2C[myid][LN]]);
      Port_require(Density_Grid_D[spin][DN] == Density_Grid_B[spin][Index_Snd_Grid_B2D[myid][LN]]);
      Port_self_copies += 2;
    }
    for (int spin = 0; spin < 2; spin++) {
      Port_require(PCCDensity_Grid_D[spin][DN] == PCCDensity_Grid_B[spin][Index_Snd_Grid_B2D[myid][LN]]);
      Port_self_copies++;
    }
  }
  for (int i = 0; i < 2; i++) {
    Port_require(ADensity_Grid_B[Port_B + i] == -4000.);
    for (int spin = 0; spin < 4; spin++) {
      Port_require(Density_Grid_B[spin][Port_B + i] == -1000. - spin);
      Port_require(Density_Grid[spin][My_NumGridC + i] == -2000. - spin);
      Port_require(Density_Grid_D[spin][My_NumGridD + i] == -3000. - spin);
      Port_require(PCCDensity_Grid_D[spin][My_NumGridD + i] == -5000. - spin);
    }
  }
  if (!PCC_switch) for (int spin = 0; spin < 4; spin++) for (int BN = 0; BN < Port_B + 2; BN++)
    Port_require(PCCDensity_Grid_B[spin][BN] == (spin + 1.) / 8. + (BN + 1.) / 257.);
  printf("AD 0");
  for (int BN = 0; BN < Port_B + 2; BN++) Port_bits(ADensity_Grid_B[BN]);
  putchar('\n');
  Port_print_rows("B", Density_Grid_B, Port_B);
  Port_print_rows("C", Density_Grid, My_NumGridC);
  Port_print_rows("D", Density_Grid_D, My_NumGridD);
  Port_print_rows("PCC_B", PCCDensity_Grid_B, Port_B);
  Port_print_rows("PCC_D", PCCDensity_Grid_D, My_NumGridD);
  printf("END %d\n", Port_self_copies);
}

#ifndef Port_aden_main
#define Port_aden_main main
#endif
int Port_aden_main(int argc, char **argv) {
  Port_require(argc == 2);
  MPI_Init(&argc, &argv);
  mpi_comm_level1 = MPI_COMM_WORLD;
  int myid, numprocs;
  MPI_Comm_rank(mpi_comm_level1, &myid); MPI_Comm_size(mpi_comm_level1, &numprocs);
  Port_workers_expected = atoi(argv[1]);
  Port_require((numprocs == 1 || numprocs == 2) &&
               (Port_workers_expected == 1 || Port_workers_expected == 2 || Port_workers_expected == 4));
  omp_set_dynamic(0); omp_set_num_threads(Port_workers_expected);
  Port_aden_setup(myid, numprocs);
  char Port_path[64];
  snprintf(Port_path, sizeof(Port_path), "rank-%d.txt", myid);
  Port_require(freopen(Port_path, "wx", stdout) != NULL);
  /* shape, PCC, spin, open-core flag, solver; selected structural cases. */
  const int Port_cases[][5] = {
    {0, 1, 0,  0, 2}, {0, 0, 0,  0, 2}, {0, 1, 1,  0, 2}, {0, 0, 1,  0, 2},
    {0, 1, 3,  0, 2}, {0, 0, 3,  0, 2}, {1, 1, 3,  1, 2}, {1, 1, 1, -1, 4},
    {0, 1, 3, -1, 4}, {0, 1, 1,  1, 2}, {2, 0, 3,  0, 2}, {2, 1, 0,  0, 2}
  };
  for (int Port_case = 0; Port_case < 12; Port_case++) Port_aden_case(Port_case, Port_cases[Port_case], myid, numprocs);
  Port_require(fclose(stdout) == 0);
  MPI_Finalize();
  return 0;
}
