/* Finite artificial states enter the real public OutData, including its
 * partial-charge calculation, MPI copies and text/binary file output.
 * Reuse the accepted orbital/density setup; no numerical formula lives here. */
#define PORT_GRID_CUSTOM_WRAPPERS
#define Port_density_main Port_out_unused_density_main
#define __wrap_Get_Grid_XYZ Port_out_unused_grid_observer
#include "Port_Set_Density_Grid.c"
#undef __wrap_Get_Grid_XYZ
#undef Port_density_main

extern int cal_partial_charge, OutData_bin_flag, level_stdout, level_fileout;
extern int specified_system, LNAO_calc_flag, LNBO_calc_flag, CWF_fileout_flag;
extern int MO_fileout, NHO_fileout, NBO_fileout, Dos_fileout;
extern int **atv_ijk, *Spe_WhatAtom;
extern double *****Partial_DM, **Density_Grid_B, **Density_Grid;
extern double Grid_Origin[4], *Spe_Core_Charge, *InitN_USpin, *InitN_DSpin;
extern char filepath[500], filename[500], Atom_Symbol[104][4];
extern double OutData(char *);
extern void __real_Data_Grid_Copy_B2C_2(double **, double **);
extern void __real_GOMP_parallel(void (*)(void *), void *, unsigned, unsigned);
extern int __real_MPI_Isend(const void *, int, MPI_Datatype, int, int, MPI_Comm, MPI_Request *);
extern int __real_MPI_Irecv(void *, int, MPI_Datatype, int, int, MPI_Comm, MPI_Request *);
extern int __real_MPI_Recv(void *, int, MPI_Datatype, int, int, MPI_Comm, MPI_Status *);
extern int __real_MPI_Wait(MPI_Request *, MPI_Status *);
extern int __real_MPI_Waitall(int, MPI_Request *, MPI_Status *);
extern int __real_MPI_Barrier(MPI_Comm);

static int Port_out_active, Port_out_regions, Port_out_joined, Port_out_copy, Port_out_memory;
static int Port_out_seen[Port_workers], Port_out_clocks[Port_workers];
static int Port_out_alloc[Port_workers], Port_out_free[Port_workers], Port_out_checked[Port_workers];
static void *Port_out_live[Port_workers][Port_live_capacity];
static double Port_out_before[4][Port_B + 2];
static int Port_out_messages, Port_out_mpi[32][4], Port_out_myid;

