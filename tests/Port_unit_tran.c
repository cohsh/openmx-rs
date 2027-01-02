/* Transport units of the function-level driver: the Green's functions of the
 * leads and of the central region, the integration path, the eigenchannels, the
 * matrices and grids of the leads, and the checks of the input.
 * Each case is a process of its own, so that its inputs are not released. */
#include "Port_unit_cases.h"
#include "tran_variables.h"

/* Declared by no header of the reference version. The original of the first
 * one, which its makefile leaves out, is compiled with the name under which the
 * Rust library exports it. */
void Port_TRAN_Calc_SurfGreen_Sanvito_TRAN_Calc_SurfGreen_Sanvito(
  int side, dcomplex w, int n, dcomplex *h00, dcomplex *h01, dcomplex *s00, dcomplex *s01, int iteration_max,
  double eps, dcomplex *gr);
/* Private functions that nothing calls. PRIVATE in tools/unit_cases.py lists
 * these names. */
void Port_TRAN_Calc_SurfGreen_TRAN_Calc_SurfGreen_transfer(
  dcomplex w, int n, dcomplex *h00, dcomplex *h01, dcomplex *s00, dcomplex *s01, int iteration_max, double eps,
  dcomplex *G00);
void Port_TRAN_Calc_SurfGreen_TRAN_Calc_SurfGreen_Multiple_Inverse(
  dcomplex w, int n, double *h00, double *h01, double *s00, double *s01, int iteration_max, double eps, dcomplex *gr);
void Set_GL(double x1, double x2, double *x, double *w, int n);
void TRAN_Calc_Diagonalize(int n, dcomplex *evec, double *eval, int lscale);
int TRAN_Calc_OrtSpace(int NUM_c, dcomplex *SCC, dcomplex *rtS, dcomplex *rtSinv);
void TRAN_Calc_Linewidth(int NUM_c, dcomplex *SigmaL_R, dcomplex *SigmaR_R);
void TRAN_Calc_MatTrans(int NUM_c, dcomplex *SigmaL_R, dcomplex *GC_R, char *trans1, char *trans2);
void TRAN_Calc_LowdinOrt(int NUM_c, dcomplex *SigmaL_R, dcomplex *SigmaR_R, int NUM_cs, dcomplex *rtS,
                         dcomplex *rtSinv, dcomplex *ALbar, dcomplex *GamRbar);
void TRAN_Calc_ChannelLCAO(int NUM_c, int NUM_cs, dcomplex *rtSinv, dcomplex *ALbar, dcomplex *GamRbar,
                           double *eval, dcomplex *GC_R, int TRAN_Channel_Num, dcomplex **EChannel,
                           double *eigentrans);

/* Of the C library: the bytes that a block of malloc holds. */
size_t malloc_usable_size(void *Port_block);

/* Every array starts with values of Port_value, or with negative integers. An
 * output has PORT_GUARD of them behind the size that the routine knows. */
#define PORT_GUARD 3

static double *Port_new_d(int Port_n, int Port_seed)
{
  double *Port_v = malloc(sizeof(double)*Port_n);
  Port_radial(Port_v, Port_n, Port_seed, 0.0);
  return Port_v;
}

static dcomplex *Port_new_z(int Port_n, int Port_seed)
{
  return (dcomplex *)Port_new_d(2*Port_n, Port_seed);
}

static int *Port_new_i(int Port_n)
{
  int *Port_v = malloc(sizeof(int)*Port_n);
  while (--Port_n >= 0) Port_v[Port_n] = -7000 - Port_n;
  return Port_v;
}

static int *Port_copy_i(const int *Port_from, int Port_n)
{
  return memcpy(malloc(sizeof(int)*Port_n), Port_from, sizeof(int)*Port_n);
}

static double **Port_new_rows(int Port_m, int Port_n, int Port_seed)
{
  int Port_k;
  double **Port_v = malloc(sizeof(double *)*Port_m);
  for (Port_k=0; Port_k<Port_m; Port_k++) Port_v[Port_k] = Port_new_d(Port_n, Port_seed + 31*Port_k);
  return Port_v;
}

/* Port_m rows and Port_n columns, stored by columns, with PORT_GUARD elements
 * behind them. Values of a linear index would make a matrix of rank 2. */
static dcomplex *Port_matrix(int Port_m, int Port_n, double Port_scale, double Port_diagonal, int Port_seed)
{
  int Port_k;
  dcomplex *Port_v = malloc(sizeof(dcomplex)*(Port_m*Port_n + PORT_GUARD));
  for (Port_k=0; Port_k<Port_m*Port_n + PORT_GUARD; Port_k++) {
    Port_v[Port_k].r = Port_scale*Port_value(Port_seed + Port_k*Port_k);
    Port_v[Port_k].i = Port_scale*Port_value(Port_seed + Port_k*Port_k + Port_k + 50);
    if (Port_k%(Port_m+1) == 0) Port_v[Port_k].r += Port_diagonal;
  }
  return Port_v;
}

/* The Hermitian part of such a matrix. */
static dcomplex *Port_hermitian(int Port_n, double Port_scale, double Port_diagonal, int Port_seed)
{
  int Port_j, Port_k;
  dcomplex *Port_v = Port_matrix(Port_n, Port_n, Port_scale, Port_diagonal, Port_seed), *Port_a, *Port_b;
  for (Port_j=0; Port_j<Port_n; Port_j++)
    for (Port_k=0; Port_k<=Port_j; Port_k++) {
      Port_a = &Port_v[Port_n*Port_j + Port_k];
      Port_b = &Port_v[Port_n*Port_k + Port_j];
      Port_a->r = Port_b->r = 0.5*(Port_a->r + Port_b->r);
      Port_a->i = 0.5*(Port_a->i - Port_b->i);
      Port_b->i = -Port_a->i;
    }
  return Port_v;
}

/* Blocks that a routine allocates or fills. All of them are filled before any
 * of them is printed: blocks that share memory do not keep their values. */
static struct {
  const char *Port_label;
  int Port_side, Port_spin, Port_n;
  dcomplex *Port_v;
} Port_held[48];
static int Port_holds;

static void Port_hold(const char *Port_label, int Port_side, int Port_spin, dcomplex *Port_v, int Port_n)
{
  PORT_REQUIRE(Port_holds < PORT_RUNS(Port_held) && malloc_usable_size(Port_v) >= sizeof(dcomplex)*Port_n);
  Port_radial((double *)Port_v, 2*Port_n, 200*Port_holds, 0.0);
  Port_held[Port_holds].Port_label = Port_label;
  Port_held[Port_holds].Port_side = Port_side;
  Port_held[Port_holds].Port_spin = Port_spin;
  Port_held[Port_holds].Port_v = Port_v;
  Port_held[Port_holds++].Port_n = Port_n;
}

static void Port_show(void)
{
  int Port_k;
  for (Port_k=0; Port_k<Port_holds; Port_k++) {
    printf("%d %d ", Port_held[Port_k].Port_side, Port_held[Port_k].Port_spin);
    Port_z(Port_held[Port_k].Port_label, Port_held[Port_k].Port_v, Port_held[Port_k].Port_n);
  }
}

