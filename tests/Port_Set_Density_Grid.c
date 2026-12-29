/* Reuse the accepted orbital raw state and its actual C/Rust initialization.
 * Only test setup and observations live here; density/contraction/copy/spin
 * calculations are all calls to the corresponding product implementation. */
#define main Port_orbital_unused_main
#define __wrap_malloc Port_orbital_malloc
#define __wrap_free Port_orbital_free
#define __wrap_port_malloc Port_orbital_port_malloc
#define __wrap_port_free Port_orbital_port_free
#define __wrap_dtime Port_orbital_dtime
#define __wrap_port_dtime Port_orbital_port_dtime
#include "Port_Set_Orbitals_Grid.c"
#undef main
#undef __wrap_malloc
#undef __wrap_free
#undef __wrap_port_malloc
#undef __wrap_port_free
#undef __wrap_dtime
#undef __wrap_port_dtime

extern int SpinP_switch, Cnt_switch, Solver, My_NumGridB_AB, My_NumGridC, My_NumGridD;
extern int ***GListTAtoms2, ***Spe_Trans_Orbital;
extern int *F_Snd_Num, *F_Rcv_Num, *F_TopMAN, **Snd_GAN, **Snd_MAN, **Rcv_GAN;
extern Type_Orbs_Grid ***COrbs_Grid;
extern double **Density_Grid_D;
extern int NN_A2B_S, NN_A2B_R, *Num_Snd_Grid_A2B, *Num_Rcv_Grid_A2B, **Index_Rcv_Grid_A2B;
extern int NN_B2C_S, NN_B2C_R, *Num_Snd_Grid_B2C, *Num_Rcv_Grid_B2C;
extern int *ID_NN_B2C_S, *ID_NN_B2C_R, *GP_B2C_S, *GP_B2C_R;
extern int **Index_Snd_Grid_B2C, **Index_Rcv_Grid_B2C;
extern int NN_B2D_S, NN_B2D_R, *Num_Snd_Grid_B2D, *Num_Rcv_Grid_B2D;
extern int *ID_NN_B2D_S, *ID_NN_B2D_R, *GP_B2D_S, *GP_B2D_R;
extern int **Index_Snd_Grid_B2D, **Index_Rcv_Grid_B2D;
extern double Set_Density_Grid(int, int, double *****, double **);
extern void Data_Grid_Copy_B2C_2(double **, double **);
extern void Data_Grid_Copy_B2C_1(double *, double *);
extern void diagonalize_nc_density(double **);
extern void __real_EulerAngle_Spin(int, double, double, double, double, double, double,
                                  double *, double *, double *, double *);

enum { Port_B = 64, Port_copy = 8, Port_live_capacity = 256 };
static int Port_density_active, Port_scratch_points, Port_workers_expected;
static int Port_density_allocations[Port_workers], Port_density_frees[Port_workers];
static void *Port_density_live[Port_workers][Port_live_capacity];
static void *Port_scratch[Port_workers][4];
static double Port_scratch_last[Port_workers][4][Port_points];
static int Port_spin_calls[Port_workers];

#ifndef PORT_GRID_CUSTOM_WRAPPERS
void *__wrap_malloc(size_t Port_size) {
  void *Port_p = __real_malloc(Port_size);
  Port_require(Port_p != NULL || Port_size == 0);
  if (Port_density_active && omp_get_level()) {
    int OMPID = omp_get_thread_num();
    int Port_n = Port_density_allocations[OMPID]++;
    Port_require(omp_get_num_threads() == Port_workers_expected && Port_n < Port_live_capacity);
    Port_density_live[OMPID][Port_n] = Port_p;
    int Port_first = 11 + (SpinP_switch + 1) * (1 + List_YOUSO[7]);
    if (Port_n >= Port_first) {
      Port_require(Port_n - Port_first <= SpinP_switch);
      Port_require(Port_size == sizeof(double) * Port_scratch_points);
      Port_scratch[OMPID][Port_n - Port_first] = Port_p;
    }
  }
  return Port_p;
}