struct Port_out_region { void (*Port_function)(void *); void *Port_data; };
static void Port_out_worker(void *Port_data) {
  struct Port_out_region *Port_region = Port_data;
  int OMPID = omp_get_thread_num();
  Port_require(omp_get_level() == 1 && omp_get_num_threads() == Port_workers_expected);
  Port_require(OMPID < Port_workers_expected);
  Port_out_seen[OMPID]++;
  Port_region->Port_function(Port_region->Port_data);
}
void __wrap_GOMP_parallel(void (*Port_function)(void *), void *Port_data,
                          unsigned Port_threads, unsigned Port_flags) {
  if (!Port_out_active) {
    __real_GOMP_parallel(Port_function, Port_data, Port_threads, Port_flags);
    return;
  }
  Port_require(Port_out_regions++ == 0 && Port_threads == 0 && Port_flags == 0);
  struct Port_out_region Port_region = {Port_function, Port_data};
  __real_GOMP_parallel(Port_out_worker, &Port_region, Port_threads, Port_flags);
  Port_out_joined++;
}
void *__wrap_malloc(size_t Port_size) {
  void *Port_p = __real_malloc(Port_size);
  Port_require(Port_p != NULL || Port_size == 0);
  if (Port_out_active && omp_get_level()) {
    int OMPID = omp_get_thread_num(), Port_n = Port_out_alloc[OMPID]++;
    Port_require(Port_n < Port_live_capacity);
    Port_out_live[OMPID][Port_n] = Port_p;
  }
  return Port_p;
}
void __wrap_free(void *Port_p) {
  if (Port_out_active && omp_get_level()) {
    int OMPID = omp_get_thread_num(), Port_n = 0;
    while (Port_n < Port_out_alloc[OMPID] && Port_out_live[OMPID][Port_n] != Port_p) Port_n++;
    Port_require(Port_n < Port_out_alloc[OMPID]);
    int Port_first = OMPID * Matomnum / Port_workers_expected + 1;
    int Port_last = (OMPID + 1) * Matomnum / Port_workers_expected;
    /* Each leaf is read before its real free. Empty atom workers and the
     * original unused noncollinear scratch rows are never inspected. */
    if (Port_first <= Port_last && Port_n >= 11) {
      int spin = (Port_n - 11) / (1 + List_YOUSO[7]);
      int i = (Port_n - 11) % (1 + List_YOUSO[7]) - 1;
      int spinmax = SpinP_switch == 0 ? 0 : 1;
      int Gc_AN = M2G[Port_last], h_AN = FNAN[Gc_AN];
      int NO0 = Spe_Total_CNO[WhatSpecies[Gc_AN]];
      int NO1 = Spe_Total_CNO[WhatSpecies[natn[Gc_AN][h_AN]]];
      if (spin <= spinmax && i >= 0 && i < NO0) {
        Port_require(!memcmp(Port_p, Partial_DM[spin][Port_last][h_AN][i], sizeof(double) * NO1));
        Port_out_checked[OMPID] += NO1;
      }
    }
    Port_out_live[OMPID][Port_n] = NULL;
    Port_out_free[OMPID]++;
  }
  __real_free(Port_p);
}
void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_p) { __wrap_free(Port_p); }
void __wrap_dtime(double *Port_t) {
  if (Port_out_active && omp_get_level()) Port_out_clocks[omp_get_thread_num()]++;
  *Port_t = 0.;
}
void __wrap_port_dtime(double *Port_t) { __wrap_dtime(Port_t); }
void __wrap_Get_Grid_XYZ(int GN, double Cxyz[4]) { __real_Get_Grid_XYZ(GN, Cxyz); }
void __wrap_PrintMemory(char *Port_name, long Port_size, char *Port_mode) {
  Port_require(Port_mode == NULL && Port_size >= 0);
  if (Port_out_active) {
    Port_require(strstr(Port_name, "Data_Grid_Copy_B2C_2:") == Port_name);
    Port_out_memory++;
  }
}
void __wrap_port_PrintMemory(char *Port_name, long Port_size, char *Port_mode) {
  __wrap_PrintMemory(Port_name, Port_size, Port_mode);
}
/* level_fileout=0 is explicit input state. This unrelated XC output branch
 * must fail if reached, rather than supplying any replacement XC values. */