/* ---- TRAN_Calc_SurfGreen.c, TRAN_Calc_SurfGreen_Sanvito.c ------------------ */

/* h00, h01, s00 and s01 of a lead. The overlap is positive definite for every
 * phase between the cells, so that an energy above the real axis has as many
 * decaying as growing solutions, and the recursive method converges. */
static void Port_lead_blocks(dcomplex **Port_b, int n, int Port_seed)
{
  Port_b[0] = Port_hermitian(n, 0.3, -0.2, Port_seed);
  Port_b[1] = Port_matrix(n, n, 0.2, 0.1, Port_seed + 100);
  Port_b[2] = Port_hermitian(n, 0.05, 1.0, Port_seed + 200);
  Port_b[3] = Port_matrix(n, n, 0.01, 0.05, Port_seed + 300);
}

/* The methods of the first unit, which leaves the calls of the second and third
 * in comments, and that of the second unit. Only the last one knows the side. */
enum { PORT_DIRECT, PORT_TRANSFER, PORT_INVERSE, PORT_SANVITO };

static void Port_surface(int Port_method, int side, dcomplex w, int n, dcomplex **Port_b, int iteration_max,
                         double eps)
{
  int Port_j, Port_k;
  dcomplex *h00 = Port_b[0], *h01 = Port_b[1], *s00 = Port_b[2], *s01 = Port_b[3];
  dcomplex *gr = Port_new_z(n*n + PORT_GUARD, 700);
  double *Port_real[4];
  printf("side %d w (%a,%a) n %d iteration_max %d eps %a\n", side, w.r, w.i, n, iteration_max, eps);
  if (Port_method == PORT_DIRECT)
    TRAN_Calc_SurfGreen_direct(w, n, h00, h01, s00, s01, iteration_max, eps, gr);
  else if (Port_method == PORT_TRANSFER)
    Port_TRAN_Calc_SurfGreen_TRAN_Calc_SurfGreen_transfer(w, n, h00, h01, s00, s01, iteration_max, eps, gr);
  else if (Port_method == PORT_SANVITO)
    Port_TRAN_Calc_SurfGreen_Sanvito_TRAN_Calc_SurfGreen_Sanvito(side, w, n, h00, h01, s00, s01, iteration_max,
                                                                eps, gr);
  else {        /* It takes real blocks. */
    for (Port_j=0; Port_j<4; Port_j++) {
      Port_real[Port_j] = malloc(sizeof(double)*n*n);
      for (Port_k=0; Port_k<n*n; Port_k++) Port_real[Port_j][Port_k] = Port_b[Port_j][Port_k].r;
    }
    Port_TRAN_Calc_SurfGreen_TRAN_Calc_SurfGreen_Multiple_Inverse(
      w, n, Port_real[0], Port_real[1], Port_real[2], Port_real[3], iteration_max, eps, gr);
    for (Port_j=0; Port_j<4; Port_j++) Port_d("real input", Port_real[Port_j], n*n);
  }
  Port_z("gr", gr, n*n + PORT_GUARD);
  for (Port_k=0; Port_k<4; Port_k++) Port_z("input", Port_b[Port_k], n*n);
}

/* Convergence after several steps, far above the real axis, and in the first
 * step. Then the limit of the iteration after one and after three steps. */
static void Port_case_surface_green(const char *Port_argument)
{
  static const struct { int n; dcomplex w; int iteration_max; double eps; } Port_runs[] = {
    {1, {0.1, 0.05}, 100, 1.0e-12}, {2, {0.1, 0.05}, 100, 1.0e-12}, {3, {-0.3, 0.01}, 100, 1.0e-12},
    {5, {0.2, 0.3}, 100, 1.0e-12}, {4, {0.0, 1.0e+12}, 100, 1.0e-12}, {4, {0.1, 0.05}, 100, 1.0e+3},
    {3, {0.1, 0.01}, 2, 1.0e-12}, {2, {0.1, 0.01}, 4, 0.0}
  };
  int Port_method, Port_k;
  dcomplex *Port_b[4];
  for (Port_method=PORT_DIRECT; Port_method<=PORT_INVERSE; Port_method++)
    for (Port_k=0; Port_k<PORT_RUNS(Port_runs); Port_k++) {
      Port_lead_blocks(Port_b, Port_runs[Port_k].n, 40*Port_k);
      Port_surface(Port_method, 0, Port_runs[Port_k].w, Port_runs[Port_k].n, Port_b,
                   Port_runs[Port_k].iteration_max, Port_runs[Port_k].eps);
    }
}

/* The element of one chain, or the block of two chains behind a unitary
 * transformation. */
static dcomplex *Port_chains(int n, dcomplex Port_p, dcomplex Port_q)
{
  const double Port_c = 0.48*cos(0.7), Port_s = 0.48*sin(0.7);
  dcomplex Port_e = {Port_p.r - Port_q.r, Port_p.i - Port_q.i}, *Port_v = malloc(sizeof(dcomplex)*n*n);
  Port_v[0] = Port_p;
  if (n == 2) {
    Port_v[0] = (dcomplex){0.64*Port_p.r + 0.36*Port_q.r, 0.64*Port_p.i + 0.36*Port_q.i};
    Port_v[1] = (dcomplex){Port_c*Port_e.r - Port_s*Port_e.i, Port_c*Port_e.i + Port_s*Port_e.r};
    Port_v[2] = (dcomplex){Port_c*Port_e.r + Port_s*Port_e.i, Port_c*Port_e.i - Port_s*Port_e.r};
    Port_v[3] = (dcomplex){0.36*Port_p.r + 0.64*Port_q.r, 0.36*Port_p.i + 0.64*Port_q.i};
  }
  return Port_v;
}

/* One chain with s00=1 and s01=0. */
static void Port_one_chain(dcomplex **Port_b, dcomplex h00, dcomplex h01)
{
  Port_b[0] = Port_chains(1, h00, h00);
  Port_b[1] = Port_chains(1, h01, h01);
  Port_b[2] = Port_chains(1, (dcomplex){1.0, 0.0}, h00);
  Port_b[3] = Port_chains(1, (dcomplex){0.0, 0.0}, h00);
}

/* The chain with the solutions 0.6*exp(i*PI*angle[0]) and exp(i*PI*angle[1])/0.6
 * of K01*lambda^2 + K00*lambda + K10 = 0. */
static void Port_two_solutions(dcomplex **Port_b, int side, dcomplex w, const double *Port_angle)
{
  double Port_phase = (side==0 ? 0.5 : -0.5)*PI*(Port_angle[0] + Port_angle[1]);
  dcomplex h01 = {0.4*cos(Port_phase), 0.4*sin(Port_phase)}, Port_k01 = {h01.r, side==0 ? -h01.i : h01.i};
  dcomplex Port_sum = {0.6*cos(PI*Port_angle[0]) + cos(PI*Port_angle[1])/0.6,
                       0.6*sin(PI*Port_angle[0]) + sin(PI*Port_angle[1])/0.6};
  Port_one_chain(Port_b, (dcomplex){w.r - (Port_sum.r*Port_k01.r - Port_sum.i*Port_k01.i),
                                    w.i - (Port_sum.r*Port_k01.i + Port_sum.i*Port_k01.r)}, h01);
}

