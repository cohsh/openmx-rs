/* The accepted orbital/density setup supplies finite raw inputs. The real
 * Hamiltonian -> Vpot -> XC chain, orbital interpolation and MPI copies run
 * unchanged. This file adds observations, not an alternate numerical kernel. */
#define PORT_GRID_CUSTOM_WRAPPERS
#define Port_density_main Port_ham_unused_density_main
#define __wrap_Get_Grid_XYZ Port_ham_unused_grid_observer
#include "Port_Set_Density_Grid.c"
#undef __wrap_Get_Grid_XYZ
#undef Port_density_main

extern int SpeciesNum, ProExpn_VNA, XC_switch, PCC_switch, E_Field_switch, Mixing_switch;
extern int F_Kin_flag, F_NL_flag, F_VNA_flag, F_Vxc_flag, F_VEF_flag, F_dVHart_flag;
extern int SO_switch, level_stdout, MYID_MPI_COMM_WORLD, Min_Grid_Index_D[4], Max_Grid_Index_D[4];
extern int CpyCell, ***ratv;
extern int **MGridListAtom, **atv_ijk, *Spe_Num_Mesh_VPS;
extern double GridVol, Grid_Origin[4], length_gtv[4], E_Field[3], *Spe_Atom_Cut1;
extern double **Spe_VPS_RV, **Spe_Vna, **PCCDensity_Grid_D;
extern double **Vpot_Grid, **Vpot_Grid_B, **Vxc_Grid_B, **Vxc_Grid_D;
extern double *VNA_Grid, *VNA_Grid_B, *VEF_Grid, *VEF_Grid_B, *dVHart_Grid_B;
extern double *****H, *****CntH, *****OLP, *****CntOLP, ****HVNA;
extern double Set_Hamiltonian(char *, int, int, int, int, int, int,
                              double *****, double *****, double *****, double *****);
extern double __real_VNAF(int, double);
extern void __real_GOMP_parallel(void (*)(void *), void *, unsigned, unsigned);
extern void __real_GOMP_barrier(void), __real_GOMP_loop_end(void);
extern int __real_MPI_Isend(const void *, int, MPI_Datatype, int, int, MPI_Comm, MPI_Request *);
extern int __real_MPI_Irecv(void *, int, MPI_Datatype, int, int, MPI_Comm, MPI_Request *);
extern int __real_MPI_Waitall(int, MPI_Request *, MPI_Status *);

static void Port_xc_team(int, int, int, int);
static void Port_xc_malloc(void *, size_t);
static void Port_xc_free(void *);
static int Port_ham_active, Port_ham_cntkind, Port_ham_regions, Port_ham_all_regions;
static int Port_ham_seen[8][Port_workers], Port_ham_alloc[Port_workers], Port_ham_free[Port_workers];
static int Port_ham_scratch[Port_workers], Port_ham_visits[Port_workers], Port_ham_vnas[Port_workers];
static int Port_ham_barriers[Port_workers];
static int Port_ham_grids[Port_workers][2 * Port_points];
static double Port_ham_values[Port_workers][2 * Port_points];
static void *Port_ham_live[Port_workers][8];
static int Port_ham_sends, Port_ham_receives, Port_ham_waits;
static double *****Port_ham_H0, *****Port_ham_HNL, *****Port_ham_CDM;

void *__wrap_malloc(size_t Port_size) {
  void *Port_p = __real_malloc(Port_size);
  Port_require(Port_p != NULL || Port_size == 0);
  Port_xc_malloc(Port_p, Port_size);
  if (Port_ham_active && omp_get_level()) {
    int OMPID = omp_get_thread_num(), Port_n = Port_ham_alloc[OMPID]++;
    Port_require(Port_n < 8 && omp_get_num_threads() == Port_workers_expected);
    int Port_no = Port_ham_cntkind ? Spe_Total_CNO[0] : Spe_Total_NO[0];
    Port_require(Port_size == (Port_n % 2 ? sizeof(double) * Port_no * Port_no : sizeof(double *) * Port_no));
    Port_ham_live[OMPID][Port_n] = Port_p;
  }
  return Port_p;
}