void __wrap_free(void *Port_p) {
  if (Port_density_active && omp_get_level()) {
    int OMPID = omp_get_thread_num(), i;
    for (i = 0; i < Port_density_allocations[OMPID] && Port_density_live[OMPID][i] != Port_p; i++) {}
    Port_require(i < Port_density_allocations[OMPID]);
    Port_density_live[OMPID][i] = NULL;
    Port_density_frees[OMPID]++;
    for (int spin = 0; spin <= SpinP_switch; spin++) if (Port_p == Port_scratch[OMPID][spin]) {
      if (Port_scratch_points) memcpy(Port_scratch_last[OMPID][spin], Port_p, sizeof(double) * Port_scratch_points);
      Port_scratch[OMPID][spin] = NULL;
    }
  }
  __real_free(Port_p);
}
void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_p) { __wrap_free(Port_p); }
/* Clock-only quantities are deliberately excluded from the physical oracle. */
void __wrap_dtime(double *Port_t) { *Port_t = 0.; }
void __wrap_port_dtime(double *Port_t) { __wrap_dtime(Port_t); }
void __wrap_PrintMemory(char *Port_name, long Port_size, char *Port_mode) {
  (void)Port_name; (void)Port_size; (void)Port_mode;
}
void __wrap_port_PrintMemory(char *Port_name, long Port_size, char *Port_mode) {
  __wrap_PrintMemory(Port_name, Port_size, Port_mode);
}
void __wrap_EulerAngle_Spin(int quickcalc_flag, double Re11, double Re22, double Re12,
                          double Im12, double Re21, double Im21, double *Nup, double *Ndown,
                          double *t, double *p) {
  int OMPID = omp_get_thread_num();
  Port_require(omp_get_num_threads() == Port_workers_expected);
  Port_spin_calls[OMPID]++;
  __real_EulerAngle_Spin(quickcalc_flag, Re11, Re22, Re12, Im12, Re21, Im21, Nup, Ndown, t, p);
}
#endif

static double **Port_rows(int Port_size) {
  double **Port_data = Port_zero(4, sizeof(*Port_data));
  for (int spin = 0; spin < 4; spin++) Port_data[spin] = Port_zero(Port_size + 2, sizeof(**Port_data));
  return Port_data;
}

static void Port_copy_setup(int numprocs, int *Port_NN_S, int *Port_NN_R,
                            int **Port_num_S, int **Port_num_R, int **Port_ID_S, int **Port_ID_R,
                            int **Port_GP_S, int **Port_GP_R, int ***Port_index_S, int ***Port_index_R,
                            int Port_stride) {
  *Port_NN_S = *Port_NN_R = numprocs;
  *Port_num_S = Port_zero(numprocs, sizeof(int));
  *Port_num_R = Port_zero(numprocs, sizeof(int));
  *Port_ID_S = Port_zero(numprocs, sizeof(int));
  *Port_ID_R = Port_zero(numprocs, sizeof(int));
  *Port_GP_S = Port_zero(numprocs + 1, sizeof(int));
  *Port_GP_R = Port_zero(numprocs + 1, sizeof(int));
  *Port_index_S = Port_zero(numprocs, sizeof(int *));
  *Port_index_R = Port_zero(numprocs, sizeof(int *));
  for (int ID = 0; ID < numprocs; ID++) {
    (*Port_num_S)[ID] = (*Port_num_R)[ID] = Port_copy;
    (*Port_ID_S)[ID] = (*Port_ID_R)[ID] = ID;
    (*Port_GP_S)[ID] = (*Port_GP_R)[ID] = ID * Port_copy;
    (*Port_index_S)[ID] = Port_zero(Port_copy, sizeof(int));
    (*Port_index_R)[ID] = Port_zero(Port_copy, sizeof(int));
    for (int LN = 0; LN < Port_copy; LN++) {
      (*Port_index_S)[ID][LN] = (LN * Port_stride + ID) % Port_B;
      (*Port_index_R)[ID][LN] = ID * Port_copy + LN;
    }
  }
  (*Port_GP_S)[numprocs] = (*Port_GP_R)[numprocs] = numprocs * Port_copy;
}

