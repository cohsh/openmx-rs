/* Direct comparison of Set_XC_Grid with defined arguments. Compile this
 * fixture in its own translation unit. The original callers that index
 * two-element pointer arrays at 2 and 3 are never invoked here.
 *
 * Reuse the XC cases, allocation observations and OpenMP hooks of the
 * Hamiltonian fixture. Only Port_xc_cases runs. Link both implementations
 * with --wrap=Set_XC_Grid and the hooks listed in Port_Set_XC_Grid.c and
 * Port_Set_Hamiltonian.c. Use one worker for the reference comparison. */
#ifndef PORT_XC_GRID_UNITS_H
#define PORT_XC_GRID_UNITS_H

#define Port_ham_main Port_xc_unused_hamiltonian_main
#include "Port_Set_Hamiltonian.c"
#undef Port_ham_main

extern __typeof__(Set_XC_Grid) __real_Set_XC_Grid;

enum Port_xc_arguments { Port_xc_full, Port_xc_used };
static enum Port_xc_arguments Port_xc_form;
static int Port_xc_direct_calls, Port_xc_extra_calls;

/* The reference receives four initialized density and potential planes.
 * Only the noncollinear rotation at Set_XC_Grid.c:1034 uses slots 2 and 3.
 * Only GGA mode 3 omits even Vxc0 and Vxc1 (Stress.c:2702-2708).
 * GGA keeps the caller's gradient pointers, including internal allocation requests. */
static void Port_xc_invoke(int SCF_iter, int XC_P_switch, int XC_switch,
                           double *Den0, double *Den1, double *Den2, double *Den3,
                           double **output, double ***dEXC_dGD, double ***dDen_Grid)
{
  const int transverse = SpinP_switch == 3 && (XC_P_switch == 1 || XC_P_switch == 2);
  const int written = XC_switch == 4 && XC_P_switch == 3 ? 0 : (transverse ? 4 : 2);
  double unused[4][Port_xc_storage], *v[4];
  Port_require(Den0 && Den1 && Den2 && Den3);
  for (int i = 0; i < 4; i++) {
    /* The stress fixture normally passes four NULLs. Supply initialized
     * storage for the full call and check that no component is written. */
    if (!output[i]) {
      Port_require(written == 0);
      for (int n = 0; n < Port_xc_storage; n++) unused[i][n] = Port_xc_mark(0, i, 0, n);
    }
    v[i] = output[i] ? output[i] : unused[i];
  }
  const int full = Port_xc_form == Port_xc_full;
  const int angles = full || transverse;
  const int gradients = full || XC_switch == 4;
  __real_Set_XC_Grid(SCF_iter, XC_P_switch, XC_switch, Den0, Den1,
                     angles ? Den2 : NULL, angles ? Den3 : NULL,
                     full || written ? v[0] : NULL, full || written ? v[1] : NULL,
                     angles ? v[2] : NULL, angles ? v[3] : NULL,
                     gradients ? dEXC_dGD : NULL, gradients ? dDen_Grid : NULL);
  for (int i = written; i < 4; i++)
    for (int n = 0; n < Port_xc_storage; n++)
      Port_require(v[i][n] == Port_xc_mark(0, i, 0, n));
}

/* The fixture's nonempty PBE potential and stress cases use spin 3.
 * Exercise both collinear profiles on its same 5 x 5 x 5 interpolation
 * grid. Take fresh copies of the initialized output and gradient storage
 * before each call so that no earlier result can supply a missing write. */