void __wrap_Set_XC_Grid(int SCF_iter, int XC_P_switch, int XC_switch,
                       double *Den0, double *Den1, double *Den2, double *Den3,
                       double *Vxc0, double *Vxc1, double *Vxc2, double *Vxc3,
                       double ***dEXC_dGD, double ***dDen_Grid) {
  (void)SCF_iter; (void)XC_P_switch; (void)XC_switch;
  (void)Den0; (void)Den1; (void)Den2; (void)Den3;
  (void)Vxc0; (void)Vxc1; (void)Vxc2; (void)Vxc3; (void)dEXC_dGD; (void)dDen_Grid;
  abort();
}
void __wrap_Data_Grid_Copy_B2C_2(double **data_B, double **data_C) {
  Port_require(Port_out_active && Port_out_joined == 1 && Port_out_copy++ == 0);
  for (int spin = 0; spin < 4; spin++)
    memcpy(Port_out_before[spin], data_B[spin], sizeof(Port_out_before[spin]));
  __real_Data_Grid_Copy_B2C_2(data_B, data_C);
  for (int spin = 0; spin <= SpinP_switch; spin++) for (int LN = 0; LN < Port_copy; LN++) {
    int BN = Index_Snd_Grid_B2C[Port_out_myid][LN];
    int CN = Index_Rcv_Grid_B2C[Port_out_myid][LN];
    Port_require(!memcmp(&data_C[spin][CN], &data_B[spin][BN], sizeof(double)));
  }
}
static void Port_out_message(int Port_kind, int Port_peer, int Port_count) {
  if (!Port_out_active) return;
  Port_require(!omp_get_level() && Port_out_joined == 1 && Port_out_messages < 32);
  int *Port_row = Port_out_mpi[Port_out_messages++];
  Port_row[0] = Port_kind; Port_row[1] = Port_out_copy;
  Port_row[2] = Port_peer; Port_row[3] = Port_count;
}
int __wrap_MPI_Isend(const void *Port_data, int Port_count, MPI_Datatype Port_type,
                     int Port_peer, int Port_tag, MPI_Comm Port_comm, MPI_Request *Port_request) {
  Port_require(Port_type == MPI_DOUBLE && Port_tag == 999 && Port_comm == mpi_comm_level1);
  Port_out_message(0, Port_peer, Port_count);
  return __real_MPI_Isend(Port_data, Port_count, Port_type, Port_peer, Port_tag, Port_comm, Port_request);
}
int __wrap_MPI_Recv(void *Port_data, int Port_count, MPI_Datatype Port_type,
                    int Port_peer, int Port_tag, MPI_Comm Port_comm, MPI_Status *Port_status) {
  Port_require(Port_type == MPI_DOUBLE && Port_tag == 999 && Port_comm == mpi_comm_level1);
  Port_out_message(1, Port_peer, Port_count);
  return __real_MPI_Recv(Port_data, Port_count, Port_type, Port_peer, Port_tag, Port_comm, Port_status);
}
int __wrap_MPI_Irecv(void *Port_data, int Port_count, MPI_Datatype Port_type,
                     int Port_peer, int Port_tag, MPI_Comm Port_comm, MPI_Request *Port_request) {
  Port_require(Port_type == MPI_DOUBLE && Port_tag == 999 && Port_comm == mpi_comm_level1);
  Port_out_message(2, Port_peer, Port_count);
  return __real_MPI_Irecv(Port_data, Port_count, Port_type, Port_peer, Port_tag, Port_comm, Port_request);
}
int __wrap_MPI_Wait(MPI_Request *Port_request, MPI_Status *Port_status) {
  Port_out_message(3, -1, 1);
  return __real_MPI_Wait(Port_request, Port_status);
}
int __wrap_MPI_Waitall(int Port_count, MPI_Request *Port_requests, MPI_Status *Port_statuses) {
  Port_out_message(4, -1, Port_count);
  return __real_MPI_Waitall(Port_count, Port_requests, Port_statuses);
}
int __wrap_MPI_Barrier(MPI_Comm Port_comm) {
  Port_out_message(5, -1, 0);
  return __real_MPI_Barrier(Port_comm);
}
int __wrap_port_MPI_Barrier(MPI_Comm Port_comm) { return __wrap_MPI_Barrier(Port_comm); }

static void Port_out_setup(int myid, int numprocs) {
  Partial_DM = Port_density_setup(myid, numprocs);
  Ngrid1 = numprocs; Ngrid2 = 1; Ngrid3 = Port_B;
  Spe_Total_CNO[0] = Spe_Total_NO[0];
  Grid_Origin[3] = .0078125;
  Density_Grid_B = Port_rows(Port_B);
  Density_Grid = Port_rows(My_NumGridC);
  Spe_WhatAtom = Port_zero(1, sizeof(int)); Spe_WhatAtom[0] = 6;
  strcpy(Atom_Symbol[6], "C");
  Spe_Core_Charge = Port_zero(1, sizeof(double)); Spe_Core_Charge[0] = 4.;
  InitN_USpin = Port_zero(atomnum + 1, sizeof(double));
  InitN_DSpin = Port_zero(atomnum + 1, sizeof(double));
  for (int Gc_AN = 1; Gc_AN <= atomnum; Gc_AN++) {
    double *Port_row = Port_zero(32, sizeof(double));
    memcpy(Port_row, Gxyz[Gc_AN], 4 * sizeof(double));
    free(Gxyz[Gc_AN]); Gxyz[Gc_AN] = Port_row;
    InitN_USpin[Gc_AN] = InitN_DSpin[Gc_AN] = 2.;
    for (int i = 17; i <= 19; i++) Gxyz[Gc_AN][i] = (Gc_AN + i) / 257.;
  }
  atv_ijk = Port_zero(2, sizeof(*atv_ijk));
  for (int i = 0; i < 2; i++) atv_ijk[i] = Port_zero(4, sizeof(**atv_ijk));
  atv_ijk[1][1] = 1;
  strcpy(filepath, "./");
  level_stdout = level_fileout = specified_system = LNAO_calc_flag = LNBO_calc_flag = 0;
  CWF_fileout_flag = MO_fileout = NHO_fileout = NBO_fileout = Dos_fileout = Cnt_switch = 0;
}