static int Port_ham_last_pair(int OMPID, int *Port_Mc, int *Port_h) {
  int Port_pairs = 0;
  for (int Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++) Port_pairs += FNAN[M2G[Mc_AN]] + 1;
  if (OMPID >= Port_pairs) return -1;
  int Port_last = OMPID + (Port_pairs - 1 - OMPID) / Port_workers_expected * Port_workers_expected;
  int Port_n = Port_last, Mc_AN = 1;
  while (Port_n > FNAN[M2G[Mc_AN]]) Port_n -= FNAN[M2G[Mc_AN++]] + 1;
  *Port_Mc = Mc_AN; *Port_h = Port_n;
  return Port_last;
}

void __wrap_free(void *Port_p) {
  Port_xc_free(Port_p);
  if (Port_ham_active && omp_get_level()) {
    int OMPID = omp_get_thread_num(), Port_n = 0;
    Port_require(Port_ham_barriers[OMPID] == 1);
    while (Port_n < Port_ham_alloc[OMPID] && Port_ham_live[OMPID][Port_n] != Port_p) Port_n++;
    Port_require(Port_n < Port_ham_alloc[OMPID]);
    if (Port_n % 2) {
      int Mc_AN = 0, h_AN = 0;
      if (Port_ham_last_pair(OMPID, &Mc_AN, &h_AN) >= 0) {
        double *****Port_output = Port_ham_cntkind ? CntH : H;
        int Port_no = Port_ham_cntkind ? Spe_Total_CNO[0] : Spe_Total_NO[0];
        /* No uninitialized scratch is read for a worker with no assigned pair.
         * The original implicit for barrier precedes every scratch free. */
        for (int i = 0; i < Port_no; i++)
          Port_require(!memcmp((double *)Port_p + i * Port_no,
                               Port_output[Port_n / 2][Mc_AN][h_AN][i], Port_no * sizeof(double)));
        Port_ham_scratch[OMPID]++;
      }
    }
    Port_ham_live[OMPID][Port_n] = NULL;
    Port_ham_free[OMPID]++;
  }
  __real_free(Port_p);
}
void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_p) { __wrap_free(Port_p); }
/* Real clocks run; timing is excluded from the numerical oracle. */
void __wrap_dtime(double *Port_t) { *Port_t = MPI_Wtime(); }
void __wrap_port_dtime(double *Port_t) { __wrap_dtime(Port_t); }
/* Potential mixing is an explicit out-of-scope boundary for this finite
 * caller state. An accidental branch entry fails instead of returning data. */
double __wrap_FFT_Density(int Port_flag, double *Port_re, double *Port_im) {
  (void)Port_flag; (void)Port_re; (void)Port_im; abort();
}
double __wrap_Mixing_V(int Port_md, int Port_scf, int Port_scf0) {
  (void)Port_md; (void)Port_scf; (void)Port_scf0; abort();
}
void __wrap_PrintMemory(char *Port_name, long Port_size, char *Port_mode) {
  Port_require(Port_mode == NULL && Port_size >= 0);
  if (Port_ham_active) printf("HAM_MEMORY %s %ld\n", Port_name, Port_size);
}
void __wrap_port_PrintMemory(char *Port_name, long Port_size, char *Port_mode) {
  __wrap_PrintMemory(Port_name, Port_size, Port_mode);
}
void __wrap_Get_Grid_XYZ(int GN, double Cxyz[4]) {
  if (Port_ham_active) {
    int OMPID = omp_get_thread_num(), Port_n = Port_ham_visits[OMPID]++;
    Port_require(Port_n < 2 * Port_points && omp_get_num_threads() == Port_workers_expected);
    Port_ham_grids[OMPID][Port_n] = GN;
  }
  __real_Get_Grid_XYZ(GN, Cxyz);
}
double __wrap_VNAF(int Cwan, double r) {
  double Port_result = __real_VNAF(Cwan, r);
  if (Port_ham_active) {
    int OMPID = omp_get_thread_num(), Port_n = Port_ham_vnas[OMPID]++;
    Port_require(Port_n < 2 * Port_points && isfinite(Port_result));
    Port_ham_values[OMPID][Port_n] = Port_result;
  }
  return Port_result;
}