static void Port_case_sanvito(const char *Port_argument)
{
  /* Every quadrant, and both directions of both axes. */
  static const double Port_angles[][2] = {{0.25, 0.75}, {1.25, 1.75}, {0.5, 1.5}, {0.0, 1.0}};
  const dcomplex w = {0.1, 0.05};
  int side, n, Port_k;
  dcomplex *Port_b[4];
  for (side=0; side<2; side++) {
    for (n=1; n<=5; n++) {
      Port_lead_blocks(Port_b, n, 50*n + side);
      Port_surface(PORT_SANVITO, side, w, n, Port_b, 100, 1.0e-12);
      Port_surface(PORT_SANVITO, side, (dcomplex){-0.3, 0.01}, n, Port_b, 100, 1.0e-12);
      /* The recursive method: converged, and at its limit after three steps. */
      Port_surface(PORT_SANVITO, side, (dcomplex){0.2, 2.0e+8}, n, Port_b, 100, 1.0e-22);
      Port_surface(PORT_SANVITO, side, (dcomplex){0.2, 2.0e+8}, n, Port_b, 4, 0.0);
    }
    for (Port_k=0; Port_k<PORT_RUNS(Port_angles); Port_k++) {
      Port_two_solutions(Port_b, side, w, Port_angles[Port_k]);
      Port_surface(PORT_SANVITO, side, w, 1, Port_b, 100, 1.0e-12);
    }
    /* Cells without coupling: one solution is zero and the other infinite. */
    Port_one_chain(Port_b, (dcomplex){-0.3, 0.0}, (dcomplex){0.0, 0.0});
    Port_surface(PORT_SANVITO, side, w, 1, Port_b, 100, 1.0e-12);
    /* A real energy, inside the band of the first chain and outside that of the second one. */
    for (n=1; n<=2; n++) {
      Port_b[0] = Port_chains(n, (dcomplex){0.2, 0.0}, (dcomplex){1.5, 0.0});
      Port_b[1] = Port_chains(n, (dcomplex){0.48, 0.15}, (dcomplex){0.27, -0.12});
      Port_b[2] = Port_chains(n, (dcomplex){1.0, 0.0}, (dcomplex){1.0, 0.0});
      Port_b[3] = Port_chains(n, (dcomplex){0.1, 0.0}, (dcomplex){0.05, 0.0});
      Port_surface(PORT_SANVITO, side, (dcomplex){0.1, 0.0}, n, Port_b, 100, 1.0e-12);
    }
  }
}

/* ---- TRAN_Set_IntegPath.c -------------------------------------------------- */

#define PORT_HARTREE 27.2113845

/* The path without a bias has 10 elements behind those that it sets. */
static void Port_path(int Port_method, double Port_left, double Port_right, double Port_temperature)
{
  static int Port_count;
  sprintf(filename, "tran-path-%d", Port_count++);
  TRAN_integration = Port_method;
  ChemP_e[0] = Port_left;
  ChemP_e[1] = Port_right;
  Order_Lead_Side[0] = Order_Lead_Side[1] = Tran_bias_neq_num_energy_step = tran_omega_n_scf = -7;
  Tran_bias_neq_lower_bound = Tran_bias_neq_upper_bound = -7.0;
  printf("TRAN_integration %d tran_bias_apply %d tran_num_poles %d\n", TRAN_integration, tran_bias_apply,
         tran_num_poles);
  TRAN_Set_IntegPath(MPI_COMM_WORLD, PORT_HARTREE, 8.61733e-5/PORT_HARTREE, Port_temperature);
  Port_i("Order_Lead_Side", Order_Lead_Side, 2);
  Port_d("Tran_bias_neq_lower_bound", &Tran_bias_neq_lower_bound, 1);
  Port_d("Tran_bias_neq_upper_bound", &Tran_bias_neq_upper_bound, 1);
  Port_i("Tran_bias_neq_num_energy_step", &Tran_bias_neq_num_energy_step, 1);
  Port_z("tran_omega_scf", tran_omega_scf, tran_omega_n_scf);
  Port_z("tran_omega_weight_scf", tran_omega_weight_scf, tran_omega_n_scf);
  Port_i("tran_integ_method_scf", tran_integ_method_scf, tran_omega_n_scf);
}

static void Port_case_path(const char *Port_argument)
{
  static const int Port_poles[] = {1, 2, 8, 40}, Port_points[] = {1, 2, 3, 5, 10, 41};
  int Port_k, n;
  double *x, *w;
  for (Port_k=0; Port_k<PORT_RUNS(Port_poles); Port_k++) {
    tran_num_poles = Port_poles[Port_k];
    Port_path(0, -0.21, -0.18, 300.0*(Port_k + 1));
  }
  Port_path(1, -0.21, -0.18, 300.0);
  Port_path(1, -0.15, -0.18, 5000.0);
  Port_path(2, -0.21, -0.18, 300.0);
  /* Both orders of the leads. Then every difference of the occupations is below
   * the cutoff, and the directory of the written file is absent. */
  tran_bias_apply = 1;
  tran_biasvoltage_e[0] = 0.002;
  tran_biasvoltage_e[1] = 0.012;
  Tran_bias_neq_im_energy = 0.01/PORT_HARTREE;
  Tran_bias_neq_energy_step = 0.02/PORT_HARTREE;
  Tran_bias_neq_cutoff = 1.0e-8;
  Port_path(0, -0.20, -0.19, 300.0);
  Port_path(0, -0.19, -0.20, 900.0);
  Tran_bias_neq_cutoff = 1.0;
  strcpy(filepath, "absent/");
  Port_path(0, -0.20, -0.19, 300.0);
  for (Port_k=0; Port_k<PORT_RUNS(Port_points); Port_k++) {
    n = Port_points[Port_k];
    x = Port_new_d(n + 2 + PORT_GUARD, 1);
    w = Port_new_d(n + 2 + PORT_GUARD, 2);
    Set_GL(-1.0, 1.0 + Port_k, x, w, n);
    Port_d("x", x, n + 2 + PORT_GUARD);
    Port_d("w", w, n + 2 + PORT_GUARD);
  }
}

/* The path that refuses a bias, and the path without poles. */
static void Port_case_path_invalid(const char *Port_argument)
{
  int Port_bias = !strcmp(Port_argument, "bias");
  tran_biasvoltage_e[1] = 0.01;
  Port_ends = 1;
  Port_path(Port_bias, -0.2, -0.2, 300.0);
}

/* ---- TRAN_Channel_Functions.c ---------------------------------------------- */

/* The calls of MTRAN_EigenChannel.c for an overlap whose rank is Port_terms:
 * two orbitals with the same number modulo Port_terms differ by a phase. */
