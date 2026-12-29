/* Included by Port_Set_Hamiltonian.c after the accepted density-grid fixture.
 * Inputs and observations only: Set_XC_Grid, its XC kernels, the 27-point
 * interpolation, and LAPACK remain the actual C or Rust implementations.
 * The original dDen_Grid_calc_method=2 is never changed. */

extern int PCC_switch, dc_Type, Min_Grid_Index_D[4], Max_Grid_Index_D[4];
extern double **PCCDensity_Grid_D;
extern void Set_XC_Grid(int, int, int, double *, double *, double *, double *,
                        double *, double *, double *, double *, double ***, double ***);
extern double __real_XC_Ceperly_Alder(double, int);
extern void __real_XC_CA_LSDA(int, double, double, double *, double *, double *, int);
extern void __real_XC_PW92C(int, double *, double *, double *);
extern void __real_XC_PBE(int, double *, double [3][2], double *, double *, double *,
                         double [3][2], double [3][2]);

enum { Port_xc_capacity = 125, Port_xc_storage = Port_xc_capacity + 2 };
static int Port_xc_active, Port_xc_switch, Port_xc_points, Port_xc_threads;
static int Port_xc_regions, Port_xc_region_ids[2], Port_xc_seen[2][Port_workers];
static int Port_xc_calls[Port_workers], Port_xc_visits[Port_workers][Port_xc_capacity];
static int Port_xc_enabled[Port_xc_capacity];
static double Port_xc_expected[2][Port_xc_capacity];
static int Port_xc_allocations, Port_xc_starts[2], Port_xc_internal[2];
static int Port_xc_captured[2][2][3];
static double *Port_xc_live[2][2][3];
static double Port_xc_snapshot[2][2][3][Port_xc_capacity];

/* Main fixture forwards its common GOMP and allocation observations here.
 * Calls outside Port_xc_cases, including Hamiltonian/Vpot calls, are no-ops. */
static void Port_xc_team(int Port_event, int Port_region, int Port_worker, int Port_threads) {
  if (!Port_xc_active) return;
  if (Port_event == 0) {
    Port_require(Port_worker == -1 && Port_xc_regions < 2);
    Port_xc_region_ids[Port_xc_regions++] = Port_region;
    return;
  }
  int Port_xc_slot = -1;
  for (int Port_xc_i = 0; Port_xc_i < Port_xc_regions; Port_xc_i++)
    if (Port_xc_region_ids[Port_xc_i] == Port_region) Port_xc_slot = Port_xc_i;
  Port_require(Port_xc_slot >= 0);
  if (Port_event == 1) {
    Port_require(Port_threads == Port_xc_threads && Port_worker >= 0 && Port_worker < Port_xc_threads);
    Port_xc_seen[Port_xc_slot][Port_worker]++;
  }
  else {
    Port_require(Port_event == 2 && Port_worker == -1);
    for (int Port_xc_worker = 0; Port_xc_worker < Port_xc_threads; Port_xc_worker++)
      Port_require(Port_xc_seen[Port_xc_slot][Port_xc_worker] == 1);
  }
}

static void Port_xc_malloc(void *Port_pointer, size_t Port_bytes) {
  if (!Port_xc_active) return;
  int Port_xc_ordinal = Port_xc_allocations++;
  /* Reuse oracle_xc_grid.c's original allocation-order observation: the
   * two 30-row matrices occupy 62 allocations, then each gradient uses 9. */
  for (int Port_xc_kind = 0; Port_xc_kind < 2; Port_xc_kind++) {
    if (Port_xc_starts[Port_xc_kind] < 0) continue;
    int Port_xc_offset = Port_xc_ordinal - Port_xc_starts[Port_xc_kind];
    int Port_xc_spin = -1, Port_xc_axis = -1;
    if (2 <= Port_xc_offset && Port_xc_offset <= 4) {
      Port_xc_spin = 0; Port_xc_axis = Port_xc_offset - 2;
    }
    if (6 <= Port_xc_offset && Port_xc_offset <= 8) {
      Port_xc_spin = 1; Port_xc_axis = Port_xc_offset - 6;
    }
    if (Port_xc_spin >= 0) {
      Port_require(Port_bytes == sizeof(double) * (size_t)Port_xc_points && Port_pointer != NULL);
      Port_xc_live[Port_xc_kind][Port_xc_spin][Port_xc_axis] = Port_pointer;
    }
  }
}