static double *****Port_density_setup(int myid, int numprocs) {
  Port_setup(myid, numprocs);
  Ngrid1 = 2; Ngrid2 = 1; Ngrid3 = Port_B;
  Solver = 2;
  My_NumGridB_AB = Port_B;
  My_NumGridC = My_NumGridD = numprocs * Port_copy;
  Density_Grid_D = Port_rows(My_NumGridD);
  GListTAtoms2 = Port_zero(Port_local + 1, sizeof(*GListTAtoms2));
  for (int Mc_AN = 0; Mc_AN <= Port_local; Mc_AN++) {
    GListTAtoms2[Mc_AN] = Port_zero(3, sizeof(**GListTAtoms2));
    for (int h_AN = 0; h_AN < 3; h_AN++)
      GListTAtoms2[Mc_AN][h_AN] = Port_zero(Port_points, sizeof(***GListTAtoms2));
  }
  Spe_Trans_Orbital = Port_zero(1, sizeof(*Spe_Trans_Orbital));
  Spe_Trans_Orbital[0] = Port_zero(Port_basis, sizeof(**Spe_Trans_Orbital));
  for (int L0 = 0; L0 < Port_l; L0++) for (int M0 = 0; M0 <= 2 * L0; M0++) {
    int al = L0 * L0 + M0;
    Spe_Trans_Orbital[0][al] = Port_zero(2, sizeof(***Spe_Trans_Orbital));
    Spe_Trans_Orbital[0][al][0] = 2 * L0 * L0 + M0;
    Spe_Trans_Orbital[0][al][1] = 2 * L0 * L0 + M0 + 2 * L0 + 1;
  }
  COrbs_Grid = Port_zero(atomnum + 1, sizeof(*COrbs_Grid));
  for (int Mc_AN = 0; Mc_AN <= atomnum; Mc_AN++) {
    COrbs_Grid[Mc_AN] = Port_zero(Port_basis, sizeof(**COrbs_Grid));
    for (int i = 0; i < Port_basis; i++) COrbs_Grid[Mc_AN][i] = Port_zero(Port_points, sizeof(***COrbs_Grid));
  }
  F_Snd_Num = Port_zero(numprocs, sizeof(int));
  F_Rcv_Num = Port_zero(numprocs, sizeof(int));
  F_TopMAN = Port_zero(numprocs, sizeof(int));
  Snd_GAN = Port_zero(numprocs, sizeof(int *));
  Snd_MAN = Port_zero(numprocs, sizeof(int *));
  Rcv_GAN = Port_zero(numprocs, sizeof(int *));
  for (int ID = 0; ID < numprocs; ID++) if (ID != myid) {
    F_Snd_Num[ID] = F_Rcv_Num[ID] = Port_local;
    F_TopMAN[ID] = Port_local + 1;
    Snd_GAN[ID] = Port_zero(Port_local, sizeof(int));
    Snd_MAN[ID] = Port_zero(Port_local, sizeof(int));
    Rcv_GAN[ID] = Port_zero(Port_local, sizeof(int));
    for (int n = 0; n < Port_local; n++) {
      Snd_GAN[ID][n] = myid * Port_local + n + 1;
      Snd_MAN[ID][n] = n + 1;
      Rcv_GAN[ID][n] = ID * Port_local + n + 1;
    }
  }
  NN_A2B_S = NN_A2B_R = numprocs;
  Num_Snd_Grid_A2B = Port_zero(numprocs, sizeof(int));
  Num_Rcv_Grid_A2B = Port_zero(numprocs, sizeof(int));
  Index_Rcv_Grid_A2B = Port_zero(numprocs, sizeof(int *));
  for (int ID = 0; ID < numprocs; ID++)
    Index_Rcv_Grid_A2B[ID] = Port_zero(3 * Port_local * Port_points, sizeof(int));
  Port_copy_setup(numprocs, &NN_B2C_S, &NN_B2C_R, &Num_Snd_Grid_B2C, &Num_Rcv_Grid_B2C,
                  &ID_NN_B2C_S, &ID_NN_B2C_R, &GP_B2C_S, &GP_B2C_R,
                  &Index_Snd_Grid_B2C, &Index_Rcv_Grid_B2C, 7);
  Port_copy_setup(numprocs, &NN_B2D_S, &NN_B2D_R, &Num_Snd_Grid_B2D, &Num_Rcv_Grid_B2D,
                  &ID_NN_B2D_S, &ID_NN_B2D_R, &GP_B2D_S, &GP_B2D_R,
                  &Index_Snd_Grid_B2D, &Index_Rcv_Grid_B2D, 5);
  double *****CDM = Port_zero(4, sizeof(*CDM));
  const double Port_spin_scale[4] = {1., .5, .125, -.0625};
  for (int spin = 0; spin < 4; spin++) {
    CDM[spin] = Port_zero(Port_local + 1, sizeof(**CDM));
    for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++) {
      CDM[spin][Mc_AN] = Port_zero(3, sizeof(***CDM));
      for (int h_AN = 0; h_AN < 3; h_AN++) {
        CDM[spin][Mc_AN][h_AN] = Port_zero(Port_basis, sizeof(****CDM));
        for (int i = 0; i < Port_basis; i++) {
          CDM[spin][Mc_AN][h_AN][i] = Port_zero(Port_basis, sizeof(*****CDM));
          for (int j = 0; j < Port_basis; j++)
            CDM[spin][Mc_AN][h_AN][i][j] = Port_spin_scale[spin] *
              ((i == j && h_AN == 0 ? 1. : 0.) + (1 + ((i + j + Mc_AN + myid) % 7)) / (257. * (h_AN + 1)));
        }
      }
    }
  }
  return CDM;
}