static void Port_channels(int n, int Port_terms, int Port_count)
{
  int Port_j, Port_k, NUM_cs, Port_n2 = n*n + PORT_GUARD;
  double *eval = Port_new_d(n + PORT_GUARD, 3), *eigentrans = Port_new_d(Port_count + PORT_GUARD, 5);
  double Port_phase;
  dcomplex *Port_s = Port_hermitian(Port_terms, 0.1, 1.0, 10*n), *Port_overlap = Port_new_z(n*n, 0);
  dcomplex *SigmaL_R = Port_matrix(n, n, 0.5, 0.1, 20*n), *SigmaR_R = Port_matrix(n, n, 0.5, 0.1, 30*n);
  dcomplex *GC_R = Port_matrix(n, n, 0.4, 0.9, 40*n), *ALbar = Port_new_z(Port_n2, 1);
  dcomplex *rtS = Port_new_z(Port_n2, 2), *rtSinv = Port_new_z(Port_n2, 3), *GamRbar = Port_new_z(Port_n2, 4);
  dcomplex **EChannel;
  for (Port_j=0; Port_j<n; Port_j++)
    for (Port_k=0; Port_k<n; Port_k++) {
      dcomplex Port_e = Port_s[Port_terms*(Port_j%Port_terms) + Port_k%Port_terms];
      Port_phase = 0.3*(Port_j*Port_j - Port_k*Port_k);
      Port_overlap[n*Port_j + Port_k].r = Port_e.r*cos(Port_phase) - Port_e.i*sin(Port_phase);
      Port_overlap[n*Port_j + Port_k].i = Port_e.r*sin(Port_phase) + Port_e.i*cos(Port_phase);
    }
  PORT_ROWS(EChannel, Port_count, n + PORT_GUARD);
  for (Port_k=0; Port_k<Port_count; Port_k++)
    Port_radial((double *)EChannel[Port_k], 2*(n + PORT_GUARD), 90*Port_k, 0.0);
  NUM_cs = TRAN_Calc_OrtSpace(n, Port_overlap, rtS, rtSinv);
  printf("n %d NUM_cs %d channels %d\n", n, NUM_cs, Port_count);
  PORT_REQUIRE(NUM_cs == Port_terms);
  Port_z("rtS", rtS, Port_n2);
  Port_z("rtSinv", rtSinv, Port_n2);
  TRAN_Calc_Linewidth(n, SigmaL_R, SigmaR_R);
  Port_z("SigmaL_R", SigmaL_R, Port_n2);
  Port_z("SigmaR_R", SigmaR_R, Port_n2);
  TRAN_Calc_MatTrans(n, SigmaL_R, GC_R, "N", "C");
  Port_z("SigmaL_R", SigmaL_R, Port_n2);
  TRAN_Calc_LowdinOrt(n, SigmaL_R, SigmaR_R, NUM_cs, rtS, rtSinv, ALbar, GamRbar);
  Port_z("ALbar", ALbar, Port_n2);
  Port_z("GamRbar", GamRbar, Port_n2);
  TRAN_Calc_Diagonalize(NUM_cs, ALbar, eval, 1);
  Port_z("ALbar", ALbar, Port_n2);
  Port_d("eval", eval, n + PORT_GUARD);
  TRAN_Calc_MatTrans(NUM_cs, GamRbar, ALbar, "C", "N");
  Port_z("GamRbar", GamRbar, Port_n2);
  TRAN_Calc_Diagonalize(NUM_cs, GamRbar, eval, 0);
  Port_z("GamRbar", GamRbar, Port_n2);
  TRAN_Calc_ChannelLCAO(n, NUM_cs, rtSinv, ALbar, GamRbar, eval, GC_R, Port_count, EChannel, eigentrans);
  Port_z("GC_R", GC_R, Port_n2);
  Port_d("eval", eval, n + PORT_GUARD);
  Port_d("eigentrans", eigentrans, Port_count + PORT_GUARD);
  for (Port_k=0; Port_k<Port_count; Port_k++) Port_z("EChannel", EChannel[Port_k], n + PORT_GUARD);
}

static void Port_case_channels(const char *Port_argument)
{
  /* The number of orbitals, the rank of the overlap and the number of channels. */
  static const int Port_runs[][3] = {
    {1, 1, 1}, {2, 2, 1}, {3, 3, 3}, {5, 5, 2}, {3, 1, 2}, {4, 2, 4}, {5, 3, 5}
  };
  static char *Port_trans[] = {"N", "T", "C"};
  int Port_j, Port_k;
  dcomplex *Port_v;
  for (Port_k=0; Port_k<PORT_RUNS(Port_runs); Port_k++)
    Port_channels(Port_runs[Port_k][0], Port_runs[Port_k][1], Port_runs[Port_k][2]);
  for (Port_j=0; Port_j<3; Port_j++)
    for (Port_k=0; Port_k<3; Port_k++) {
      Port_v = Port_matrix(3, 3, 1.0, 0.0, 7);
      TRAN_Calc_MatTrans(3, Port_v, Port_matrix(3, 3, 0.5, 0.2, 30), Port_trans[Port_j], Port_trans[Port_k]);
      Port_z("MatTrans", Port_v, 9 + PORT_GUARD);
    }
}

/* LAPACK refuses the leading dimension 0. */
static void Port_case_channels_invalid(const char *Port_argument)
{
  Port_ends = 1;
  TRAN_Calc_Diagonalize(0, Port_new_z(1, 1), Port_new_d(1, 1), 0);
}

/* ---- the tables of the leads: TRAN_Allocate.c, TRAN_Allocate_NC.c, TRAN_Set_SurfOverlap.c,
 *      TRAN_Set_SurfOverlap_NC.c, TRAN_Apply_Bias2e.c, TRAN_Deallocate_RestartFile.c ---- */

/* The cells of the neighbors: those of the first, the last and no lead, each
 * also with an image along the other axes. */
static const int Port_cells[][4] = {
  {0, 0, 0, 0}, {0, -1, 0, 0}, {0, 1, 0, 0}, {0, 0, 1, -1}, {0, -1, 1, 2}, {0, 1, -1, 1}
};
static char *Port_sides[] = {"left", "Right"};

/* [1..atomnum][0..FNAN][Spe_Total_NO][Spe_Total_NO], as TRAN_Input_HKS allocates it. */
static double *****Port_lead_matrices(int side, int Port_count, int Port_seed)
{
  int k, GA_AN, LB_AN, *Port_kind = WhatSpecies_e[side], *Port_orbitals = Spe_Total_NO_e[side];
  double *****Port_m = malloc(sizeof(double ****)*Port_count);
  for (k=0; k<Port_count; k++) {
    Port_m[k] = malloc(sizeof(double ***)*(atomnum_e[side]+1));
    Port_m[k][0] = NULL;
    for (GA_AN=1; GA_AN<=atomnum_e[side]; GA_AN++) {
      Port_m[k][GA_AN] = malloc(sizeof(double **)*(FNAN_e[side][GA_AN]+1));
      for (LB_AN=0; LB_AN<=FNAN_e[side][GA_AN]; LB_AN++)
        Port_m[k][GA_AN][LB_AN] = Port_new_rows(Port_orbitals[Port_kind[GA_AN]],
                                                Port_orbitals[Port_kind[natn_e[side][GA_AN][LB_AN]]],
                                                Port_seed + 1000*k + 100*GA_AN + 11*LB_AN);
    }
  }
  return Port_m;
}