static void Port_xc_collinear(int SCF_iter, double *Den0, double *Den1, double *Den2, double *Den3,
                              double **output, double ***dEXC_dGD, double ***dDen_Grid)
{
  double down[Port_xc_storage], values[4][Port_xc_storage], *v[4], gradient[2][2][3][Port_xc_storage];
  double *rows[2][2][3], **planes[2][2];
  double ***source[] = {dEXC_dGD, dDen_Grid};
  int saved_spin = SpinP_switch;
  Port_require(dEXC_dGD && dDen_Grid && Port_xc_active && !Port_ham_active);
  Port_xc_active = 0;  /* The parent fixture counts only its own call. */
  for (SpinP_switch = 0; SpinP_switch <= 1; SpinP_switch++) {
    for (int mode = 1; mode <= 3; mode += 2) {
      /* Set_Density_Grid.c:1257 copies the first plane for spin off. */
      const double *input = SpinP_switch ? Den1 : Den0;
      memcpy(down, input, sizeof(down));
      for (int i = 0; i < 4; i++) v[i] = memcpy(values[i], output[i], sizeof(values[i]));
      for (int kind = 0; kind < 2; kind++)
        for (int spin = 0; spin < 2; spin++) {
          planes[kind][spin] = rows[kind][spin];
          for (int axis = 0; axis < 3; axis++) {
            rows[kind][spin][axis] = gradient[kind][spin][axis];
            memcpy(rows[kind][spin][axis], source[kind][spin][axis], sizeof(gradient[0][0][0]));
          }
        }
      printf("XC_COLLINEAR %d %d %d\n", SpinP_switch, mode, My_NumGridD);
      Port_xc_invoke(SCF_iter, mode, 4, Den0, down, Den2, Den3, v, planes[0], planes[1]);
      Port_require(!memcmp(down, input, sizeof(down)));
      for (int i = 0; i < 4; i++) {
        if (mode == 1 && i < 2)
          Port_require(memcmp(v[i], output[i], My_NumGridD * sizeof(double)) != 0);
        Port_require(!memcmp(v[i] + My_NumGridD, output[i] + My_NumGridD, 2 * sizeof(double)));
        Port_xc_data("VXC", i, -1, v[i], Port_xc_storage);
      }
      PORT_XC_EACH_GRADIENT(kind, spin, axis) {
        double *row = rows[kind][spin][axis];
        Port_require(memcmp(row, source[kind][spin][axis], My_NumGridD * sizeof(double)) != 0);
        Port_require(!memcmp(row + My_NumGridD, source[kind][spin][axis] + My_NumGridD,
                             (Port_xc_storage - My_NumGridD) * sizeof(double)));
        Port_xc_data(kind ? "DDEN_EXTERNAL" : "DEXC_EXTERNAL", spin, axis, row, Port_xc_storage);
      }
      Port_xc_extra_calls++;
    }
  }
  SpinP_switch = saved_spin;
  Port_xc_active = 1;
}

void __wrap_Set_XC_Grid(PORT_XC_GRID_ARGUMENTS)
{
  double *output[] = {Vxc0, Vxc1, Vxc2, Vxc3};
  Port_require(Port_xc_active && My_NumGridD >= 0 && My_NumGridD <= Port_xc_capacity);
  if (XC_switch == 4 && XC_P_switch == 0 && My_NumGridD == Port_xc_capacity)
    Port_xc_collinear(SCF_iter, Den0, Den1, Den2, Den3, output, dEXC_dGD, dDen_Grid);
  Port_xc_invoke(SCF_iter, XC_P_switch, XC_switch, Den0, Den1, Den2, Den3, output, dEXC_dGD, dDen_Grid);
  Port_xc_direct_calls++;
}

/* Call after MPI_Init with mpi_comm_level1 set to the one-rank communicator. */
static void Port_xc_grid_units(enum Port_xc_arguments form)
{
  int rank, size;
  MPI_Comm_rank(mpi_comm_level1, &rank);
  MPI_Comm_size(mpi_comm_level1, &size);
  Port_require(size == 1 && rank == 0 && (form == Port_xc_full || form == Port_xc_used));
  omp_set_dynamic(0);
  omp_set_num_threads(1);
  Port_xc_form = form;
  Port_xc_direct_calls = Port_xc_extra_calls = 0;
  Port_xc_cases(rank, size, 1);
  Port_require(Port_xc_direct_calls == 16 && Port_xc_extra_calls == 4);
  printf("END Port_xc_grid_units %d %d\n", Port_xc_direct_calls, Port_xc_extra_calls);
  Port_require(fflush(stdout) == 0);
}

#ifdef PORT_XC_GRID_MAIN
int main(int argc, char **argv)
{
  if (argc != 2 || (strcmp(argv[1], "full") && strcmp(argv[1], "used"))) return 2;
  enum Port_xc_arguments form = !strcmp(argv[1], "full") ? Port_xc_full : Port_xc_used;
  MPI_Init(&argc, &argv);
  mpi_comm_level1 = MPI_COMM_WORLD;
  Port_xc_grid_units(form);
  return MPI_Finalize();
}
#endif
#endif