static int Port_GN(int Port_rank, int Mc_AN, int Nc, int numprocs) {
  int Port_plane = numprocs == 2 ? (Port_rank + Nc % 2) % 2 : 0;
  return Port_plane * Port_B + (Mc_AN - 1) * 32 + Nc;
}

static void Port_print_rows(const char *Port_name, double **Port_data, int Port_size) {
  for (int spin = 0; spin < 4; spin++) {
    printf("%s %d", Port_name, spin);
    for (int Nc = 0; Nc < Port_size + 2; Nc++) {
      uint64_t Port_bits;
      Port_require(isfinite(Port_data[spin][Nc]));
      memcpy(&Port_bits, &Port_data[spin][Nc], sizeof(Port_bits));
      printf(" %016" PRIx64, Port_bits);
    }
    putchar('\n');
  }
}

static void Port_density_case(int Port_profile, int Port_shape, int myid, int numprocs,
                              double *****CDM, double **Port_Bgrid, double **Port_Cgrid) {
  const int Port_sizes[3][2] = {{11, 9}, {3, 0}, {0, 0}};
  int Cnt_kind = Port_profile == 1, Calc_CntOrbital_ON = Port_profile == 2;
  Cnt_switch = Port_profile != 0;
  Spe_Total_CNO[0] = Port_profile == 0 ? 50 : 25;
  Port_scratch_points = Port_sizes[Port_shape][0];
  memset(Port_count, 0, sizeof(Port_count));
  memset(Port_density_allocations, 0, sizeof(Port_density_allocations));
  memset(Port_density_frees, 0, sizeof(Port_density_frees));
  memset(Port_scratch_last, 0, sizeof(Port_scratch_last));
  memset(Port_spin_calls, 0, sizeof(Port_spin_calls));
  for (int Gc_AN = 1; Gc_AN <= atomnum; Gc_AN++) GridN_Atom[Gc_AN] = Port_sizes[Port_shape][(Gc_AN - 1) % 2];
  for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++) {
    int Gc_AN = M2G[Mc_AN], Port_size = GridN_Atom[Gc_AN];
    for (int Nc = 0; Nc < Port_points; Nc++) {
      GridListAtom[Mc_AN][Nc] = Port_GN(myid, Mc_AN, Nc, numprocs);
      for (int i = 0; i < Port_basis; i++) Orbs_Grid[Mc_AN][Nc][i] = 0.f;
    }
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
  for (int ID = 0; ID < numprocs; ID++) {
    for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++) for (int Nc = 0; Nc < Port_sizes[Port_shape][Mc_AN - 1]; Nc++) {
      int GN = Port_GN(ID, Mc_AN, Nc, numprocs), Port_dest = (GN / Port_B) * numprocs / 2;
      if (ID == myid) Num_Snd_Grid_A2B[Port_dest]++;
      if (Port_dest == myid) {
        int LN = Num_Rcv_Grid_A2B[ID]++;
        Index_Rcv_Grid_A2B[ID][3 * LN] = GN % Port_B;
        Index_Rcv_Grid_A2B[ID][3 * LN + 1] = ID * Port_local + Mc_AN;
        Index_Rcv_Grid_A2B[ID][3 * LN + 2] = 0;
      }
    }
  }
  for (int Mc_AN = 0; Mc_AN <= atomnum; Mc_AN++) for (int i = 0; i < Port_basis; i++)
    for (int Nc = 0; Nc < Port_points; Nc++) COrbs_Grid[Mc_AN][i][Nc] = -4321.f;
  for (int spin = 0; spin < 4; spin++) {
    for (int Nc = 0; Nc < Port_B + 2; Nc++) Port_Bgrid[spin][Nc] = -1000. - spin;
    for (int Nc = 0; Nc < My_NumGridC + 2; Nc++) Port_Cgrid[spin][Nc] = -2000. - spin;
    for (int Nc = 0; Nc < My_NumGridD + 2; Nc++) Density_Grid_D[spin][Nc] = -3000. - spin;
  }
  Set_Orbitals_Grid(Cnt_kind);
  Port_density_active = 1;
  Set_Density_Grid(Cnt_kind, Calc_CntOrbital_ON, CDM, Port_Bgrid);
  Port_density_active = 0;
  Data_Grid_Copy_B2C_2(Port_Bgrid, Port_Cgrid);
  double *Port_scalar = Port_zero(My_NumGridC + 2, sizeof(double));
  Data_Grid_Copy_B2C_1(Port_Bgrid[0], Port_scalar);
  for (int CN = 0; CN < My_NumGridC; CN++) Port_require(Port_scalar[CN] == Port_Cgrid[0][CN]);
  free(Port_scalar);
  for (int spin = 0; spin < 4; spin++) for (int i = 0; i < 2; i++) {
    Port_require(Port_Bgrid[spin][Port_B + i] == -1000. - spin);
    Port_require(Port_Cgrid[spin][My_NumGridC + i] == -2000. - spin);
    Port_require(Density_Grid_D[spin][My_NumGridD + i] == -3000. - spin);
  }
  printf("CASE %d %d %d %d %d %d\n", Port_profile, Port_shape, SpinP_switch, myid, numprocs, Port_workers_expected);
  for (int OMPID = 0; OMPID < Port_workers; OMPID++) {
    int Port_expected = OMPID < Port_workers_expected ? 11 + (SpinP_switch + 1) * (2 + Port_basis) : 0;
    Port_require(Port_density_allocations[OMPID] == Port_expected && Port_density_frees[OMPID] == Port_expected);
    for (int i = 0; i < Port_live_capacity; i++) Port_require(Port_density_live[OMPID][i] == NULL);
    printf("WORKER %d %d %d\n", OMPID, Port_density_allocations[OMPID], Port_density_frees[OMPID]);
    if (OMPID < Port_workers_expected) for (int spin = 0; spin <= SpinP_switch; spin++) {
      printf("SCRATCH %d %d", OMPID, spin);
      for (int Nc = 0; Nc < Port_scratch_points; Nc++) {
        uint64_t Port_bits;
        memcpy(&Port_bits, &Port_scratch_last[OMPID][spin][Nc], sizeof(Port_bits));
        Port_require(isfinite(Port_scratch_last[OMPID][spin][Nc]));
        printf(" %016" PRIx64, Port_bits);
      }
      putchar('\n');
    }
  }
  Port_print_rows("B", Port_Bgrid, Port_B);
  Port_print_rows("C", Port_Cgrid, My_NumGridC);
  Port_print_rows("D", Density_Grid_D, My_NumGridD);
  for (int Mc_AN = 1; Mc_AN <= atomnum; Mc_AN++) for (int i = 0; i < Port_basis; i++) {
    printf("CORBS %d %d", Mc_AN, i);
    for (int Nc = 0; Nc < Port_points; Nc++) {
      uint32_t Port_bits;
      memcpy(&Port_bits, &COrbs_Grid[Mc_AN][i][Nc], sizeof(Port_bits));
      int Port_changed = Port_profile == 2 && i < Spe_Total_CNO[0] && Nc < GridN_Atom[F_M2G[Mc_AN]];
      Port_require(isfinite(COrbs_Grid[Mc_AN][i][Nc]));
      Port_require(Port_changed ? COrbs_Grid[Mc_AN][i][Nc] != -4321.f : COrbs_Grid[Mc_AN][i][Nc] == -4321.f);
      printf(" %08" PRIx32, Port_bits);
    }
    putchar('\n');
  }
  if (SpinP_switch == 3) {
    diagonalize_nc_density(Port_Bgrid);
    Port_print_rows("NC_B", Port_Bgrid, Port_B);
    Port_print_rows("NC_D", Density_Grid_D, My_NumGridD);
    for (int OMPID = 0; OMPID < Port_workers_expected; OMPID++) {
      int Port_expected = (Port_B + Port_workers_expected - 1 - OMPID) / Port_workers_expected
                        + (My_NumGridD + Port_workers_expected - 1 - OMPID) / Port_workers_expected;
      Port_require(Port_spin_calls[OMPID] == Port_expected);
      printf("NC_WORKER %d %d\n", OMPID, Port_spin_calls[OMPID]);
    }
  }
  printf("END %d %d %d\n", Port_sizes[Port_shape][0], Port_sizes[Port_shape][1], Num_Rcv_Grid_A2B[(myid + 1) % numprocs]);
}