/* Two or three atoms of two species. The orbitals before the contraction, for
 * which the matrices have room, are more than those that the routines use. */
static void Port_lead_tables(int side, int Port_spin)
{
  static const int Port_species[][4] = {{-1, 0, 1, -1}, {-1, 1, 0, 0}};
  static const int Port_contracted[] = {2, 1}, Port_all[] = {3, 2};
  int GA_AN, LB_AN, Port_k, Port_n = 2 + side;
  SpinP_switch_e[side] = Port_spin;
  atomnum_e[side] = Matomnum_e[side] = MatomnumF_e[side] = MatomnumS_e[side] = Port_n;
  SpeciesNum_e[side] = 2;
  TCpyCell_e[side] = PORT_RUNS(Port_cells) - 1;
  Max_FSNAN_e[side] = TCpyCell_e[side];
  ScaleSize_e[side] = 1.2;
  WhatSpecies_e[side] = Port_copy_i(Port_species[side], Port_n + 1);
  Spe_Total_CNO_e[side] = Port_copy_i(Port_contracted, 2);
  Spe_Total_NO_e[side] = Port_copy_i(Port_all, 2);
  FNAN_e[side] = Port_new_i(Port_n + 1);
  PORT_ROWS(natn_e[side], Port_n + 1, TCpyCell_e[side] + 1);
  PORT_ROWS(ncn_e[side], Port_n + 1, TCpyCell_e[side] + 1);
  for (GA_AN=1; GA_AN<=Port_n; GA_AN++) {
    FNAN_e[side][GA_AN] = TCpyCell_e[side] - GA_AN/2;
    for (LB_AN=0; LB_AN<=FNAN_e[side][GA_AN]; LB_AN++) {
      natn_e[side][GA_AN][LB_AN] = 1 + (GA_AN - 1 + LB_AN)%Port_n;
      ncn_e[side][GA_AN][LB_AN] = LB_AN;
    }
  }
  atv_ijk_e[side] = malloc(sizeof(int *)*(TCpyCell_e[side] + 1));
  for (Port_k=0; Port_k<=TCpyCell_e[side]; Port_k++)
    atv_ijk_e[side][Port_k] = Port_copy_i(Port_cells[Port_k], 4);
  Gxyz_e[side] = Port_new_rows(Port_n + 1, 4, 1);
  OLP_e[side] = Port_lead_matrices(side, 4, 10000*side);
  H_e[side] = Port_lead_matrices(side, Port_spin + 1, 10000*side + 5000);
  DM_e[side] = malloc(sizeof(double *****));
  DM_e[side][0] = Port_lead_matrices(side, Port_spin + 1, 0);
  if (Port_spin == 3) iHNL_e[side] = Port_lead_matrices(side, 3, 10000*side + 9000);
  Ngrid1_e[side] = 2 + side;
  Ngrid2_e[side] = 2;
  Ngrid3_e[side] = 3;
  dDen_Grid_e[side] = Port_new_d(6*Ngrid1_e[side], 2);
  dVHart_Grid_e[side] = Port_new_d(6*Ngrid1_e[side] + PORT_GUARD, 3);
}

static void Port_bias(int side, double voltage)
{
  int k, GA_AN, LB_AN, i, *Port_kind = WhatSpecies_e[side], *Port_orbitals = Spe_Total_NO_e[side];
  ChemP_e[side] = -0.2 + 0.01*side;
  TRAN_Apply_Bias2e(MPI_COMM_WORLD, side, voltage, PORT_HARTREE, SpinP_switch_e[side], atomnum_e[side],
                    Port_kind, Spe_Total_CNO_e[side], FNAN_e[side], natn_e[side], Ngrid1_e[side],
                    Ngrid2_e[side], Ngrid3_e[side], OLP_e[side][0], &ChemP_e[side], H_e[side],
                    dVHart_Grid_e[side]);
  Port_d("ChemP_e", ChemP_e, 2);
  Port_d("dVHart_Grid_e", dVHart_Grid_e[side], Ngrid1_e[side]*Ngrid2_e[side]*Ngrid3_e[side] + PORT_GUARD);
  for (k=0; k<=SpinP_switch_e[side]; k++)
    for (GA_AN=1; GA_AN<=atomnum_e[side]; GA_AN++)
      for (LB_AN=0; LB_AN<=FNAN_e[side][GA_AN]; LB_AN++)
        for (i=0; i<Port_orbitals[Port_kind[GA_AN]]; i++) {
          printf("%d %d %d %d ", k, GA_AN, LB_AN, i);
          Port_d("H_e", H_e[side][k][GA_AN][LB_AN][i], Port_orbitals[Port_kind[natn_e[side][GA_AN][LB_AN]]]);
        }
}

/* The blocks of both leads. A call for one lead leaves those of the other one. */
static void Port_lead_region(int Port_noncollinear)
{
  static const double Port_k23[][2] = {{0.0, 0.0}, {0.21, -0.37}};
  int side, k, Port_k, Port_n;
  if (Port_noncollinear) TRAN_Allocate_Lead_Region_NC(MPI_COMM_WORLD);
  else TRAN_Allocate_Lead_Region(MPI_COMM_WORLD);
  Port_i("NUM_e", NUM_e, 2);
  Port_holds = 0;
  for (side=0; side<2; side++) {
    Port_n = (NUM_e[side]+1)*(NUM_e[side]+1);
    if (Port_noncollinear) {
      Port_hold("S00_nc_e", side, 0, S00_nc_e[side], Port_n);
      Port_hold("S01_nc_e", side, 0, S01_nc_e[side], Port_n);
      Port_hold("H00_nc_e", side, 0, H00_nc_e[side], Port_n);
      Port_hold("H01_nc_e", side, 0, H01_nc_e[side], Port_n);
      continue;
    }
    Port_hold("S00_e", side, 0, S00_e[side], Port_n);
    Port_hold("S01_e", side, 0, S01_e[side], Port_n);
    for (k=0; k<=SpinP_switch_e[side]; k++) {
      Port_hold("H00_e", side, k, H00_e[side][k], Port_n);
      Port_hold("H01_e", side, k, H01_e[side][k], Port_n);
    }
  }
  Port_show();
  for (side=0; side<2; side++)
    for (Port_k=0; Port_k<PORT_RUNS(Port_k23); Port_k++) {
      if (Port_noncollinear)
        TRAN_Set_SurfOverlap_NC(MPI_COMM_WORLD, Port_sides[side], Port_k23[Port_k][0], Port_k23[Port_k][1]);
      else TRAN_Set_SurfOverlap(MPI_COMM_WORLD, Port_sides[side], Port_k23[Port_k][0], Port_k23[Port_k][1]);
      Port_show();
    }
  if (Port_noncollinear) TRAN_Deallocate_Lead_Region_NC();
  else TRAN_Deallocate_Lead_Region();
}