static void Port_out_case(int Port_case, const int Port_profile[5], int myid, int numprocs) {
  const int Port_sizes[3][2] = {{11, 9}, {3, 0}, {0, 0}};
  cal_partial_charge = Port_profile[0]; SpinP_switch = Port_profile[1];
  OutData_bin_flag = Port_profile[2]; int Port_shape = Port_profile[3]; Solver = Port_profile[4];
  snprintf(filename, 500, "out-case-%d", Port_case);
  memset(Port_out_seen, 0, sizeof(Port_out_seen));
  memset(Port_out_clocks, 0, sizeof(Port_out_clocks));
  memset(Port_out_alloc, 0, sizeof(Port_out_alloc));
  memset(Port_out_free, 0, sizeof(Port_out_free));
  memset(Port_out_checked, 0, sizeof(Port_out_checked));
  Port_out_regions = Port_out_joined = Port_out_copy = Port_out_messages = Port_out_memory = 0;
  for (int Gc_AN = 1; Gc_AN <= atomnum; Gc_AN++)
    GridN_Atom[Gc_AN] = Port_sizes[Port_shape][(Gc_AN - 1) % Port_local];
  for (int Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++) {
    int Gc_AN = M2G[Mc_AN], Port_size = GridN_Atom[Gc_AN];
    for (int Nc = 0; Nc < Port_points; Nc++) GridListAtom[Mc_AN][Nc] = Port_GN(myid, Mc_AN, Nc, numprocs);
    for (int h_AN = 0; h_AN < 3; h_AN++) {
      int Port_neighbor = GridN_Atom[natn[Gc_AN][h_AN]];
      int Port_n = Port_size < Port_neighbor ? Port_size : Port_neighbor;
      if (h_AN == 2 && Port_shape == 0) Port_n -= 4;
      NumOLG[Mc_AN][h_AN] = Port_n;
      for (int Nog = 0; Nog < Port_n; Nog++) {
        GListTAtoms1[Mc_AN][h_AN][Nog] = h_AN == 0 ? Nog : Port_size - 1 - Nog;
        GListTAtoms2[Mc_AN][h_AN][Nog] = Nog;
      }
    }
  }
  for (int ID = 0; ID < numprocs; ID++) Num_Snd_Grid_A2B[ID] = Num_Rcv_Grid_A2B[ID] = 0;
  for (int ID = 0; ID < numprocs; ID++) for (int Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++)
    for (int Nc = 0; Nc < Port_sizes[Port_shape][Mc_AN - 1]; Nc++) {
      int GN = Port_GN(ID, Mc_AN, Nc, numprocs), Port_dest = GN / Port_B;
      if (ID == myid) Num_Snd_Grid_A2B[Port_dest]++;
      if (Port_dest == myid) {
        int LN = Num_Rcv_Grid_A2B[ID]++;
        Index_Rcv_Grid_A2B[ID][3 * LN] = GN % Port_B;
        Index_Rcv_Grid_A2B[ID][3 * LN + 1] = ID * Port_local + Mc_AN;
        Index_Rcv_Grid_A2B[ID][3 * LN + 2] = Nc % 2;
      }
    }
  for (int spin = 0; spin < 4; spin++) {
    for (int BN = 0; BN < Port_B + 2; BN++)
      Port_out_before[spin][BN] = Density_Grid_B[spin][BN] = (spin + 1.) / 8. + (BN + 1.) / 257.;
    for (int CN = 0; CN < My_NumGridC + 2; CN++) Density_Grid[spin][CN] = -2000. - spin;
  }
  Set_Orbitals_Grid(0);
  Port_out_active = 1;
  char Port_input[] = "finite-state-no-input-file";
  Port_require(OutData(Port_input) == 0.);
  Port_out_active = 0;
  MPI_Barrier(mpi_comm_level1);
  Port_require(Port_out_regions == cal_partial_charge && Port_out_joined == cal_partial_charge);
  Port_require(Port_out_copy == cal_partial_charge && Port_out_memory == (Port_case == 1 ? 2 : 0));
  printf("OUT_CASE %d %d %d %d %d %d %d %d %d\n", Port_case, cal_partial_charge, SpinP_switch,
         OutData_bin_flag, Port_shape, Solver, myid, numprocs, Port_workers_expected);
  if (cal_partial_charge) for (int Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++)
    for (int h_AN = 0; h_AN <= FNAN[M2G[Mc_AN]]; h_AN++)
      printf("OUT_OVERLAP %d %d %d %d\n", Mc_AN, h_AN, NumOLG[Mc_AN][h_AN],
             G2ID[natn[M2G[Mc_AN]][h_AN]] == myid);
  for (int OMPID = 0; OMPID < Port_workers_expected; OMPID++) {
    int Port_first = OMPID * Matomnum / Port_workers_expected + 1;
    int Port_last = (OMPID + 1) * Matomnum / Port_workers_expected;
    int Port_n = cal_partial_charge ? 11 + (SpinP_switch + 1) * (1 + List_YOUSO[7]) : 0;
    int Port_check = cal_partial_charge && Port_first <= Port_last ?
      (SpinP_switch == 0 ? 1 : 2) * Spe_Total_CNO[0] * Spe_Total_CNO[0] : 0;
    Port_require(Port_out_seen[OMPID] == cal_partial_charge);
    Port_require(Port_out_alloc[OMPID] == Port_n && Port_out_free[OMPID] == Port_n);
    Port_require(Port_out_clocks[OMPID] == cal_partial_charge * 2 * (Port_last - Port_first + 1));
    Port_require(Port_out_checked[OMPID] == Port_check);
    for (int i = 0; i < Port_live_capacity; i++) Port_require(Port_out_live[OMPID][i] == NULL);
    printf("OUT_WORKER %d %d %d %d %d %d %d %d\n", OMPID, Port_first, Port_last,
           Port_out_seen[OMPID], Port_n, Port_out_free[OMPID], Port_out_clocks[OMPID], Port_check);
  }
  for (int spin = 0; spin < 4; spin++) for (int i = 0; i < 2; i++) {
    double Port_pad = (spin + 1.) / 8. + (Port_B + i + 1.) / 257.;
    Port_require(Density_Grid_B[spin][Port_B + i] == Port_pad);
    Port_require(Density_Grid[spin][My_NumGridC + i] == -2000. - spin);
  }
  double *Port_before[4];
  for (int spin = 0; spin < 4; spin++) Port_before[spin] = Port_out_before[spin];
  Port_print_rows("OUT_BEFORE", Port_before, Port_B);
  Port_print_rows("OUT_B", Density_Grid_B, Port_B);
  Port_print_rows("OUT_C", Density_Grid, My_NumGridC);
  for (int i = 0; i < Port_out_messages; i++)
    printf("OUT_MPI %d %d %d %d\n", Port_out_mpi[i][0], Port_out_mpi[i][1], Port_out_mpi[i][2], Port_out_mpi[i][3]);
  printf("OUT_END %d %d %d %d\n", Port_out_regions, Port_out_copy, Port_out_messages, Port_out_memory);
}