#ifndef Port_density_main
#define Port_density_main main
#endif
int Port_density_main(int argc, char **argv) {
  Port_require(argc == 2);
  MPI_Init(&argc, &argv);
  mpi_comm_level1 = MPI_COMM_WORLD;
  int myid, numprocs;
  MPI_Comm_rank(mpi_comm_level1, &myid);
  MPI_Comm_size(mpi_comm_level1, &numprocs);
  Port_workers_expected = atoi(argv[1]);
  Port_require((numprocs == 1 || numprocs == 2) && (Port_workers_expected == 1 || Port_workers_expected == 2 || Port_workers_expected == 4));
  omp_set_dynamic(0);
  omp_set_num_threads(Port_workers_expected);
  double *****CDM = Port_density_setup(myid, numprocs);
  double **Port_Bgrid = Port_rows(Port_B), **Port_Cgrid = Port_rows(My_NumGridC);
  char Port_path[64];
  snprintf(Port_path, sizeof(Port_path), "rank-%d.txt", myid);
  Port_require(freopen(Port_path, "wx", stdout) != NULL);
  int Port_spins[3] = {0, 1, 3};
  for (int spin = 0; spin < 3; spin++) {
    SpinP_switch = Port_spins[spin];
    for (int Port_profile = 0; Port_profile < 3; Port_profile++) for (int Port_shape = 0; Port_shape < 3; Port_shape++)
      Port_density_case(Port_profile, Port_shape, myid, numprocs, CDM, Port_Bgrid, Port_Cgrid);
  }
  Port_require(fclose(stdout) == 0);
  MPI_Finalize();
  return 0;
}