static void Port_case_leads(const char *Port_argument)
{
  static const int Port_spins[][2] = {{0, 1}, {1, 0}, {3, 3}};
  int side, Port_k;
  for (Port_k=0; Port_k<PORT_RUNS(Port_spins); Port_k++) {
    for (side=0; side<2; side++) Port_lead_tables(side, Port_spins[Port_k][side]);
    Port_lead_region(0);
    if (Port_spins[Port_k][0] == 3) Port_lead_region(1);
    for (side=0; side<2; side++) Port_bias(side, 0.013 - 0.031*side);
    for (side=0; side<2; side++) TRAN_Deallocate_RestartFile(Port_sides[side]);
  }
}

/* The blocks of the central region, for leads with 3 and 5 orbitals. */
static void Port_case_central(const char *Port_argument)
{
  static const int Port_spins[] = {0, 1, 3};
  int Port_species[] = {-1, 1, 0, 0, 1}, Port_orbitals[] = {2, 1}, k, Port_k, Port_atoms;
  NUM_e[0] = 3;
  NUM_e[1] = 5;
  for (Port_k=0; Port_k<PORT_RUNS(Port_spins); Port_k++) {
    Port_atoms = Port_k + 2;
    TRAN_Allocate_Cregion(MPI_COMM_WORLD, Port_spins[Port_k], Port_atoms, Port_species, Port_orbitals);
    Port_holds = 0;
    Port_hold("SCC", 0, 0, SCC, NUM_c*NUM_c);
    Port_hold("SCL", 0, 0, SCL, NUM_c*NUM_e[0]);
    Port_hold("SCR", 0, 0, SCR, NUM_c*NUM_e[1]);
    for (k=0; k<=Port_spins[Port_k]; k++) {
      Port_hold("HCC", 0, k, HCC[k], NUM_c*NUM_c);
      Port_hold("HCL", 0, k, HCL[k], NUM_c*NUM_e[0]);
      Port_hold("HCR", 0, k, HCR[k], NUM_c*NUM_e[1]);
    }
    Port_show();
    TRAN_Deallocate_Cregion(Port_spins[Port_k]);
    TRAN_Allocate_Cregion_NC(MPI_COMM_WORLD, Port_spins[Port_k], Port_atoms, Port_species, Port_orbitals);
    Port_holds = 0;
    Port_hold("SCC_nc", 0, 0, SCC_nc, NUM_c*NUM_c);
    Port_hold("SCL_nc", 0, 0, SCL_nc, NUM_c*NUM_e[0]);
    Port_hold("SCR_nc", 0, 0, SCR_nc, NUM_c*NUM_e[1]);
    Port_hold("HCC_nc", 0, 0, HCC_nc, NUM_c*NUM_c);
    Port_hold("HCL_nc", 0, 0, HCL_nc, NUM_c*NUM_e[0]);
    Port_hold("HCR_nc", 0, 0, HCR_nc, NUM_c*NUM_e[1]);
    Port_show();
    TRAN_Deallocate_Cregion_NC(Port_spins[Port_k]);
    TRAN_Allocate_Atoms(Port_atoms);
    PORT_REQUIRE(malloc_usable_size(TRAN_region) >= sizeof(int)*(Port_atoms+1));
    PORT_REQUIRE(malloc_usable_size(TRAN_Original_Id) >= sizeof(int)*(Port_atoms+1));
    for (k=0; k<=Port_atoms; k++) { TRAN_region[k] = 10 + k; TRAN_Original_Id[k] = 20 + k; }
    Port_i("TRAN_region", TRAN_region, Port_atoms + 1);
    Port_i("TRAN_Original_Id", TRAN_Original_Id, Port_atoms + 1);
    /* These three belong to the integration path. */
    tran_omega_scf = Port_new_z(4, 1);
    tran_omega_weight_scf = Port_new_z(4, 2);
    tran_integ_method_scf = Port_new_i(4);
    TRAN_Deallocate_Atoms();
  }
}

/* ---- TRAN_Add_Density_Lead.c, TRAN_Add_ADensity_Lead.c, TRAN_Output_HKS_Write_Grid.c,
 *      TRAN_Deallocate_Electrode_Grid.c ---- */

#define PORT_PLANE 6                    /* 2 times 3 points */
#define PORT_POINTS (6*PORT_PLANE)

static dcomplex ****Port_boundary(const int *Port_planes)
{
  int side, n1;
  dcomplex ****Port_v = malloc(sizeof(dcomplex ***)*2);
  for (side=0; side<2; side++) {
    Port_v[side] = malloc(sizeof(dcomplex **)*Port_planes[side]);
    for (n1=0; n1<Port_planes[side]; n1++) PORT_ROWS(Port_v[side][n1], 2, 3);
  }
  return Port_v;
}

/* Two planes of the left lead, one of neither, and three of the right one. The
 * partition D has another order, and four points outside the grid. */
static void Port_electrode_grid(int Port_spin)
{
  static int Port_from[PORT_POINTS], *Port_from_rank[] = {Port_from}, Port_rank_zero[] = {0};
  static int Port_to[PORT_POINTS], *Port_to_rank[] = {Port_to};
  static int Port_count[] = {PORT_POINTS}, Port_begin[] = {0, PORT_POINTS};
  static const int Port_planes[] = {2, 3};
  int side, mode, Port_k, Port_rows = Port_spin==3 ? 4 : 2, Port_n = PORT_POINTS + PORT_GUARD;
  double **Port_b = Port_new_rows(Port_rows, Port_n, 1), *Port_a = Port_new_d(Port_n, 60);
  FILE *fp;
  TRAN_grid_bound[0] = 1;
  TRAN_grid_bound[1] = 3;
  ElectrodeDensity_Grid = malloc(sizeof(double **)*2);
  for (side=0; side<2; side++) {
    SpinP_switch_e[side] = Port_spin;
    ElectrodeDensity_Grid[side] = Port_new_rows(Port_spin + 1, Port_planes[side]*PORT_PLANE, 300 + 200*side);
    Ngrid1_e[side] = 2 + side;
    IntNgrid1_e[side] = 4 - side;
  }
  ElectrodeADensity_Grid = Port_new_rows(2, 3*PORT_PLANE, 800);
  ElectrodedVHart_Grid = Port_new_rows(2, 3*PORT_PLANE, 900);
  VHart_Boundary = Port_boundary(Ngrid1_e);
  dDen_IntBoundary = Port_boundary(IntNgrid1_e);
  /* The globals of Density_Grid_Copy_B2D. */
  SpinP_switch = Port_spin;
  My_NumGridB_AB = PORT_POINTS;
  My_NumGridD = PORT_POINTS + 4;
  Density_Grid_D = Port_new_rows(Port_rows, My_NumGridD + PORT_GUARD, 1000);
  NN_B2D_S = NN_B2D_R = 1;
  ID_NN_B2D_S = ID_NN_B2D_R = Port_rank_zero;
  GP_B2D_S = GP_B2D_R = Port_begin;
  Num_Snd_Grid_B2D = Num_Rcv_Grid_B2D = Port_count;
  Index_Snd_Grid_B2D = Port_from_rank;
  Index_Rcv_Grid_B2D = Port_to_rank;
  for (Port_k=0; Port_k<PORT_POINTS; Port_k++) {
    Port_from[Port_k] = PORT_POINTS - 1 - Port_k;
    Port_to[Port_k] = 2 + 5*Port_k%PORT_POINTS;
  }
  printf("SpinP_switch %d\n", Port_spin);
  TRAN_Add_Density_Lead(MPI_COMM_WORLD, Port_spin, 6, 2, 3, PORT_POINTS, Port_b);
  for (Port_k=0; Port_k<Port_rows; Port_k++) {
    Port_d("Density_Grid_B", Port_b[Port_k], Port_n);
    Port_d("Density_Grid_D", Density_Grid_D[Port_k], My_NumGridD + PORT_GUARD);
  }
  TRAN_Add_ADensity_Lead(MPI_COMM_WORLD, Port_spin, 6, 2, 3, PORT_POINTS, Port_a);
  Port_d("ADensity_Grid_B", Port_a, Port_n);
  for (mode=0; mode<2; mode++) {
    char Port_file[32];
    sprintf(Port_file, "tran-grid-%d-%d", Port_spin, mode);
    fp = fopen(Port_file, "wb");
    PORT_REQUIRE(fp != NULL);
    TRAN_Output_HKS_Write_Grid(MPI_COMM_WORLD, mode, 6, 2, 3, Port_b[0], Port_b[1], Port_a, fp);
    PORT_REQUIRE(fclose(fp) == 0);
  }
  TRAN_Deallocate_Electrode_Grid(2);
}