static void Port_xc_free(void *Port_pointer) {
  if (!Port_xc_active || Port_pointer == NULL) return;
  for (int Port_xc_kind = 0; Port_xc_kind < 2; Port_xc_kind++) {
    if (!Port_xc_internal[Port_xc_kind]) continue;
    for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++)
      for (int Port_xc_axis = 0; Port_xc_axis < 3; Port_xc_axis++) {
        if (Port_xc_live[Port_xc_kind][Port_xc_spin][Port_xc_axis] != Port_pointer) continue;
        Port_require(Port_xc_captured[Port_xc_kind][Port_xc_spin][Port_xc_axis] == 0);
        memcpy(Port_xc_snapshot[Port_xc_kind][Port_xc_spin][Port_xc_axis], Port_pointer,
               sizeof(double) * (size_t)Port_xc_points);
        Port_xc_live[Port_xc_kind][Port_xc_spin][Port_xc_axis] = NULL;
        Port_xc_captured[Port_xc_kind][Port_xc_spin][Port_xc_axis] = 1;
      }
  }
}

static int Port_xc_record(double Port_xc_up, double Port_xc_down) {
  int Port_xc_worker = omp_get_thread_num(), Port_xc_found = -1;
  Port_require(omp_get_num_threads() == Port_xc_threads && omp_get_level() == 1);
  for (int Port_xc_MN = 0; Port_xc_MN < Port_xc_points; Port_xc_MN++)
    if (Port_xc_expected[0][Port_xc_MN] == Port_xc_up &&
        Port_xc_expected[1][Port_xc_MN] == Port_xc_down) {
      Port_require(Port_xc_found == -1);
      Port_xc_found = Port_xc_MN;
    }
  Port_require(Port_xc_found >= 0 && Port_xc_enabled[Port_xc_found]);
  int Port_xc_n = Port_xc_calls[Port_xc_worker]++;
  Port_require(Port_xc_n < Port_xc_capacity);
  Port_xc_visits[Port_xc_worker][Port_xc_n] = Port_xc_found;
  return Port_xc_found;
}

double __wrap_XC_Ceperly_Alder(double Port_xc_den, int Port_xc_P) {
  if (Port_xc_active && Port_xc_switch == 1) (void)Port_xc_record(Port_xc_den, 0.);
  return __real_XC_Ceperly_Alder(Port_xc_den, Port_xc_P);
}
void __wrap_XC_CA_LSDA(int Port_xc_iter, double Port_xc_up, double Port_xc_down,
                      double *Port_xc_XC, double *Port_xc_X, double *Port_xc_C, int Port_xc_P) {
  if (Port_xc_active && Port_xc_switch == 2) (void)Port_xc_record(Port_xc_up, Port_xc_down);
  __real_XC_CA_LSDA(Port_xc_iter, Port_xc_up, Port_xc_down, Port_xc_XC, Port_xc_X, Port_xc_C, Port_xc_P);
}
void __wrap_XC_PW92C(int Port_xc_iter, double *Port_xc_den, double *Port_xc_Ec, double *Port_xc_Vc) {
  /* XC_PBE also calls this kernel; only the direct XC=3 call owns an MN. */
  if (Port_xc_active && Port_xc_switch == 3) (void)Port_xc_record(Port_xc_den[0], Port_xc_den[1]);
  __real_XC_PW92C(Port_xc_iter, Port_xc_den, Port_xc_Ec, Port_xc_Vc);
}
void __wrap_XC_PBE(int Port_xc_iter, double *Port_xc_den, double Port_xc_GDENS[3][2],
                   double *Port_xc_Exc, double *Port_xc_DEXDD, double *Port_xc_DECDD,
                   double Port_xc_DEXDGD[3][2], double Port_xc_DECDGD[3][2]) {
  if (Port_xc_active && Port_xc_switch == 4) {
    int Port_xc_MN = Port_xc_record(Port_xc_den[0], Port_xc_den[1]);
    for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++)
      for (int Port_xc_axis = 0; Port_xc_axis < 3; Port_xc_axis++) {
        Port_require(Port_xc_live[0][Port_xc_spin][Port_xc_axis] != NULL);
        Port_require(Port_xc_GDENS[Port_xc_axis][Port_xc_spin] ==
                     Port_xc_live[0][Port_xc_spin][Port_xc_axis][Port_xc_MN]);
      }
  }
  __real_XC_PBE(Port_xc_iter, Port_xc_den, Port_xc_GDENS, Port_xc_Exc,
                Port_xc_DEXDD, Port_xc_DECDD, Port_xc_DEXDGD, Port_xc_DECDGD);
}