struct Port_ham_region { void (*Port_function)(void *); void *Port_data; int Port_index, Port_all; };
static void Port_ham_worker(void *Port_raw) {
  struct Port_ham_region *Port_region = Port_raw;
  int OMPID = omp_get_thread_num(), Nthrds = omp_get_num_threads();
  Port_xc_team(1, Port_region->Port_all, OMPID, Nthrds);
  if (Port_ham_active) {
    Port_require(Nthrds == Port_workers_expected && omp_get_level() == 1);
    Port_ham_seen[Port_region->Port_index][OMPID]++;
  }
  Port_region->Port_function(Port_region->Port_data);
}
void __wrap_GOMP_parallel(void (*Port_function)(void *), void *Port_data, unsigned Port_threads, unsigned Port_flags) {
  struct Port_ham_region Port_region = {Port_function, Port_data, -1, Port_ham_all_regions++};
  if (Port_ham_active) {
    Port_require(Port_ham_regions < 8 && Port_threads == 0 && Port_flags == 0);
    Port_region.Port_index = Port_ham_regions++;
  }
  Port_xc_team(0, Port_region.Port_all, -1, Port_threads);
  __real_GOMP_parallel(Port_ham_worker, &Port_region, Port_threads, Port_flags);
  Port_xc_team(2, Port_region.Port_all, -1, Port_threads);
}
void __wrap_GOMP_barrier(void) {
  __real_GOMP_barrier();
  if (Port_ham_active) Port_ham_barriers[omp_get_thread_num()]++;
}
void __wrap_GOMP_loop_end(void) {
  __real_GOMP_loop_end();
  if (Port_ham_active) Port_ham_barriers[omp_get_thread_num()]++;
}
int __wrap_MPI_Isend(const void *Port_data, int Port_n, MPI_Datatype Port_type, int Port_peer,
                     int Port_tag, MPI_Comm Port_comm, MPI_Request *Port_request) {
  if (Port_ham_active) { Port_require(Port_type == MPI_DOUBLE && !omp_get_level()); Port_ham_sends++; }
  return __real_MPI_Isend(Port_data, Port_n, Port_type, Port_peer, Port_tag, Port_comm, Port_request);
}
int __wrap_MPI_Irecv(void *Port_data, int Port_n, MPI_Datatype Port_type, int Port_peer,
                     int Port_tag, MPI_Comm Port_comm, MPI_Request *Port_request) {
  if (Port_ham_active) { Port_require(Port_type == MPI_DOUBLE && !omp_get_level()); Port_ham_receives++; }
  return __real_MPI_Irecv(Port_data, Port_n, Port_type, Port_peer, Port_tag, Port_comm, Port_request);
}
int __wrap_MPI_Waitall(int Port_n, MPI_Request *Port_requests, MPI_Status *Port_statuses) {
  if (Port_ham_active) { Port_require(!omp_get_level()); Port_ham_waits++; }
  return __real_MPI_Waitall(Port_n, Port_requests, Port_statuses);
}