static void Port_case_electrode_grid(const char *Port_argument)
{
  Port_electrode_grid(0);
  Port_electrode_grid(1);
  Port_electrode_grid(3);
}

/* ---- TRAN_Distribute_Node.c ------------------------------------------------ */

static void Port_distribute(int Start, int End, int numprocs, int eachiwmax)
{
  int *IDStart = Port_new_i(numprocs + PORT_GUARD), *IDEnd = Port_new_i(numprocs + PORT_GUARD);
  int *Idxlist[8], Port_k;
  printf("Start %d End %d numprocs %d eachiwmax %d\n", Start, End, numprocs, eachiwmax);
  TRAN_Distribute_Node(Start, End, numprocs, IDStart, IDEnd);
  Port_i("IDStart", IDStart, numprocs + PORT_GUARD);
  Port_i("IDEnd", IDEnd, numprocs + PORT_GUARD);
  for (Port_k=0; Port_k<numprocs; Port_k++) Idxlist[Port_k] = Port_new_i(eachiwmax + PORT_GUARD);
  TRAN_Distribute_Node_Idx(Start, End, numprocs, eachiwmax, Idxlist);
  for (Port_k=0; Port_k<numprocs; Port_k++) Port_i("Idxlist", Idxlist[Port_k], eachiwmax + PORT_GUARD);
}

static void Port_case_distribute(const char *Port_argument)
{
  Port_distribute(1, 10, 3, 4);
  Port_distribute(1, 10, 1, 12);
  Port_distribute(0, 6, 7, 2);
  /* Ranks without an item. */
  Port_distribute(5, 6, 4, 2);
  Port_distribute(1, 0, 2, 1);
}

/* The last rank has four items. */
static void Port_case_distribute_invalid(const char *Port_argument)
{
  Port_ends = 1;
  Port_distribute(1, 10, 3, 3);
}

/* ---- TRAN_Check_Region.c, TRAN_Check_Region_Lead.c, TRAN_Check_Input.c ----- */

/* Atoms of the left, central and right regions along the first axis. */
static void Port_case_regions(const char *Port_argument)
{
  static int Port_species[] = {-1, 0, 0, 1, 1, 0}, Port_region[] = {-1, 2, 1, 11, 13, 12};
  static const double Port_x[] = {0.0, 0.0, 8.0, 12.0, 20.0, 1.0};
  /* No cutoffs that meet, those of species 0 and those of species 1. */
  static double Port_cuts[][2] = {{4.0, 3.0}, {9.5, 3.0}, {4.0, 9.5}};
  /* The switches TRAN_output_hks and TRAN_output_TranMain. */
  static const int Port_switches[][2] = {{0, 0}, {1, 0}, {0, 1}};
  int side, Port_j, Port_k;
  double **Port_xyz = Port_new_rows(6, 4, 1);
  for (Port_k=1; Port_k<6; Port_k++) Port_xyz[Port_k][1] = Port_x[Port_k];
  for (Port_k=1; Port_k<6; Port_k++) for (Port_j=2; Port_j<4; Port_j++) Port_xyz[Port_k][Port_j] *= 0.1;
  for (side=0; side<2; side++) {
    tv_e[side][1][1] = 10.0;  tv_e[side][1][2] = 0.1;  tv_e[side][1][3] = -0.2;
    tv_e[side][2][1] = 0.3;   tv_e[side][2][2] = 6.0;  tv_e[side][2][3] = 0.0;
    tv_e[side][3][1] = 0.0;   tv_e[side][3][2] = -0.4; tv_e[side][3][3] = 7.0 + side;
  }
  TRAN_region = Port_region;
  for (Port_k=0; Port_k<PORT_RUNS(Port_cuts); Port_k++) {
    printf("TRAN_Check_Region %d\n", TRAN_Check_Region(5, Port_species, Port_cuts[Port_k], Port_xyz));
    for (Port_j=0; Port_j<PORT_RUNS(Port_switches); Port_j++) {
      TRAN_output_hks = Port_switches[Port_j][0];
      TRAN_output_TranMain = Port_switches[Port_j][1];
      printf("TRAN_Check_Region_Lead %d\n",
             TRAN_Check_Region_Lead(3, Port_species, Port_cuts[Port_k], Port_xyz, tv_e[0]));
    }
  }
}

/* Two atoms in the left lead, one in the center and three in the right lead.
 * The atoms of a lead have another order in the calculation of the lead. */
static void Port_input(int Port_left, int Port_right)
{
  static int Port_species[] = {-1, 0, 1, 1, 0, 1, 0}, Port_orbitals[] = {3, 2};
  static int Port_ids[] = {-1, 2, 1, 1, 3, 1, 2};
  static int Port_species_e[2][4] = {{-1, 0, 1}, {-1, 0, 1, 1}}, Port_orbitals_e[2][2] = {{2, 3}, {2, 3}};
  Latomnum = 2;
  Catomnum = 1;
  Ratomnum = 3;
  WhatSpecies = Port_species;
  Spe_Total_NO = Port_orbitals;
  TRAN_Original_Id = Port_ids;
  WhatSpecies_e[0] = Port_species_e[0];
  WhatSpecies_e[1] = Port_species_e[1];
  Spe_Total_NO_e[0] = Port_orbitals_e[0];
  Spe_Total_NO_e[1] = Port_orbitals_e[1];
  Port_orbitals_e[0][0] = Port_left;
  Port_orbitals_e[1][1] = Port_right;
}

static void Port_case_check_input(const char *Port_argument)
{
  Port_input(9, 9);
  TRAN_Check_Input(MPI_COMM_WORLD, 3);
  Port_input(2, 3);
  TRAN_Check_Input(MPI_COMM_WORLD, 4);
  puts("both leads are accepted");
}