static double ***Port_xc_gradient(void) {
  double ***Port_xc_rows = Port_zero(2, sizeof(*Port_xc_rows));
  for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++) {
    Port_xc_rows[Port_xc_spin] = Port_zero(3, sizeof(**Port_xc_rows));
    for (int Port_xc_axis = 0; Port_xc_axis < 3; Port_xc_axis++)
      Port_xc_rows[Port_xc_spin][Port_xc_axis] = Port_zero(Port_xc_storage, sizeof(double));
  }
  return Port_xc_rows;
}
static double Port_xc_mark(int Port_xc_kind, int Port_xc_spin, int Port_xc_axis, int Port_xc_MN) {
  return -1000. - 100. * Port_xc_kind - 10. * Port_xc_spin - Port_xc_axis - Port_xc_MN / 1024.;
}
static void Port_xc_data(const char *Port_xc_name, int Port_xc_spin, int Port_xc_axis,
                          const double *Port_xc_values, int Port_xc_count) {
  printf("XC_DATA %s %d %d %d", Port_xc_name, Port_xc_spin, Port_xc_axis, Port_xc_count);
  for (int Port_xc_MN = 0; Port_xc_MN < Port_xc_count; Port_xc_MN++) {
    uint64_t Port_xc_bits;
    Port_require(isfinite(Port_xc_values[Port_xc_MN]));
    memcpy(&Port_xc_bits, &Port_xc_values[Port_xc_MN], sizeof(Port_xc_bits));
    printf(" %016" PRIx64, Port_xc_bits);
  }
  putchar('\n');
}