static double *****Port_ham_matrix(int Port_seed) {
  double *****Port_data = Port_zero(4, sizeof(*Port_data));
  for (int spin = 0; spin < 4; spin++) {
    Port_data[spin] = Port_zero(Port_local + 1, sizeof(**Port_data));
    for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++) {
      Port_data[spin][Mc_AN] = Port_zero(3, sizeof(***Port_data));
      for (int h_AN = 0; h_AN < 3; h_AN++) {
        Port_data[spin][Mc_AN][h_AN] = Port_zero(Port_basis, sizeof(****Port_data));
        for (int i = 0; i < Port_basis; i++) {
          Port_data[spin][Mc_AN][h_AN][i] = Port_zero(Port_basis, sizeof(*****Port_data));
          for (int j = 0; j < Port_basis; j++)
            Port_data[spin][Mc_AN][h_AN][i][j] = (Port_seed + spin + Mc_AN * 3 + h_AN * 7 + i * 11 + j * 13) / 257.;
        }
      }
    }
  }
  return Port_data;
}

static void Port_ham_setup(int myid, int numprocs) {
  Port_ham_CDM = Port_density_setup(myid, numprocs);
  SpeciesNum = 1; GridVol = 1. / 29.; SO_switch = 0; level_stdout = 0; MYID_MPI_COMM_WORLD = myid;
  F_Kin_flag = F_NL_flag = F_VNA_flag = F_Vxc_flag = F_VEF_flag = F_dVHart_flag = 1;
  Mixing_switch = 1;
  Port_ham_H0 = Port_ham_matrix(1); Port_ham_HNL = Port_ham_matrix(2);
  H = Port_ham_matrix(3); CntH = Port_ham_matrix(4); OLP = Port_ham_matrix(5); CntOLP = Port_ham_matrix(6);
  double *****Port_vna = Port_ham_matrix(7); HVNA = Port_vna[0];
  MGridListAtom = Port_zero(Port_local + 1, sizeof(*MGridListAtom));
  for (int Mc_AN = 0; Mc_AN <= Port_local; Mc_AN++) {
    MGridListAtom[Mc_AN] = Port_zero(Port_points, sizeof(**MGridListAtom));
    for (int Nc = 0; Nc < Port_points; Nc++) MGridListAtom[Mc_AN][Nc] = (Nc + Mc_AN) % My_NumGridC;
  }
  Vpot_Grid = Port_rows(My_NumGridC); Vpot_Grid_B = Port_rows(Port_B); Vxc_Grid_B = Port_rows(Port_B);
  My_NumGridD = 216;
  Density_Grid_D = Port_rows(My_NumGridD); PCCDensity_Grid_D = Port_rows(My_NumGridD); Vxc_Grid_D = Port_rows(My_NumGridD);
  for (int i = 1; i <= 3; i++) { Min_Grid_Index_D[i] = 0; Max_Grid_Index_D[i] = 5; length_gtv[i] = .125; }
  for (int n = 0; n < Port_copy; n++) {
    int DN = (2 + n / 4) * 36 + (2 + n / 2 % 2) * 6 + 2 + n % 2;
    Index_Rcv_Grid_B2D[myid][n] = DN;
  }
  for (int MN = 0; MN < My_NumGridD; MN++) {
    Density_Grid_D[0][MN] = .2 + (MN % 17) / 53.; Density_Grid_D[1][MN] = .1 + (MN % 11) / 71.;
    Density_Grid_D[2][MN] = .3 + (MN % 7) / 29.; Density_Grid_D[3][MN] = -.2 + (MN % 5) / 23.;
    PCCDensity_Grid_D[0][MN] = .01 + MN / 100003.; PCCDensity_Grid_D[1][MN] = .02 + MN / 200003.;
  }
  VNA_Grid = Port_zero(My_NumGridC + 2, sizeof(double)); VNA_Grid_B = Port_zero(Port_B + 2, sizeof(double));
  VEF_Grid = Port_zero(My_NumGridC + 2, sizeof(double)); VEF_Grid_B = Port_zero(Port_B + 2, sizeof(double));
  dVHart_Grid_B = Port_zero(Port_B + 2, sizeof(double));
  for (int MN = 0; MN < Port_B; MN++) dVHart_Grid_B[MN] = (MN + myid + 1) / 131.;
  atv_ijk = Port_zero(2, sizeof(*atv_ijk));
  for (int i = 0; i < 2; i++) atv_ijk[i] = Port_zero(4, sizeof(**atv_ijk));
  CpyCell = 0; ratv = Port_zero(1, sizeof(*ratv));
  ratv[0] = Port_zero(1, sizeof(**ratv)); ratv[0][0] = Port_zero(1, sizeof(***ratv));
  atv_ijk[1][1] = 1; E_Field[0] = .013; E_Field[1] = -.027; E_Field[2] = .019;
  Grid_Origin[3] = 1. / 127.;
  Spe_Atom_Cut1 = Port_zero(1, sizeof(double)); Spe_Atom_Cut1[0] = 16.;
  Spe_Num_Mesh_VPS = Port_zero(1, sizeof(int)); Spe_Num_Mesh_VPS[0] = Port_mesh;
  Spe_VPS_RV = Port_zero(1, sizeof(*Spe_VPS_RV)); Spe_Vna = Port_zero(1, sizeof(*Spe_Vna));
  Spe_VPS_RV[0] = Spe_PAO_RV[0]; Spe_Vna[0] = Port_zero(Port_mesh, sizeof(double));
  for (int i = 0; i < Port_mesh; i++) Spe_Vna[0][i] = (i * i - 31.) / 73.;
}