#ifndef Port_out_main
#define Port_out_main main
#endif
int Port_out_main(int argc, char **argv) {
  Port_require(argc == 2);
  MPI_Init(&argc, &argv); mpi_comm_level1 = MPI_COMM_WORLD;
  int myid, numprocs;
  MPI_Comm_rank(mpi_comm_level1, &myid); MPI_Comm_size(mpi_comm_level1, &numprocs);
  Port_out_myid = myid; Port_workers_expected = atoi(argv[1]);
  Port_require((numprocs == 1 || numprocs == 2) &&
               (Port_workers_expected == 1 || Port_workers_expected == 2 || Port_workers_expected == 4));
  omp_set_dynamic(0); omp_set_num_threads(Port_workers_expected);
  Port_out_setup(myid, numprocs);
  char Port_path[64]; snprintf(Port_path, sizeof(Port_path), "rank-%d.txt", myid);
  Port_require(freopen(Port_path, "wx", stdout) != NULL);
  const int Port_profiles[7][5] = {
    {0, 0, 0, 0, 2}, {1, 0, 0, 0, 2}, {1, 0, 1, 1, 2},
    {1, 1, 0, 0, 2}, {1, 1, 1, 1, 4}, {1, 3, 1, 0, 2}, {1, 3, 0, 2, 2}
  };
  for (int Port_case = 0; Port_case < 7; Port_case++) Port_out_case(Port_case, Port_profiles[Port_case], myid, numprocs);
  Port_require(fclose(stdout) == 0);
  MPI_Finalize();
  return 0;
}