static void Port_case_check_input_invalid(const char *Port_argument)
{
  Port_input(9, 9);
  Port_ends = 1;
  TRAN_Check_Input(MPI_COMM_WORLD, 4);
}

/* ---- TRAN_Calc_CentGreen.c, TRAN_Calc_CentGreenLesser.c, TRAN_Calc_SelfEnergy.c, TRAN_Calc_Hopping_G.c,
 *      TRAN_Calc_OneTransmission.c ---- */

static void Port_green(int nc, int ne)
{
  int side, Port_n2 = nc*nc + PORT_GUARD, Port_order[2];
  double Port_chemp[] = {-0.2, -0.1};
  const dcomplex w = {0.1, 0.02};
  dcomplex value = {7.0, 7.0};
  dcomplex *SigmaL = Port_matrix(nc, nc, 0.05, 0.1, 10), *SigmaR = Port_matrix(nc, nc, 0.05, -0.1, 80);
  dcomplex *SigmaL_A = Port_matrix(nc, nc, 0.05, 0.1, 15), *SigmaR_A = Port_matrix(nc, nc, 0.05, -0.1, 85);
  dcomplex *HCC = Port_hermitian(nc, 0.1, -0.8, 150), *SCC = Port_hermitian(nc, 0.05, 1.0, 220);
  dcomplex *hce = Port_matrix(nc, ne, 0.3, 0.1, 290), *sce = Port_matrix(nc, ne, 0.1, 0.0, 360);
  dcomplex *gr = Port_matrix(ne, ne, 0.5, 0.7, 430), *GC_A = Port_matrix(nc, nc, 0.4, 0.9, 500);
  dcomplex *GC = Port_new_z(Port_n2, 1), *v1 = Port_new_z(Port_n2, 2), *v2 = Port_new_z(Port_n2, 3);
  dcomplex *Gless = Port_new_z(Port_n2, 4), *sigma = Port_new_z(Port_n2, 5);
  dcomplex *gh = Port_new_z(nc*ne + PORT_GUARD, 6);
  printf("nc %d ne %d\n", nc, ne);
  TRAN_Calc_CentGreen(w, nc, SigmaL, SigmaR, HCC, SCC, GC);
  Port_z("GC", GC, Port_n2);
  for (side=0; side<2; side++) {
    Port_order[0] = 1 - side;
    Port_order[1] = side;
    TRAN_Calc_CentGreenLesser(w, Port_chemp, nc, Port_order, SigmaL, SigmaR, GC, HCC, SCC, v1, v2, Gless);
    Port_z("v1", v1, Port_n2);
    Port_z("v2", v2, Port_n2);
    Port_z("Gless", Gless, Port_n2);
  }
  TRAN_Calc_SelfEnergy(w, ne, gr, nc, hce, sce, sigma);
  Port_z("sigma", sigma, Port_n2);
  TRAN_Calc_Hopping_G(w, ne, nc, gr, GC, hce, sce, gh);
  Port_z("gh", gh, nc*ne + PORT_GUARD);
  TRAN_Calc_OneTransmission(nc, SigmaL, SigmaL_A, SigmaR, SigmaR_A, GC, GC_A, v1, v2, &value);
  Port_z("value", &value, 1);
  Port_z("SigmaL", SigmaL, nc*nc);
  Port_z("SigmaL_A", SigmaL_A, nc*nc);
  Port_z("SigmaR", SigmaR, nc*nc);
  Port_z("SigmaR_A", SigmaR_A, nc*nc);
  Port_z("v1", v1, Port_n2);
  Port_z("v2", v2, Port_n2);
}

static void Port_case_green(const char *Port_argument)
{
  Port_green(1, 1);
  Port_green(1, 3);
  Port_green(2, 1);
  Port_green(3, 5);
  Port_green(5, 4);
}

/* ---- TRAN_adjust_Ngrid.c, TRAN_Set_MP.c, TRAN_Set_Value.c, TRAN_Credit.c --- */

static void Port_ngrid(int Port_second, int Port_third)
{
  int Port_n[] = {7, 8, 9};
  Ngrid1_e[0] = 10;  Ngrid2_e[0] = 4;  Ngrid3_e[0] = 6;
  Ngrid1_e[1] = 12;  Ngrid2_e[1] = Port_second;  Ngrid3_e[1] = Port_third;
  TRAN_adjust_Ngrid(MPI_COMM_WORLD, &Port_n[0], &Port_n[1], &Port_n[2]);
  Port_i("Ngrid", Port_n, 3);
}

static void Port_case_tables(const char *Port_argument)
{
  int Port_species[] = {-1, 2, 0, 1, 2}, Port_orbitals[] = {4, 9, 13}, job, Port_atoms, NUM, *MP;
  dcomplex *Port_v = Port_new_z(5 + PORT_GUARD, 1);
  for (job=0; job<2; job++)
    for (Port_atoms=0; Port_atoms<5; Port_atoms++) {
      MP = Port_new_i(5 + PORT_GUARD);
      TRAN_Set_MP(job, Port_atoms, Port_species, Port_orbitals, &NUM, MP);
      Port_i("NUM", &NUM, 1);
      Port_i("MP", MP, 5 + PORT_GUARD);
    }
  TRAN_Set_Value_double(Port_v, 5, 0.3, -1.7);
  Port_z("A", Port_v, 5 + PORT_GUARD);
  Port_ngrid(4, 6);
  TRAN_Credit(MPI_COMM_WORLD);
}

/* The leads differ along the axis of the argument. */
static void Port_case_ngrid_invalid(const char *Port_argument)
{
  Port_ends = 1;
  if (!strcmp(Port_argument, "2")) Port_ngrid(5, 6);
  else Port_ngrid(4, 5);
}

/* ---- dispatch --------------------------------------------------------------- */

#include "Port_transport_units.h"

int Port_tran_case(const char *Port_name, int argc, char **argv)
{
  static const struct { const char *Port_name; void (*Port_run)(const char *Port_argument); } Port_cases[] = {
    {"tran-surface-green", Port_case_surface_green},
    {"tran-sanvito", Port_case_sanvito},
    {"tran-path", Port_case_path},
    {"tran-path-invalid", Port_case_path_invalid},
    {"tran-channels", Port_case_channels},
    {"tran-channels-invalid", Port_case_channels_invalid},
    {"tran-leads", Port_case_leads},
    {"tran-central", Port_case_central},
    {"tran-electrode-grid", Port_case_electrode_grid},
    {"tran-distribute", Port_case_distribute},
    {"tran-distribute-invalid", Port_case_distribute_invalid},
    {"tran-regions", Port_case_regions},
    {"tran-check-input", Port_case_check_input},
    {"tran-check-input-invalid", Port_case_check_input_invalid},
    {"tran-green", Port_case_green},
    {"tran-tables", Port_case_tables},
    {"tran-ngrid-invalid", Port_case_ngrid_invalid}
  };
  int Port_k;
  for (Port_k=0; Port_k<PORT_RUNS(Port_cases); Port_k++)
    if (!strcmp(Port_name, Port_cases[Port_k].Port_name)) {
      Port_cases[Port_k].Port_run(argc > 3 ? argv[3] : "");
      return 1;
    }
  return 0;
}