static void Port_ham_print(const char *Port_name, const double *Port_data, int Port_n) {
  printf("%s", Port_name);
  for (int i = 0; i < Port_n; i++) {
    uint64_t Port_bits; Port_require(isfinite(Port_data[i])); memcpy(&Port_bits, &Port_data[i], sizeof(Port_bits));
    printf(" %016" PRIx64, Port_bits);
  }
  putchar('\n');
}
static void Port_ham_print_matrix(const char *Port_name, double *****Port_data, int Port_no) {
  for (int spin = 0; spin <= SpinP_switch; spin++) for (int Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++)
    for (int h_AN = 0; h_AN <= FNAN[M2G[Mc_AN]]; h_AN++) for (int i = 0; i < Port_no; i++) {
      printf("HAM_MATRIX %s %d %d %d %d ", Port_name, spin, Mc_AN, h_AN, i);
      Port_ham_print("VALUES", Port_data[spin][Mc_AN][h_AN][i], Port_no);
    }
}

static void Port_ham_case(int Port_case, const int Port_parameters[7], int myid, int numprocs) {
  SpinP_switch = Port_parameters[0]; Port_ham_cntkind = Port_parameters[1]; ProExpn_VNA = Port_parameters[2];
  E_Field_switch = Port_parameters[3]; int SCF_iter = Port_parameters[4], Port_shape = Port_parameters[5];
  XC_switch = Port_parameters[6]; PCC_switch = Port_case % 2; Cnt_switch = Port_ham_cntkind;
  Matomnum = Port_local;
  for (int Gc_AN = 1; Gc_AN <= atomnum; Gc_AN++) {
    FNAN[Gc_AN] = Port_shape == 1 ? 0 : 2;
    GridN_Atom[Gc_AN] = Port_shape == 1 ? ((Gc_AN - 1) % 2 ? 0 : 3) :
                        Port_shape == 2 ? 0 : 11 - 2 * ((Gc_AN - 1) % 2);
  }
  for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++) {
    int Port_size = GridN_Atom[M2G[Mc_AN]];
    for (int Nc = 0; Nc < Port_points; Nc++) GridListAtom[Mc_AN][Nc] = Port_GN(myid, Mc_AN, Nc, numprocs);
    for (int h_AN = 0; h_AN < 3; h_AN++) {
      int Port_neighbor = GridN_Atom[natn[M2G[Mc_AN]][h_AN]];
      NumOLG[Mc_AN][h_AN] = Port_size < Port_neighbor ? Port_size : Port_neighbor;
      if (h_AN == 2 && Port_shape == 0) NumOLG[Mc_AN][h_AN] -= 4;
      for (int Nog = 0; Nog < NumOLG[Mc_AN][h_AN]; Nog++) {
        GListTAtoms1[Mc_AN][h_AN][Nog] = h_AN ? Port_size - 1 - Nog : Nog;
        GListTAtoms2[Mc_AN][h_AN][Nog] = Nog;
      }
    }
  }
  memset(Num_Snd_Grid_A2B, 0, numprocs * sizeof(int)); memset(Num_Rcv_Grid_A2B, 0, numprocs * sizeof(int));
  for (int ID = 0; ID < numprocs; ID++) for (int Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++)
    for (int Nc = 0; Nc < GridN_Atom[ID * Port_local + Mc_AN]; Nc++) {
      int GN = Port_GN(ID, Mc_AN, Nc, numprocs), Port_dest = (GN / Port_B) * numprocs / 2;
      if (ID == myid) Num_Snd_Grid_A2B[Port_dest]++;
      if (Port_dest == myid) { int LN = Num_Rcv_Grid_A2B[ID]++; Index_Rcv_Grid_A2B[ID][3 * LN] = GN % Port_B; }
    }
  Set_Orbitals_Grid(Port_ham_cntkind);
  memset(Port_ham_seen, 0, sizeof(Port_ham_seen)); memset(Port_ham_alloc, 0, sizeof(Port_ham_alloc));
  memset(Port_ham_free, 0, sizeof(Port_ham_free)); memset(Port_ham_scratch, 0, sizeof(Port_ham_scratch));
  memset(Port_ham_visits, 0, sizeof(Port_ham_visits)); memset(Port_ham_vnas, 0, sizeof(Port_ham_vnas));
  memset(Port_ham_barriers, 0, sizeof(Port_ham_barriers));
  Port_ham_regions = Port_ham_sends = Port_ham_receives = Port_ham_waits = 0;
  printf("HAM_CASE %d %d %d %d %d %d %d %d %d %d %d\n", Port_case, SpinP_switch, Port_ham_cntkind,
         ProExpn_VNA, E_Field_switch, SCF_iter, Port_shape, XC_switch, myid, numprocs, Port_workers_expected);
  Port_ham_active = 1;
  Set_Hamiltonian("nostdout", 1, SCF_iter, 0, 0, 0, Port_ham_cntkind, Port_ham_H0, Port_ham_HNL, Port_ham_CDM, H);
  Port_ham_active = 0;
  int Port_make = SCF_iter <= 2 && ProExpn_VNA == 0;
  Port_require(Port_ham_regions == 2 + (SpinP_switch == 3) + Port_make * Matomnum);
  for (int region = 0; region < Port_ham_regions; region++) for (int worker = 0; worker < Port_workers_expected; worker++)
    Port_require(Port_ham_seen[region][worker] == 1);
  for (int OMPID = 0; OMPID < Port_workers_expected; OMPID++) {
    int Mc_AN = 0, h_AN = 0, Port_last = Port_ham_last_pair(OMPID, &Mc_AN, &h_AN), Port_n = 0;
    Port_require(Port_ham_alloc[OMPID] == 2 * (SpinP_switch + 1) && Port_ham_free[OMPID] == Port_ham_alloc[OMPID]);
    Port_require(Port_ham_scratch[OMPID] == (Port_last < 0 ? 0 : SpinP_switch + 1));
    if (Port_make) for (int Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++) {
      int Port_size = GridN_Atom[M2G[Mc_AN]];
      for (int Nc = OMPID * Port_size / Port_workers_expected; Nc < (OMPID + 1) * Port_size / Port_workers_expected; Nc++)
        Port_require(Port_ham_grids[OMPID][Port_n++] == GridListAtom[Mc_AN][Nc]);
    }
    Port_require(Port_n == Port_ham_visits[OMPID] && Port_n == Port_ham_vnas[OMPID]);
    Port_require(Port_ham_barriers[OMPID] == 1);
    printf("HAM_WORKER %d %d %d %d %d %d %d\n", OMPID, Port_last, Port_ham_alloc[OMPID], Port_ham_free[OMPID], Port_ham_scratch[OMPID], Port_n, Port_ham_barriers[OMPID]);
    Port_ham_print("HAM_VNA_VALUES", Port_ham_values[OMPID], Port_n);
  }
  Port_ham_print_matrix("H", H, Spe_Total_NO[0]);
  if (Port_ham_cntkind) Port_ham_print_matrix("CntH", CntH, Spe_Total_CNO[0]);
  Port_print_rows("HAM_VPOT_B", Vpot_Grid_B, Port_B); Port_print_rows("HAM_VPOT_C", Vpot_Grid, My_NumGridC);
  Port_print_rows("HAM_VXC_D", Vxc_Grid_D, My_NumGridD); Port_print_rows("HAM_VXC_B", Vxc_Grid_B, Port_B);
  Port_ham_print("HAM_VNA_B", VNA_Grid_B, Port_B + 2); Port_ham_print("HAM_VNA_C", VNA_Grid, My_NumGridC + 2);
  Port_ham_print("HAM_VEF_B", VEF_Grid_B, Port_B + 2); Port_ham_print("HAM_VEF_C", VEF_Grid, My_NumGridC + 2);
  int Port_local_pairs = 0, Port_remote_pairs = 0, Port_empty_pairs = 0;
  for (int Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++) for (int h_AN = 0; h_AN <= FNAN[M2G[Mc_AN]]; h_AN++) {
    if (G2ID[natn[M2G[Mc_AN]][h_AN]] == myid) Port_local_pairs++; else Port_remote_pairs++;
    Port_empty_pairs += NumOLG[Mc_AN][h_AN] == 0;
  }
  printf("HAM_PAIRS %d %d %d\n", Port_local_pairs, Port_remote_pairs, Port_empty_pairs);
  Port_require(Port_ham_sends == Port_ham_receives && (Port_ham_sends > 0) == (numprocs == 2));
  printf("HAM_END %d %d %d %d\n", Port_ham_regions, Port_ham_sends, Port_ham_receives, Port_ham_waits);
}