static void Port_xc_cases(int myid, int numprocs, int Port_workers_expected) {
  /* XC, P, spin, PCC, SCF iteration, dc_Type, points, provided dDen/dEXC, alias. */
  const int Port_xc_cases_table[][10] = {
    {1, 0, 0, 0, 1, 0,  11, 1, 1, 0}, {1, 1, 3, 1, 1, 0,   3, 1, 1, 1},
    {1, 2, 1, 0, 1, 0,  11, 1, 1, 0}, {2, 0, 1, 1, 1, 0,  11, 1, 1, 0},
    {2, 1, 3, 0, 1, 0,  11, 1, 1, 0}, {2, 2, 0, 1, 2, 3,  11, 1, 1, 0},
    {3, 0, 3, 0, 1, 0,  11, 1, 1, 0}, {3, 1, 1, 1, 2, 4,  11, 1, 1, 0},
    {3, 2, 3, 1, 1, 0,  11, 1, 1, 0}, {4, 0, 0, 0, 1, 0, 125, 1, 1, 0},
    {4, 1, 3, 1, 1, 0, 125, 0, 0, 0}, {4, 2, 1, 0, 1, 0, 125, 1, 0, 0},
    {4, 3, 3, 1, 2, 3, 125, 0, 1, 0}, {1, 3, 0, 0, 1, 0,   3, 1, 1, 0},
    {4, 1, 0, 0, 1, 0,   0, 1, 1, 0}, {4, 1, 3, 0, 1, 0,   3, 1, 1, 0}
  };
  int Port_xc_saved_points = My_NumGridD, Port_xc_saved_spin = SpinP_switch;
  int Port_xc_saved_pcc = PCC_switch, Port_xc_saved_dc = dc_Type;
  int Port_xc_saved_min[4], Port_xc_saved_max[4];
  double Port_xc_saved_gtv[4][4], **Port_xc_saved_core = PCCDensity_Grid_D;
  memcpy(Port_xc_saved_min, Min_Grid_Index_D, sizeof(Port_xc_saved_min));
  memcpy(Port_xc_saved_max, Max_Grid_Index_D, sizeof(Port_xc_saved_max));
  memcpy(Port_xc_saved_gtv, gtv, sizeof(Port_xc_saved_gtv));
  double **Port_xc_den = Port_rows(Port_xc_capacity), **Port_xc_v = Port_rows(Port_xc_capacity);
  double **Port_xc_core = Port_rows(Port_xc_capacity);
  double ***Port_xc_grad[2] = {Port_xc_gradient(), Port_xc_gradient()};
  double Port_xc_inputs[6][Port_xc_storage];
  Port_require(1 <= Port_workers_expected && Port_workers_expected <= Port_workers);
  Port_xc_threads = Port_workers_expected;
  PCCDensity_Grid_D = Port_xc_core;
  memset(gtv, 0, sizeof(Port_xc_saved_gtv));
  gtv[1][1] = .5; gtv[2][2] = .25; gtv[3][3] = .125;

  for (int Port_xc_case = 0; Port_xc_case < 16; Port_xc_case++) {
    const int *Port_xc_profile = Port_xc_cases_table[Port_xc_case];
    Port_xc_switch = Port_xc_profile[0];
    int Port_xc_P = Port_xc_profile[1], Port_xc_iter = Port_xc_profile[4];
    SpinP_switch = Port_xc_profile[2]; PCC_switch = Port_xc_profile[3]; dc_Type = Port_xc_profile[5];
    My_NumGridD = Port_xc_points = Port_xc_profile[6];
    int Port_xc_Ng[3] = {1, 1, Port_xc_points};
    if (Port_xc_points == Port_xc_capacity) Port_xc_Ng[0] = Port_xc_Ng[1] = Port_xc_Ng[2] = 5;
    for (int Port_xc_axis = 1; Port_xc_axis < 4; Port_xc_axis++) {
      Min_Grid_Index_D[Port_xc_axis] = Port_xc_axis - 2;
      Max_Grid_Index_D[Port_xc_axis] = Min_Grid_Index_D[Port_xc_axis] + Port_xc_Ng[Port_xc_axis - 1] - 1;
    }
    for (int Port_xc_MN = 0; Port_xc_MN < Port_xc_storage; Port_xc_MN++) {
      int Port_xc_i = Port_xc_MN / 25, Port_xc_j = (Port_xc_MN / 5) % 5, Port_xc_k = Port_xc_MN % 5;
      Port_xc_den[0][Port_xc_MN] = .125 + (Port_xc_MN + 1.) / 4096. +
        (Port_xc_i * Port_xc_j + Port_xc_k * Port_xc_k) / 1048576. + myid / 2048.;
      Port_xc_den[1][Port_xc_MN] = .0625 + (Port_xc_MN + 1.) / 8192. +
        (Port_xc_i * Port_xc_i - Port_xc_j * Port_xc_k) / 2097152. + myid / 4096.;
      if (Port_xc_MN == 0 || Port_xc_MN == 31) {
        Port_xc_den[0][Port_xc_MN] = (Port_xc_MN + 1.) * 1.0e-19;
        Port_xc_den[1][Port_xc_MN] = (Port_xc_MN + 1.) * 2.0e-19;
      }
      Port_xc_den[2][Port_xc_MN] = .25 + Port_xc_MN / 512.;
      Port_xc_den[3][Port_xc_MN] = -.375 + Port_xc_MN / 768.;
      for (int Port_xc_spin = 0; Port_xc_spin < 4; Port_xc_spin++) {
        Port_xc_v[Port_xc_spin][Port_xc_MN] = Port_xc_mark(0, Port_xc_spin, 0, Port_xc_MN);
        Port_xc_core[Port_xc_spin][Port_xc_MN] = (Port_xc_spin + 1.) / 64. + (Port_xc_MN + 1.) / 131072.;
      }
      for (int Port_xc_kind = 0; Port_xc_kind < 2; Port_xc_kind++)
        for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++)
          for (int Port_xc_axis = 0; Port_xc_axis < 3; Port_xc_axis++)
            Port_xc_grad[Port_xc_kind][Port_xc_spin][Port_xc_axis][Port_xc_MN] =
              Port_xc_mark(Port_xc_kind + 1, Port_xc_spin, Port_xc_axis, Port_xc_MN);
    }
    for (int Port_xc_spin = 0; Port_xc_spin < 4; Port_xc_spin++)
      memcpy(Port_xc_inputs[Port_xc_spin], Port_xc_den[Port_xc_spin], sizeof(Port_xc_inputs[0]));
    for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++)
      memcpy(Port_xc_inputs[Port_xc_spin + 4], Port_xc_core[Port_xc_spin], sizeof(Port_xc_inputs[0]));
    for (int Port_xc_MN = 0; Port_xc_MN < Port_xc_points; Port_xc_MN++) {
      double Port_xc_up = Port_xc_den[0][Port_xc_MN], Port_xc_down = Port_xc_den[1][Port_xc_MN];
      if (PCC_switch) {
        Port_xc_up += Port_xc_core[0][Port_xc_MN];
        Port_xc_down += Port_xc_core[1][Port_xc_MN];
      }
      Port_xc_enabled[Port_xc_MN] = Port_xc_switch <= 2 ||
        (Port_xc_switch == 3 ? Port_xc_up + Port_xc_down :
         Port_xc_den[0][Port_xc_MN] + Port_xc_den[1][Port_xc_MN]) >= 1.0e-14;
      if (Port_xc_switch == 1) {
        Port_xc_up = Port_xc_den[0][Port_xc_MN] + Port_xc_den[1][Port_xc_MN];
        if (PCC_switch) Port_xc_up += Port_xc_core[0][Port_xc_MN] + Port_xc_core[1][Port_xc_MN];
        Port_xc_down = 0.;
      }
      Port_xc_expected[0][Port_xc_MN] = Port_xc_up;
      Port_xc_expected[1][Port_xc_MN] = Port_xc_down;
    }
    memset(Port_xc_seen, 0, sizeof(Port_xc_seen));
    memset(Port_xc_calls, 0, sizeof(Port_xc_calls));
    memset(Port_xc_captured, 0, sizeof(Port_xc_captured));
    Port_xc_regions = Port_xc_allocations = 0;
    for (int Port_xc_kind = 0; Port_xc_kind < 2; Port_xc_kind++) {
      Port_xc_internal[Port_xc_kind] = Port_xc_switch == 4 && !Port_xc_profile[7 + Port_xc_kind];
      Port_xc_starts[Port_xc_kind] = Port_xc_internal[Port_xc_kind] ?
        62 + (Port_xc_kind == 1 && !Port_xc_profile[7] ? 9 : 0) : -1;
      for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++)
        for (int Port_xc_axis = 0; Port_xc_axis < 3; Port_xc_axis++)
          Port_xc_live[Port_xc_kind][Port_xc_spin][Port_xc_axis] = Port_xc_internal[Port_xc_kind] ? NULL :
            Port_xc_grad[Port_xc_kind][Port_xc_spin][Port_xc_axis];
    }
    double *Port_xc_output[4];
    for (int Port_xc_spin = 0; Port_xc_spin < 4; Port_xc_spin++)
      Port_xc_output[Port_xc_spin] = Port_xc_switch == 4 && Port_xc_P == 3 ? NULL :
        Port_xc_v[Port_xc_profile[9] ? 0 : Port_xc_spin];
    Port_xc_active = 1;
    Set_XC_Grid(Port_xc_iter, Port_xc_P, Port_xc_switch,
                Port_xc_den[0], Port_xc_den[1], Port_xc_den[2], Port_xc_den[3],
                Port_xc_output[0], Port_xc_output[1], Port_xc_output[2], Port_xc_output[3],
                Port_xc_profile[8] ? Port_xc_grad[1] : NULL,
                Port_xc_profile[7] ? Port_xc_grad[0] : NULL);
    Port_xc_active = 0;
    Port_require(Port_xc_regions == 1 + (SpinP_switch == 3 && (Port_xc_P == 1 || Port_xc_P == 2)));
    printf("XC_CASE %d", Port_xc_case);
    for (int Port_xc_field = 0; Port_xc_field < 10; Port_xc_field++) printf(" %d", Port_xc_profile[Port_xc_field]);
    printf(" %d %d %d\n", myid, numprocs, Port_xc_threads);
    for (int Port_xc_region = 0; Port_xc_region < Port_xc_regions; Port_xc_region++) {
      printf("XC_TEAM %d %d", Port_xc_region, Port_xc_threads);
      for (int Port_xc_worker = 0; Port_xc_worker < Port_xc_threads; Port_xc_worker++)
        printf(" %d", Port_xc_seen[Port_xc_region][Port_xc_worker]);
      putchar('\n');
    }
    for (int Port_xc_worker = 0; Port_xc_worker < Port_xc_threads; Port_xc_worker++) {
      int Port_xc_n = 0;
      for (int Port_xc_MN = Port_xc_worker; Port_xc_MN < Port_xc_points; Port_xc_MN += Port_xc_threads)
        if (Port_xc_enabled[Port_xc_MN]) {
          Port_require(Port_xc_visits[Port_xc_worker][Port_xc_n] == Port_xc_MN);
          Port_xc_n++;
        }
      Port_require(Port_xc_calls[Port_xc_worker] == Port_xc_n);
      printf("XC_VISITS %d %d", Port_xc_worker, Port_xc_n);
      for (int Port_xc_i = 0; Port_xc_i < Port_xc_n; Port_xc_i++) printf(" %d", Port_xc_visits[Port_xc_worker][Port_xc_i]);
      putchar('\n');
    }
    printf("XC_ALLOC %d %d %d\n", Port_xc_allocations, Port_xc_internal[0], Port_xc_internal[1]);
    for (int Port_xc_spin = 0; Port_xc_spin < 4; Port_xc_spin++) {
      Port_require(memcmp(Port_xc_inputs[Port_xc_spin], Port_xc_den[Port_xc_spin], sizeof(Port_xc_inputs[0])) == 0);
      for (int Port_xc_MN = Port_xc_points; Port_xc_MN < Port_xc_storage; Port_xc_MN++)
        Port_require(Port_xc_v[Port_xc_spin][Port_xc_MN] == Port_xc_mark(0, Port_xc_spin, 0, Port_xc_MN));
      if ((Port_xc_profile[9] && Port_xc_spin != 0) ||
          (Port_xc_switch == 4 && Port_xc_P == 3))
        for (int Port_xc_MN = 0; Port_xc_MN < Port_xc_points; Port_xc_MN++)
          Port_require(Port_xc_v[Port_xc_spin][Port_xc_MN] == Port_xc_mark(0, Port_xc_spin, 0, Port_xc_MN));
      Port_xc_data("DEN", Port_xc_spin, -1, Port_xc_den[Port_xc_spin], Port_xc_points + 2);
      Port_xc_data("VXC", Port_xc_spin, -1, Port_xc_v[Port_xc_spin], Port_xc_points + 2);
    }
    for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++) {
      Port_require(memcmp(Port_xc_inputs[Port_xc_spin + 4], Port_xc_core[Port_xc_spin], sizeof(Port_xc_inputs[0])) == 0);
      Port_xc_data("PCC", Port_xc_spin, -1, Port_xc_core[Port_xc_spin], Port_xc_points + 2);
    }
    for (int Port_xc_kind = 0; Port_xc_kind < 2; Port_xc_kind++)
      for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++)
        for (int Port_xc_axis = 0; Port_xc_axis < 3; Port_xc_axis++) {
          double *Port_xc_values = Port_xc_grad[Port_xc_kind][Port_xc_spin][Port_xc_axis];
          for (int Port_xc_MN = Port_xc_points; Port_xc_MN < Port_xc_storage; Port_xc_MN++)
            Port_require(Port_xc_values[Port_xc_MN] == Port_xc_mark(Port_xc_kind + 1, Port_xc_spin, Port_xc_axis, Port_xc_MN));
          if (Port_xc_switch != 4 || (Port_xc_kind == 1 && Port_xc_P == 0) || Port_xc_internal[Port_xc_kind])
            for (int Port_xc_MN = 0; Port_xc_MN < Port_xc_points; Port_xc_MN++)
              Port_require(Port_xc_values[Port_xc_MN] == Port_xc_mark(Port_xc_kind + 1, Port_xc_spin, Port_xc_axis, Port_xc_MN));
          Port_xc_data(Port_xc_kind == 0 ? "DDEN_EXTERNAL" : "DEXC_EXTERNAL",
                        Port_xc_spin, Port_xc_axis, Port_xc_values, Port_xc_points + 2);
          if (Port_xc_internal[Port_xc_kind]) {
            Port_require(Port_xc_captured[Port_xc_kind][Port_xc_spin][Port_xc_axis] == 1);
            Port_xc_data(Port_xc_kind == 0 ? "DDEN_INTERNAL" : "DEXC_INTERNAL", Port_xc_spin, Port_xc_axis,
                          Port_xc_snapshot[Port_xc_kind][Port_xc_spin][Port_xc_axis], Port_xc_points);
          }
        }
    printf("XC_END %d\n", Port_xc_case);
  }

  My_NumGridD = Port_xc_saved_points; SpinP_switch = Port_xc_saved_spin;
  PCC_switch = Port_xc_saved_pcc; dc_Type = Port_xc_saved_dc;
  PCCDensity_Grid_D = Port_xc_saved_core;
  memcpy(Min_Grid_Index_D, Port_xc_saved_min, sizeof(Port_xc_saved_min));
  memcpy(Max_Grid_Index_D, Port_xc_saved_max, sizeof(Port_xc_saved_max));
  memcpy(gtv, Port_xc_saved_gtv, sizeof(Port_xc_saved_gtv));
  for (int Port_xc_spin = 0; Port_xc_spin < 4; Port_xc_spin++) {
    free(Port_xc_den[Port_xc_spin]); free(Port_xc_v[Port_xc_spin]); free(Port_xc_core[Port_xc_spin]);
  }
  free(Port_xc_den); free(Port_xc_v); free(Port_xc_core);
  for (int Port_xc_kind = 0; Port_xc_kind < 2; Port_xc_kind++) {
    for (int Port_xc_spin = 0; Port_xc_spin < 2; Port_xc_spin++) {
      for (int Port_xc_axis = 0; Port_xc_axis < 3; Port_xc_axis++) free(Port_xc_grad[Port_xc_kind][Port_xc_spin][Port_xc_axis]);
      free(Port_xc_grad[Port_xc_kind][Port_xc_spin]);
    }
    free(Port_xc_grad[Port_xc_kind]);
  }
}