#include "Port_Set_XC_Grid.c"

#ifndef Port_ham_main
#define Port_ham_main main
#endif
int Port_ham_main(int argc, char **argv) {
  Port_require(argc == 2); MPI_Init(&argc, &argv); mpi_comm_level1 = MPI_COMM_WORLD;
  int myid, numprocs; MPI_Comm_rank(mpi_comm_level1, &myid); MPI_Comm_size(mpi_comm_level1, &numprocs);
  Port_workers_expected = atoi(argv[1]);
  Port_require((numprocs == 1 || numprocs == 2) && (Port_workers_expected == 1 || Port_workers_expected == 2 || Port_workers_expected == 4));
  omp_set_dynamic(0); omp_set_num_threads(Port_workers_expected);
  char Port_path[64]; snprintf(Port_path, sizeof(Port_path), "rank-%d.txt", myid);
  Port_require(freopen(Port_path, "wx", stdout) != NULL);
  Port_ham_setup(myid, numprocs);
  /* spin, contraction, ProExpn_VNA, electric field, SCF iteration, shape, XC */
  const int Port_cases[][7] = {{0,0,1,0,1,0,3}, {1,0,0,1,1,0,3}, {3,0,0,0,2,0,3},
                              {0,1,1,1,1,0,1}, {1,1,0,0,3,0,3}, {0,0,0,0,1,1,3}, {1,0,0,0,1,2,3}};
  for (int i = 0; i < 7; i++) Port_ham_case(i, Port_cases[i], myid, numprocs);
  Port_xc_cases(myid, numprocs, Port_workers_expected);
  MPI_Finalize(); return 0;
}
