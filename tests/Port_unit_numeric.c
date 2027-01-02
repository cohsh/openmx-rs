/* Numeric units of the function-level driver: the exchange-correlation
 * functions, the interpolations of radial tables, the special functions, the
 * coordinates, the basis orbitals with their derivatives, the sorting, and
 * functions of larger units that nothing calls. */
#include "Port_unit_cases.h"
#include "Port_sort_cases.h"

/* Declared by no header of the reference version. */
int stringcomp(const void *a, const void *b);
Port_inverse_real Inverse;

/* Private functions. PRIVATE in tools/unit_cases.py lists these names. */
double Port_Gaunt_s3j(double j1, double j2, double j3, double m1, double m2, double m3);
int Port_Cutoff_factorize(int num0, int N, int *fund, int *pow, int must);
void Port_Cluster_DFT_ON2_qsort_complex(long n, long *a, double _Complex *b);
Port_inverse_complex Port_DIIS_Mixing_Rhok_Complex_Inverse, Port_Mixing_V_Complex_Inverse;
Port_inverse_real Port_ADIIS_Mixing_DM_Inverse, Port_DIIS_Mixing_DM_Inverse, Port_GR_Pulay_DM_Inverse,
    Port_Opt_Contraction_Inverse, Port_SetPara_DFT_Inverse, Port_DIIS_Mixing_Rhok_Inverse, Port_Mixing_V_Inverse,
    Port_Mixing_H_Inverse, Port_neb_Inverse, Port_RestartFileDFT_Inverse;
void Port_LNO_Calc_Inverse(int n, double *A);
logical Port_LNO_myselect(double wr, double wi);
void Port_Poisson_ESM_One_dim_FFT(FILE *fp, int sgn1, int sgn2, int k23, double *ReF2, double *ImF2, double prefac);
void Port_neb_Steepest_Decent(int iter, double ***neb_atom_coordinates, double norm, double Max_Force);

/* A mesh of Port_n points and a function on it, with values from element -1 to
 * element Port_n+2. The interpolations read element Port_n in the last
 * interval, several of them element -1 in the first one, and the expansions
 * below the mesh elements 2 to 5. */
static double *Port_mesh_table(int Port_n, double Port_first, double Port_step)
{
  double *Port_r = malloc(sizeof(double)*(Port_n + 4));
  Port_mesh(Port_r, Port_n + 4, Port_first - Port_step, Port_step);
  return Port_r + 1;
}

static double *Port_radial_table(int Port_n, int Port_seed, double Port_decay)
{
  double *Port_f = malloc(sizeof(double)*(Port_n + 4));
  Port_radial(Port_f, Port_n + 4, Port_seed, Port_decay);
  return Port_f + 1;
}

/* Functions [spe][L][Mul] on the mesh of each species. */
static double ****Port_radial_tables(int Port_species, const int *Port_points, int Port_l, int Port_mul,
                                     int Port_seed)
{
  double ****Port_f;
  int spe, L, Mul;
  PORT_ROWS(Port_f, Port_species, Port_l);
  for (spe=0; spe<Port_species; spe++)
    for (L=0; L<Port_l; L++) {
      Port_f[spe][L] = malloc(sizeof(double *)*Port_mul);
      for (Mul=0; Mul<Port_mul; Mul++)
        Port_f[spe][L][Mul] = Port_radial_table(Port_points[spe], Port_seed + 300*spe + 50*L + 20*Mul, 0.06);
    }
  return Port_f;
}

/* Every point of a mesh, two points in each interval, and points on both sides
 * of its ends. The first one is Port_below. */
#define PORT_SAMPLES(Port_n) (3*(Port_n) + 3)

static int Port_samples(double *Port_x, const double *Port_xv, int Port_n, double Port_below)
{
  int Port_k, Port_count = 0;
  Port_x[Port_count++] = Port_below;
  Port_x[Port_count++] = 0.5*(Port_below + Port_xv[0]);
  Port_x[Port_count++] = nextafter(Port_xv[0], Port_below);
  for (Port_k=0; Port_k<Port_n; Port_k++) {
    Port_x[Port_count++] = Port_xv[Port_k];
    if (Port_k == Port_n-1) break;
    Port_x[Port_count++] = 0.7*Port_xv[Port_k] + 0.3*Port_xv[Port_k+1];
    Port_x[Port_count++] = 0.2*Port_xv[Port_k] + 0.8*Port_xv[Port_k+1];
  }
  Port_x[Port_count++] = nextafter(Port_xv[Port_n-1], INFINITY);
  Port_x[Port_count++] = Port_xv[Port_n-1] + 1.0;
  return Port_count;
}

/* ---- XC_Ceperly_Alder.c, XC_CA_LSDA.c ------------------------------------ */

/* The neighboring densities between which rs falls below 1, where the
 * correlation changes its form. */
static void Port_unit_radius(double *Port_low, double *Port_high)
{
  *Port_low = 0.2; *Port_high = 0.3;
  while (nextafter(*Port_low, 1.0) < *Port_high) {
    double den = 0.5*(*Port_low + *Port_high);
    if (1.0 <= 0.6203504908994*pow(den, -0.3333333333333333333)) *Port_low = den;
    else *Port_high = den;
  }
}

/* XC_Ceperly_Alder has the values 0 to 3 of P_switch and returns an indeterminate
 * value for any other. XC_CA_LSDA has 0 to 2 and leaves its results untouched. */
static void Port_case_xc_lda(void)
{
  int Port_k, SCF_iter, P_switch;
  double Port_low, Port_high;
  Port_unit_radius(&Port_low, &Port_high);
  double Port_dens[] = {
    -1.0, 0.0, 1.0e-15, nextafter(1.0e-15, 1.0), 1.0e-14, 1.0e-12, 1.0e-8, 1.0e-5, 1.0e-3, 0.01, 0.05, 0.1,
    0.2, Port_low, Port_high, 0.3, 0.5, 1.0, 3.7, 10.0, 123.4, 1.0e+4, 1.0e+8
  };
  double Port_spins[][2] = {
    /* a total below, at and above 1e-15 */
    {0.0, 0.0}, {4.0e-16, 4.0e-16}, {-0.5, 0.1}, {1.0e-15, 0.0}, {0.0, 1.0e-15}, {6.0e-16, 6.0e-16},
    /* rs above, around and below 1 */
    {1.0e-9, 3.0e-9}, {2.0e-3, 1.0e-3}, {0.05, 0.02}, {0.02, 0.05}, {0.5*Port_low, 0.5*Port_low},
    {0.5*Port_high, 0.5*Port_high}, {0.7, 0.3}, {0.3, 0.7}, {12.5, 3.5}, {250.0, 750.0},
    /* a full polarization, and one beyond it */
    {1.0, 0.0}, {0.0, 1.0}, {0.01, 0.0}, {0.0, 0.01}, {0.3, -0.1}, {-0.1, 0.3}
  };
  for (Port_k=0; Port_k<PORT_RUNS(Port_dens); Port_k++)
    for (P_switch=0; P_switch<4; P_switch++)
      printf("XC_Ceperly_Alder(%a,%d) = %a\n", Port_dens[Port_k], P_switch,
             XC_Ceperly_Alder(Port_dens[Port_k], P_switch));
  for (dc_Type=1; dc_Type<=4; dc_Type++)
    for (SCF_iter=1; SCF_iter<=2; SCF_iter++)
      for (Port_k=0; Port_k<PORT_RUNS(Port_spins); Port_k++)
        for (P_switch=0; P_switch<4; P_switch++) {
          double den0 = Port_spins[Port_k][0], den1 = Port_spins[Port_k][1];
          double XC[2], X[2], C[2];
          Port_fill(XC, 2); Port_fill(X, 2); Port_fill(C, 2);
          XC_CA_LSDA(SCF_iter, den0, den1, XC, X, C, P_switch);
          printf("XC_CA_LSDA(%d,%a,%a,%d) dc_Type %d: %a %a %a %a %a %a\n", SCF_iter, den0, den1, P_switch,
                 dc_Type, XC[0], XC[1], X[0], X[1], C[0], C[1]);
        }
}

/* ---- XC_EX.c, XC_PW92C.c, XC_PBE.c --------------------------------------- */

static void Port_exchange(int NSP, double DS0, double Port_up, double Port_down)
{
  double DS[2] = {Port_up, Port_down}, EX[2], VX[2];
  Port_fill(EX, 2); Port_fill(VX, 2);
  XC_EX(NSP, DS0, DS, EX, VX);
  printf("XC_EX(%d,%a,%a,%a) EX %a %a VX %a %a DS %a %a\n", NSP, DS0, Port_up, Port_down, EX[0], EX[1],
         VX[0], VX[1], DS[0], DS[1]);
}

static void Port_case_xc_pbe(void)
{
  const double Port_total[] = {-1.0, 0.0, 1.0e-14, nextafter(1.0e-14, 1.0), 1.0e-10, 1.0e-3, 0.2, 1.0, 30.0};
  /* With two spins XC_EX sets its copies of the densities up to a sum of 1e-14
   * only, and reads them for any sum. */
  static const double Port_small[][2] = {{0.0, 0.0}, {5.0e-15, 5.0e-15}, {-0.5, 0.2}, {2.0e-15, 1.0e-15}};
  static const double Port_spins[][2] = {
    /* a total up to 1e-14, and just above it */
    {0.0, 0.0}, {5.0e-15, 5.0e-15}, {-1.0, 0.25}, {2.0e-14, 0.0},
    {1.0e-9, 2.0e-9}, {1.0e-3, 2.0e-3}, {0.06, 0.04}, {0.1, 0.1}, {0.3, 0.1}, {0.1, 0.3}, {3.0, 5.0},
    {700.0, 200.0},
    /* a polarization near and beyond the bounds of zeta */
    {1.0, 0.0}, {0.0, 1.0}, {0.995, 0.005}, {0.001, 0.5}, {0.4, -0.1}, {-0.1, 0.4}
  };
  static const double Port_gradients[][3][2] = {
    {{0.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}},
    {{1.0e-9, 0.0}, {0.0, -3.0e-9}, {2.0e-9, 1.0e-9}},
    {{0.1, -0.05}, {0.03, 0.2}, {-0.07, 0.01}},
    {{5.0, 3.0}, {-2.0, 4.0}, {1.0, -6.0}},
    {{0.25, -0.25}, {-0.125, 0.125}, {0.5, -0.5}}
  };
  int Port_k, Port_g, SCF_iter;
  for (Port_k=0; Port_k<PORT_RUNS(Port_total); Port_k++) Port_exchange(1, Port_total[Port_k], 0.3, 0.4);
  for (Port_k=0; Port_k<PORT_RUNS(Port_small); Port_k++)
    Port_exchange(2, 0.7, Port_small[Port_k][0], Port_small[Port_k][1]);
  for (dc_Type=1; dc_Type<=4; dc_Type++)
    for (SCF_iter=1; SCF_iter<=2; SCF_iter++)
      for (Port_k=0; Port_k<PORT_RUNS(Port_spins); Port_k++) {
        double dens[2] = {Port_spins[Port_k][0], Port_spins[Port_k][1]}, Ec[2], Vc[2];
        Port_fill(Ec, 2); Port_fill(Vc, 2);
        XC_PW92C(SCF_iter, dens, Ec, Vc);
        printf("XC_PW92C(%d,%a,%a) dc_Type %d: %a %a %a %a dens %a %a\n", SCF_iter, Port_spins[Port_k][0],
               Port_spins[Port_k][1], dc_Type, Ec[0], Ec[1], Vc[0], Vc[1], dens[0], dens[1]);
        for (Port_g=0; Port_g<PORT_RUNS(Port_gradients); Port_g++) {
          double GDENS[3][2], Exc[2], DEXDD[2], DECDD[2], DEXDGD[3][2], DECDGD[3][2];
          dens[0] = Port_spins[Port_k][0]; dens[1] = Port_spins[Port_k][1];
          memcpy(GDENS, Port_gradients[Port_g], sizeof(GDENS));
          Port_fill(Exc, 2); Port_fill(DEXDD, 2); Port_fill(DECDD, 2);
          Port_fill((double *)DEXDGD, 6); Port_fill((double *)DECDGD, 6);
          XC_PBE(SCF_iter, dens, GDENS, Exc, DEXDD, DECDD, DEXDGD, DECDGD);
          printf("XC_PBE(%d,%a,%a,gradient %d) dc_Type %d\n", SCF_iter, Port_spins[Port_k][0],
                 Port_spins[Port_k][1], Port_g, dc_Type);
          Port_d(" dens", dens, 2); Port_d(" GDENS", (double *)GDENS, 6); Port_d(" Exc", Exc, 2);
          Port_d(" DEXDD", DEXDD, 2); Port_d(" DECDD", DECDD, 2);
          Port_d(" DEXDGD", (double *)DEXDGD, 6); Port_d(" DECDGD", (double *)DECDGD, 6);
        }
      }
}

/* ---- VNAF.c, Dr_VNAF.c, Nonlocal_RadialF.c, PhiF.c, RadialF.c, RF_BesselF.c ---- */

static void Port_case_radial_tables(void)
{
  static int Port_points[3] = {3, 12, 40};
  static const double Port_step[3] = {0.5, 0.4, 0.15};
  /* The cutoff of VNAF beyond, inside and at the end of the mesh. */
  static const double Port_cutoff[3] = {2.0, 0.6, 1.0};
  /* Nonlocal_RadialF extrapolates below the mesh where the entry l+1 is 0. */
  static int Port_lists[3][4] = {{5, 0, 1, 2}, {5, 2, 0, 1}, {5, 1, 3, 0}};
  double Port_r[PORT_SAMPLES(40) + 2], ****Port_projectors;
  int spe, l, so, L, Mul, GL, Port_k, Port_n;
  Spe_Num_Mesh_VPS = Spe_Num_Mesh_PAO = Port_points;
  Spe_Atom_Cut1 = malloc(sizeof(double)*3);
  Spe_VPS_List = malloc(sizeof(int *)*3);
  Spe_VPS_RV = malloc(sizeof(double *)*3);
  Spe_Vna = malloc(sizeof(double *)*3);
  Spe_PAO_RV = malloc(sizeof(double *)*3);
  PORT_ROWS(Spe_VNL, 2, 3);
  Port_projectors = Port_radial_tables(3, Port_points, 2, 3, 2000);
  Spe_PAO_RWF = Port_radial_tables(3, Port_points, 3, 2, 3000);
  Spe_RF_Bessel = Port_radial_tables(3, Port_points, 3, 2, 4000);
  for (spe=0; spe<3; spe++) {
    Spe_VPS_RV[spe] = Port_mesh_table(Port_points[spe], -4.0 + 0.2*spe, Port_step[spe]);
    Spe_PAO_RV[spe] = Port_mesh_table(Port_points[spe], -3.0 - 0.2*spe, 0.9*Port_step[spe]);
    Spe_Vna[spe] = Port_radial_table(Port_points[spe], 100*spe, 0.05);
    Spe_Atom_Cut1[spe] = Port_cutoff[spe]*Spe_VPS_RV[spe][Port_points[spe]-1];
    Spe_VPS_List[spe] = Port_lists[spe];
    for (so=0; so<2; so++) Spe_VNL[so][spe] = Port_projectors[spe][so];
  }
  for (spe=0; spe<3; spe++) {
    int Grid_Num = Port_points[spe];
    Port_n = Port_samples(Port_r, Spe_VPS_RV[spe], Grid_Num, 0.0);
    Port_r[Port_n++] = Spe_Atom_Cut1[spe];
    Port_r[Port_n++] = nextafter(Spe_Atom_Cut1[spe], INFINITY);
    for (Port_k=0; Port_k<Port_n; Port_k++) {
      double R = Port_r[Port_k];
      printf("VNAF(%d,%a) = %a\n", spe, R, VNAF(spe, R));
      printf("Dr_VNAF(%d,%a) = %a\n", spe, R, Dr_VNAF(spe, R));
      for (l=0; l<3; l++)
        for (so=0; so<2; so++)
          printf("Nonlocal_RadialF(%d,%d,%d,%a) = %a\n", spe, l, so, R, Nonlocal_RadialF(spe, l, so, R));
    }
    Port_n = Port_samples(Port_r, Spe_PAO_RV[spe], Grid_Num, 0.0);
    for (Port_k=0; Port_k<Port_n; Port_k++) {
      double R = Port_r[Port_k];
      printf("PhiF(%a,%d) = %a\n", R, Grid_Num, PhiF(R, Spe_Vna[spe], Spe_PAO_RV[spe], Grid_Num));
      for (L=0; L<3; L++)
        for (Mul=0; Mul<2; Mul++)
          printf("RadialF(%d,%d,%d,%a) = %a\n", spe, L, Mul, R, RadialF(spe, L, Mul, R));
    }
    Ngrid_NormK = Grid_Num;
    NormK = Port_mesh_table(Grid_Num, -2.0, 0.8*Port_step[spe]);
    Port_n = Port_samples(Port_r, NormK, Grid_Num, 0.0);
    for (Port_k=0; Port_k<Port_n; Port_k++) {
      double R = Port_r[Port_k];
      for (GL=0; GL<3; GL++)
        for (Mul=0; Mul<2; Mul++)
          printf("RF_BesselF(%d,%d,%d,%a) = %a\n", spe, GL, Mul, R, RF_BesselF(spe, GL, Mul, R));
    }
  }
}

/* ---- Dr_KumoF.c, VH_AtomF.c, Dr_VH_AtomF.c ------------------------------- */

/* The routines take x and r = exp(x) as separate arguments. The other values of
 * r reach the arms that a consistent pair does not. VH_AtomF compares r with
 * its argument rv, Dr_VH_AtomF with the mesh of the species. */
static void Port_case_uniform_mesh(void)
{
  static const int Port_points[2] = {9, 40};
  static const double Port_first[2] = {-2.0, -3.1}, Port_step[2] = {0.125, 0.17};
  static double Port_charge[2] = {4.0, 13.0}, Port_bound[2], *Port_bounds[2] = {Port_bound, Port_bound + 1};
  double xv[40], Port_x[PORT_SAMPLES(40)];
  int spe, Port_k, Port_j, Port_n;
  Spe_Core_Charge = Port_charge;
  Spe_VPS_RV = Port_bounds;
  for (spe=0; spe<2; spe++) {
    int N = Port_points[spe];
    double *rv = Port_mesh_table(N, Port_first[spe], Port_step[spe]);
    double *yv = Port_radial_table(N, 40 + 100*spe, 0.07);
    for (Port_k=0; Port_k<N; Port_k++) xv[Port_k] = Port_first[spe] + Port_step[spe]*Port_k;
    Port_bound[spe] = 1.3*rv[0];
    Port_n = Port_samples(Port_x, xv, N, xv[0] - 1.0);
    for (Port_k=0; Port_k<Port_n; Port_k++) {
      double x = Port_x[Port_k];
      double Port_r[] = {
        exp(x), 1.7, rv[0], nextafter(rv[0], 0.0), Port_bound[spe], nextafter(Port_bound[spe], 0.0)
      };
      for (Port_j=0; Port_j<PORT_RUNS(Port_r); Port_j++) {
        double r = Port_r[Port_j];
        printf("Dr_KumoF(%d,%a,%a) = %a\n", N, x, r, Dr_KumoF(N, x, r, xv, rv, yv));
        printf("VH_AtomF(%d,%d,%a,%a) = %a\n", spe, N, x, r, VH_AtomF(spe, N, x, r, xv, rv, yv));
        printf("Dr_VH_AtomF(%d,%d,%a,%a) = %a\n", spe, N, x, r, Dr_VH_AtomF(spe, N, x, r, xv, rv, yv));
      }
    }
  }
}

/* ---- dampingF.c, deri_dampingF.c ----------------------------------------- */

static void Port_case_damping(void)
{
  static const double Port_rcut[] = {5.0, 1.0, 0.5, 0.0, -2.0, 12.25};
  int Port_c, Port_k;
  for (Port_c=0; Port_c<PORT_RUNS(Port_rcut); Port_c++) {
    double rcut = Port_rcut[Port_c], Port_inner = rcut - 1.0;
    double Port_r[] = {
      -INFINITY, rcut - 3.0, nextafter(Port_inner, -INFINITY), Port_inner, nextafter(Port_inner, INFINITY),
      rcut - 0.85, rcut - 0.6, rcut - 0.5, rcut - 0.35, rcut - 0.1, nextafter(rcut, -INFINITY), rcut,
      nextafter(rcut, INFINITY), rcut + 2.0, INFINITY
    };
    for (Port_k=0; Port_k<PORT_RUNS(Port_r); Port_k++) {
      double r = Port_r[Port_k];
      printf("dampingF(%a,%a) = %a\n", rcut, r, dampingF(rcut, r));
      printf("deri_dampingF(%a,%a) = %a\n", rcut, r, deri_dampingF(rcut, r));
    }
  }
}

/* ---- xyz2spherical.c ----------------------------------------------------- */

static void Port_spherical(double x, double y, double z, double xo, double yo, double zo)
{
  double S_coordinate[4];
  Port_fill(S_coordinate, 4);
  xyz2spherical(x, y, z, xo, yo, zo, S_coordinate);
  printf("xyz2spherical(%a,%a,%a,%a,%a,%a)", x, y, z, xo, yo, zo);
  Port_d("", S_coordinate, 4);
}

static void Port_case_spherical_coordinates(void)
{
  static const double Port_dx[] = {-1.25, -0.0, 0.0, 0.75}, Port_dy[] = {-0.9, 0.0, 1.1};
  static const double Port_dz[] = {-1.5, 0.0, 0.4};
  /* Closer than 10e-15 to the origin or to the z axis the angles are constants. */
  const double Port_near = nextafter(10e-15, 0.0);
  const double Port_points[][3] = {
    {10e-15, 0.0, 0.0}, {-10e-15, 0.0, 0.0}, {0.0, 10e-15, 0.0}, {0.0, -10e-15, 0.0}, {0.0, 0.0, 10e-15},
    {0.0, 0.0, -10e-15}, {Port_near, 0.0, 0.0}, {0.0, -Port_near, 0.0}, {0.0, 0.0, Port_near},
    {3e-15, -4e-15, 5e-15}, {10e-15, 0.0, 1.0}, {-10e-15, 0.0, -1.0}, {Port_near, 0.0, 1.0},
    {0.0, -Port_near, -2.0}, {6e-15, 7e-15, 2e-14}, {-8e-15, 9e-15, -2e-14}, {1e-9, -1e-9, 1.0},
    {1.0, 1e-9, -1e-9}, {-1e+150, 2e+150, 3e+150}, {3e-160, -4e-160, 5.0}
  };
  int Port_i1, Port_i2, Port_i3, Port_k;
  for (Port_i1=0; Port_i1<PORT_RUNS(Port_dx); Port_i1++)
    for (Port_i2=0; Port_i2<PORT_RUNS(Port_dy); Port_i2++)
      for (Port_i3=0; Port_i3<PORT_RUNS(Port_dz); Port_i3++) {
        double x = Port_dx[Port_i1], y = Port_dy[Port_i2], z = Port_dz[Port_i3];
        Port_spherical(x, y, z, 0.0, 0.0, 0.0);
        Port_spherical(x + 0.25, y - 0.5, z + 3.0, 0.25, -0.5, 3.0);
        Port_spherical(x, y, z, -0.6, 0.7, 0.8);
      }
  for (Port_k=0; Port_k<PORT_RUNS(Port_points); Port_k++)
    Port_spherical(Port_points[Port_k][0], Port_points[Port_k][1], Port_points[Port_k][2], 0.0, 0.0, 0.0);
}

/* ---- Spherical_Bessel.c -------------------------------------------------- */

/* At x = 0 the last derivative reads element lmax+1 of sb, which the routine sets
 * for a positive x only. */
static void Port_spherical_bessel(double x, int lmax)
{
  double sb[33], dsb[33];
  Port_fill(sb, 33); Port_fill(dsb, 33);
  Spherical_Bessel(x, lmax, sb, dsb);
  printf("Spherical_Bessel(%a,%d)\n", x, lmax);
  Port_d(" sb", sb, 33); Port_d(" dsb", dsb, 33);
}

static void Port_case_spherical_bessel(void)
{
  /* Both recurrences rescale for the smallest x. The normalization takes the
   * larger one of the functions of order 0 and 1. */
  static const double Port_x[] = {
    0.0, -0.0, 1e-30, 1e-20, 1e-12, 1e-6, 1e-3, 0.1, 0.5, 1.0, 2.0, PI, 4.493409457909064, 5.0, 7.5, 10.0,
    20.0, 33.3, 50.0, 100.0
  };
  static const int Port_lmax[] = {0, 1, 2, 5, 8, 12, 20, 29};
  int Port_k, Port_l;
  for (Port_k=0; Port_k<PORT_RUNS(Port_x); Port_k++)
    for (Port_l=0; Port_l<PORT_RUNS(Port_lmax); Port_l++)
      Port_spherical_bessel(Port_x[Port_k], Port_lmax[Port_l]);
}

static void Port_case_spherical_bessel_negative(void)
{
  Port_ends = 1;
  Port_spherical_bessel(-1.0e-3, 3);
}

static void Port_case_spherical_bessel_order(void)
{
  Port_ends = 1;
  Port_spherical_bessel(1.0, 30);
}

/* ---- Gaunt.c ------------------------------------------------------------- */

static void Port_gaunt(int l, int m, int l1, int m1, int l2, int m2)
{
  printf("Gaunt(%d,%d,%d,%d,%d,%d) = %a\n", l, m, l1, m1, l2, m2, Gaunt(l, m, l1, m1, l2, m2));
}

static void Port_case_gaunt(void)
{
  static const int Port_more[][6] = {
    /* m unlike m1+m2 */
    {2, 1, 1, 1, 1, 1}, {2, 0, 1, 1, 1, 1}, {3, -1, 2, 0, 1, 0}, {1, 1, 2, -1, 1, 0},
    /* a projection beyond its l */
    {2, 3, 2, 3, 2, 0}, {2, -3, 2, -3, 2, 0}, {1, 0, 1, 2, 1, -2}, {1, 0, 1, -2, 1, 2}, {2, 2, 2, -1, 2, 3},
    /* l+l1+l2 up to 38, the last sum within the table of factorials */
    {12, 0, 13, 0, 13, 0}, {12, 3, 13, -4, 13, 7}, {19, 5, 19, 5, 0, 0}, {10, -10, 10, 8, 18, -18},
    {9, 2, 8, 1, 10, 1}
  };
  /* Gaunt passes integers only. s3j also has the values of half-integral
   * momenta, and it is 0 for j1+m1, j2+m2, j3+m3, j1-m1, j2-m2 or j3-m3 that is
   * no integer. */
  static const double Port_halves[][6] = {
    {0.5, 0.5, 1.0, 0.5, -0.5, 0.0}, {0.5, 0.5, 1.0, 0.5, 0.5, -1.0}, {1.5, 0.5, 1.0, 0.5, 0.5, -1.0},
    {1.5, 2.5, 3.0, -0.5, 1.5, -1.0}, {0.5, 1.0, 1.5, 0.5, -1.0, 0.5}, {2.5, 2.5, 5.0, 2.5, -1.5, -1.0},
    {0.5, 1.0, 1.0, 0.0, 0.0, 0.0}, {1.0, 0.5, 1.0, 0.0, 0.0, 0.0}, {1.0, 1.0, 0.5, 0.0, 0.0, 0.0},
    {0.25, 1.0, 1.0, 0.75, 0.0, 0.0}, {1.0, 0.25, 1.0, 0.0, 0.75, 0.0}, {1.0, 1.0, 0.25, 0.0, 0.0, 0.75}
  };
  int l, l1, l2, m1, m2, Port_k;
  /* The last l of each pair is outside of its triangle. */
  for (l1=0; l1<=3; l1++)
    for (l2=0; l2<=3; l2++)
      for (l=0; l<=l1+l2+1; l++)
        for (m1=-l1; m1<=l1; m1++)
          for (m2=-l2; m2<=l2; m2++) Port_gaunt(l, m1 + m2, l1, m1, l2, m2);
  for (Port_k=0; Port_k<PORT_RUNS(Port_more); Port_k++)
    Port_gaunt(Port_more[Port_k][0], Port_more[Port_k][1], Port_more[Port_k][2], Port_more[Port_k][3],
               Port_more[Port_k][4], Port_more[Port_k][5]);
  for (Port_k=0; Port_k<PORT_RUNS(Port_halves); Port_k++) {
    const double *Port_j = Port_halves[Port_k];
    Port_d("s3j of", Port_j, 6);
    printf(" %a\n", Port_Gaunt_s3j(Port_j[0], Port_j[1], Port_j[2], Port_j[3], Port_j[4], Port_j[5]));
  }
}

/* ---- Make_FracCoord.c ---------------------------------------------------- */

static void Port_fractional(const char *Port_folder, const char *Port_file)
{
  int k;
  strcpy(filepath, Port_folder);
  strcpy(filename, Port_file);
  for (k=0; k<=atomnum; k++) Port_fill(Cell_Gxyz[k], 4);
  Make_FracCoord(filename);
  printf("Make_FracCoord %s%s\n", filepath, filename);
  for (k=0; k<=atomnum; k++) Port_d(" Cell_Gxyz", Cell_Gxyz[k], 4);
}

static void Port_case_fractional_coordinates(void)
{
  /* Coordinates in units of the cell: inside of it, on its faces, on both sides
   * of the tolerance -1e-13, and one or more cells away. */
  static double Port_atoms[][4] = {
    {0.0, 0.0, 0.0, 0.0}, {0.0, 1.0, -1.0e-14, 0.0}, {0.0, 2.5, -0.3, 0.75}, {0.0, -2.6, 1.0e-3, -1.0},
    {0.0, 2.0, -1.0e-12, 0.5}, {0.0, 17.125, -40.0625, 1.0000000001}
  };
  static char *Port_names[] = {"C", "Si1", "Mn12", "Lu_CA19"};
  static int Port_species[] = {0, 2, 0, 1, 3, 1};
  int i, j;
  atomnum = PORT_RUNS(Port_atoms) - 1;
  WhatSpecies = Port_species;
  SpeName = Port_names;
  PORT_ROWS(Cell_Gxyz, atomnum+1, 4);
  Gxyz = malloc(sizeof(double *)*(atomnum+1));
  for (i=0; i<=atomnum; i++) Gxyz[i] = Port_atoms[i];
  for (i=0; i<4; i++)
    for (j=0; j<4; j++) rtv[i][j] = i==j ? 2.0*PI : 0.0;
  Port_fractional("./", "cubic");
  for (i=0; i<4; i++)
    for (j=0; j<4; j++) rtv[i][j] = 3.0*Port_value(10*i + j);
  Port_fractional("", "general");
  /* The file cannot be opened: nothing is calculated. */
  Port_fractional("missing/", "general");
}

/* ---- Cutoff.c ------------------------------------------------------------ */

/* The unit of the printed cell is 0, 1 or, without any output, another one. */
static void Port_case_cell_cutoff(void)
{
  static const double Port_lengths[][3] = {{15.0, 16.0, 17.0}, {3.7, 40.25, 9.1}, {120.0, 1.5, 33.0}};
  static const double Port_cutoffs[] = {10.0, 150.1, 1024.5};
  /* Numbers with other prime factors, and a divisor that is 0, that does not
   * divide the number, or that has another prime factor itself. */
  static const int Port_numbers[][2] = {
    {1, 1}, {2, 1}, {210, 1}, {1024, 1}, {11, 1}, {26, 1}, {8, 0}, {8, 3}, {22, 11}, {8, 2}, {12, 4}, {26, 2},
    {630, 6}, {7, 7}
  };
  int Port_k, Port_j, Port_first, i;
  for (unitvector_unit=0; unitvector_unit<=2; unitvector_unit++)
    for (Port_k=0; Port_k<PORT_RUNS(Port_lengths); Port_k++)
      for (Port_j=0; Port_j<PORT_RUNS(Port_cutoffs); Port_j++)
        for (Port_first=0; Port_first<3; Port_first++) {
          /* Each axis of the cell along one of x, y and z. */
          double Port_cell[4][4] = {{0.0}};
          for (i=1; i<=3; i++) Port_cell[i][1 + (i+Port_first)%3] = Port_lengths[Port_k][i-1];
          printf("Determine_Cell_from_ECutoff(%a) unitvector_unit %d\n", Port_cutoffs[Port_j], unitvector_unit);
          Determine_Cell_from_ECutoff(Port_cell, Port_cutoffs[Port_j]);
          Port_d(" tv", Port_cell[0], 16);
        }
  for (Port_k=0; Port_k<PORT_RUNS(Port_numbers); Port_k++) {
    int num0 = Port_numbers[Port_k][0], must = Port_numbers[Port_k][1], Port_powers[4] = {-1, -1, -1, -1};
    int Port_answer = Port_Cutoff_factorize(num0, NfundamentalNum, fundamentalNum, Port_powers, must);
    printf("factorize(%d,%d) = %d", num0, must, Port_answer);
    Port_i("", Port_powers, 4);
  }
}

static void Port_case_cell_cutoff_invalid(void)
{
  double Port_cell[4][4] = {{0.0}, {0.0, 5.0, 0.0, 0.0}, {0.0, 2.5, 5.0, 0.0}, {0.0, 0.0, 0.0, 5.0}};
  Port_ends = 1;
  Determine_Cell_from_ECutoff(Port_cell, 100.0);
}

/* ---- Fuzzy_Weight.c ------------------------------------------------------ */

/* Three atoms in a row and two cells. At the place of atom 3 no weight of atom 1
 * and its neighbor is above zero. */
static int Port_fuzzy_geometry(void)
{
  static double Port_atoms[][4] = {{0.0}, {0.0, 0.0, 0.0, 0.0}, {0.0, 2.0, 0.0, 0.0}, {0.0, 4.0, 0.0, 0.0}};
  static double Port_cells[][4] = {{0.0}, {0.0, 0.0, 6.0, 0.0}};
  static int Port_neighbors[][4] = {{0}, {1, 2}, {2, 1, 3, 2}, {3, 2}};
  static int Port_in_cell[][4] = {{0}, {0}, {0, 0, 0, 1}, {0}};
  static int Port_number[] = {0, 1, 3, 1};
  int Rn, i;
  atomnum = PORT_RUNS(Port_atoms) - 1;
  FNAN = Port_number;
  List_YOUSO[8] = 4;
  Gxyz = malloc(sizeof(double *)*(atomnum+1));
  natn = malloc(sizeof(int *)*(atomnum+1));
  ncn = malloc(sizeof(int *)*(atomnum+1));
  for (i=0; i<=atomnum; i++) {
    Gxyz[i] = Port_atoms[i]; natn[i] = Port_neighbors[i]; ncn[i] = Port_in_cell[i];
  }
  atv = malloc(sizeof(double *)*PORT_RUNS(Port_cells));
  for (Rn=0; Rn<PORT_RUNS(Port_cells); Rn++) atv[Rn] = Port_cells[Rn];
  return PORT_RUNS(Port_cells);
}

static void Port_case_fuzzy_weight(void)
{
  static const double Port_points[][3] = {
    {0.0, 0.0, 0.0}, {2.0, 0.0, 0.0}, {4.0, 0.0, 0.0}, {-1.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.7, 0.4, -0.2},
    {1.9, -2.5, 0.1}, {3.3, 0.4, 1.5}, {6.5, 0.0, 0.0}, {4.0, 6.0, 0.0}, {2.0, 6.0, 0.0}, {0.3, 5.0, 2.0}
  };
  int ct_AN, Rn, i;
  int cell_count = Port_fuzzy_geometry();
  for (ct_AN=1; ct_AN<=atomnum; ct_AN++)
    for (Rn=0; Rn<cell_count; Rn++)
      for (i=0; i<PORT_RUNS(Port_points); i++) {
        double x = Port_points[i][0], y = Port_points[i][1], z = Port_points[i][2];
        printf("Fuzzy_Weight(%d,%d,%a,%a,%a) = %a\n", ct_AN, Rn, x, y, z, Fuzzy_Weight(ct_AN, ct_AN, Rn, x, y, z));
      }
}

/* The same atoms as in the weight test with two grid points per atom.
 * A rank can have no atoms. Only the owner contributes to each broadcast. */
void Port_voronoi(int me, int size)
{
  int owner[4]={0}, local[4]={0}, species[4]={0};
  int count=2, cells[2]={0,0}, point[4][2];
  int *counts[4], *sites[4], *images[4];
  double density[4][6], *components[4];
  Port_fuzzy_geometry();
  PORT_REQUIRE(atomnum==3);
  Matomnum = 0;
  for (int g=1; g<=atomnum; g++) {
    owner[g] = (g-1)%size;
    if (owner[g]!=me) continue;
    int i = ++Matomnum;
    local[i] = g;
    counts[i] = &count;
    sites[i] = point[i];
    images[i] = cells;
    for (int k=0; k<count; k++) point[i][k] = 2*(g-1)+k;
  }
  M2G=local; G2ID=owner; WhatSpecies=species;
  NumOLG=counts; GridListAtom=sites; CellListAtom=images; MGridListAtom=sites;
  Ngrid1=6; Ngrid2=Ngrid3=1;
  GridVol=0.25;
  Grid_Origin[1]=-0.25;
  gtv[1][1]=1.0;
  for (int s=0; s<4; s++) {
    components[s]=density[s];
    for (int k=0; k<6; k++) density[s][k]=(s==0 ? 16+k : s+k)/16.0;
  }
  Density_Grid=components;
  int modes[] = {0,1,3,3};
  for (int k=0; k<PORT_RUNS(modes); k++) {
    SpinP_switch=modes[k];
    sprintf(filename,"charge-%d-%d",MYID_MPI_COMM_WORLD,k);
    strcpy(filepath,k==3 ? "absent/" : "./");
    Voronoi_Charge();
  }
  free(Gxyz); free(natn); free(ncn); free(atv);
}

/* ---- Find_CGrids.c ------------------------------------------------------- */

static void Port_case_find_cgrids(void)
{
  int Port_n[3][7];
  int Port_a, Port_b, Port_c, Real_Position, i, j, k, Rn;
  Ngrid1 = 4; Ngrid2 = 3; Ngrid3 = 5;
  for (i=0; i<3; i++) {
    /* The ends of the cells -2 to 2 along each axis. */
    int N = i==0 ? Ngrid1 : i==1 ? Ngrid2 : Ngrid3;
    int Port_limits[7] = {-N-1, -N, -1, 0, N-1, N, 2*N};
    memcpy(Port_n[i], Port_limits, sizeof(Port_limits));
  }
  for (i=0; i<4; i++) {
    Grid_Origin[i] = Port_value(700 + i);
    for (j=0; j<4; j++) gtv[i][j] = Port_value(710 + 4*i + j);
  }
  for (CpyCell=1; CpyCell<=2; CpyCell++) {
    int Port_side = 2*CpyCell + 1, Port_cells = Port_side*Port_side*Port_side;
    PORT_ROWS(atv, Port_cells, 4);
    for (Rn=0; Rn<Port_cells; Rn++)
      for (j=0; j<4; j++) atv[Rn][j] = 10.0*Port_value(800 + 4*Rn + j);
    /* The numbers of the cells in an order that is not the one of the loops. */
    PORT_ROWS(ratv, Port_side, Port_side);
    for (i=0, Rn=3; i<Port_side; i++)
      for (j=0; j<Port_side; j++) {
        ratv[i][j] = malloc(sizeof(int)*Port_side);
        for (k=0; k<Port_side; k++, Rn=(Rn+7)%Port_cells) ratv[i][j][k] = Rn;
      }
    for (Port_a=0; Port_a<7; Port_a++)
      for (Port_b=0; Port_b<7; Port_b++)
        for (Port_c=0; Port_c<7; Port_c++)
          for (Real_Position=0; Real_Position<2; Real_Position++) {
            int n1 = Port_n[0][Port_a], n2 = Port_n[1][Port_b], n3 = Port_n[2][Port_c];
            int NOC[4] = {-7, -7, -7, -7};
            double Cxyz[4];
            Port_fill(Cxyz, 4);
            Find_CGrids(Real_Position, n1, n2, n3, Cxyz, NOC);
            printf("Find_CGrids(%d,%d,%d,%d) CpyCell %d\n", Real_Position, n1, n2, n3, CpyCell);
            Port_d(" Cxyz", Cxyz, 4); Port_i(" NOC", NOC, 4);
          }
  }
}

/* ---- Get_Orbitals.c, Get_dOrbitals.c, Get_Cnt_Orbitals.c, Get_Cnt_dOrbitals.c ---- */

/* Species 0 has every L up to 4, the largest one that the arrays of the
 * routines hold. Species 1 has a mesh of five points, whose last one is the
 * center of the expansion below the mesh. Species 2 has no function. The
 * functions of species 3 enter no contracted one. */
#define PORT_SPECIES 4
#define PORT_FUNCTIONS 34

static void Port_set_basis(void)
{
  static int Port_points[PORT_SPECIES] = {9, 5, 6, 7}, Port_max_l[PORT_SPECIES] = {4, 2, 1, 2};
  static int Port_basis[PORT_SPECIES][5] = {{2, 2, 2, 1, 1}, {1, 2, 1}, {0, 0}, {2, 1, 1}};
  static int Port_contracted[PORT_SPECIES][5] = {{2, 1, 2, 1, 1}, {1, 2, 1}, {0, 0}, {0, 0, 0}};
  /* Atoms 1 to 4: the species of each, and two orders in which Mc_AN counts them. */
  static int Port_species[] = {-1, 3, 0, 1, 2};
  static int Port_order[] = {-1, 2, 4, 1, 3}, Port_fixed_order[] = {-1, 3, 1, 4, 2};
  int spe, L, Mul0, M0, al, p, i, j, Mc_AN;
  List_YOUSO[24] = 2; List_YOUSO[25] = 4;
  Spe_Num_Mesh_PAO = Port_points;
  Spe_MaxL_Basis = Port_max_l;
  Spe_Num_Basis = malloc(sizeof(int *)*PORT_SPECIES);
  Spe_Num_CBasis = malloc(sizeof(int *)*PORT_SPECIES);
  Spe_PAO_RV = malloc(sizeof(double *)*PORT_SPECIES);
  Spe_PAO_RWF = Port_radial_tables(PORT_SPECIES, Port_points, 5, 2, 5000);
  PORT_ROWS(Spe_Specified_Num, PORT_SPECIES, PORT_FUNCTIONS);
  for (spe=0; spe<PORT_SPECIES; spe++) {
    Spe_Num_Basis[spe] = Port_basis[spe];
    Spe_Num_CBasis[spe] = Port_contracted[spe];
    Spe_PAO_RV[spe] = Port_mesh_table(Port_points[spe], -3.0 + 0.25*spe, 0.45);
    /* A contracted function takes one or all functions of its L, and the second
     * one of L = 0 none. */
    for (L=0, al=0; L<=Port_max_l[spe]; L++)
      for (Mul0=0; Mul0<Port_contracted[spe][L]; Mul0++)
        for (M0=0; M0<=2*L; M0++, al++)
          Spe_Specified_Num[spe][al] = L==0 && Mul0==1 ? 0 : 1 + al%Port_basis[spe][L];
  }
  WhatSpecies = Port_species;
  M2G = Port_order;
  F_M2G = Port_fixed_order;
  PORT_ROWS(CntCoes, PORT_SPECIES+1, PORT_FUNCTIONS);
  for (Mc_AN=0; Mc_AN<=PORT_SPECIES; Mc_AN++)
    for (al=0; al<PORT_FUNCTIONS; al++) {
      CntCoes[Mc_AN][al] = malloc(sizeof(double)*List_YOUSO[24]);
      for (p=0; p<List_YOUSO[24]; p++) CntCoes[Mc_AN][al][p] = Port_value(6000 + 100*Mc_AN + 2*al + p);
    }
  for (i=0; i<9; i++)
    for (j=0; j<9; j++) {
      Comp2Real[4][i][j].r = Port_value(7000 + 9*i + j);
      Comp2Real[4][i][j].i = Port_value(7100 + 9*i + j);
    }
}

/* Call a routine at points around an atom of species wan. On the axes the routine
 * finds exactly the sampled distance, the ends of the mesh included. Beyond the
 * mesh the routines leave the angular part unset and still multiply by it for
 * each of the Port_num functions: only a species without any goes there. */
static void Port_around(void (*Port_call)(int, double, double, double), int Port_argument, int wan,
                        int **Port_num)
{
  /* The origin, and points around 10e-14 and 10e-12, up to which the derivatives
   * of the angles are zero. Get_dOrbitals.c moves a point closer than 10e-14 by
   * this length along each axis, the second one to the opposite side. */
  static const double Port_points[][3] = {
    {0.0, 0.0, 0.0}, {-5e-14, -5e-14, -5e-14}, {2e-14, -3e-14, 1e-14}, {10e-14, 0.0, 0.0}, {0.0, 0.0, -2e-13},
    {10e-12, 0.0, 0.0}, {0.0, -3e-12, 4e-12}, {0.0, 1.5e-11, 0.0}, {0.1, 0.0, 0.0}, {0.0, 0.1, 0.0},
    {0.0, 0.0, -0.1}
  };
  static const double Port_directions[][3] = {
    {0.0, 0.0, 1.0}, {-1.0, 0.0, 0.0}, {0.0, -1.0, 0.0},
    {0.48, 0.64, -0.6}, {-0.36, 0.48, 0.8}, {-0.64, -0.6, -0.48}, {0.6, -0.48, 0.64}
  };
  const double *Port_rv = Spe_PAO_RV[wan];
  const double Port_end = Port_rv[Spe_Num_Mesh_PAO[wan]-1];
  double Port_r[PORT_SAMPLES(9)], Port_s[3];
  int Port_n = Port_samples(Port_r, Port_rv, Spe_Num_Mesh_PAO[wan], 0.0);
  int Port_functions = 0, Port_k, Port_a, L;
  for (L=0; L<=Spe_MaxL_Basis[wan]; L++) Port_functions += Port_num[wan][L];
  for (Port_k=0; Port_k<PORT_RUNS(Port_points); Port_k++)
    Port_call(Port_argument, Port_points[Port_k][0], Port_points[Port_k][1], Port_points[Port_k][2]);
  for (Port_k=1; Port_k<Port_n; Port_k++)
    for (Port_a=0; Port_a<PORT_RUNS(Port_directions); Port_a++) {
      double x = Port_r[Port_k]*Port_directions[Port_a][0];
      double y = Port_r[Port_k]*Port_directions[Port_a][1];
      double z = Port_r[Port_k]*Port_directions[Port_a][2];
      xyz2spherical(x, y, z, 0.0, 0.0, 0.0, Port_s);
      if (Port_functions == 0 || Port_s[0] <= Port_end) Port_call(Port_argument, x, y, z);
    }
}

static void Port_values(const char *Port_name, void (*Port_routine)(int, double, double, double, double *),
                        int Port_argument, double x, double y, double z)
{
  double Chi[PORT_FUNCTIONS+1];
  Port_fill(Chi, PORT_FUNCTIONS+1);
  Port_routine(Port_argument, x, y, z, Chi);
  printf("%s(%d,%a,%a,%a)", Port_name, Port_argument, x, y, z);
  Port_d("", Chi, PORT_FUNCTIONS+1);
}

static void Port_derivatives(const char *Port_name,
                             void (*Port_routine)(int, double, double, double, double **),
                             int Port_argument, double x, double y, double z)
{
  double Port_v[4][PORT_FUNCTIONS+1], *dChi[4];
  int i;
  for (i=0; i<4; i++) {
    dChi[i] = Port_v[i];
    Port_fill(dChi[i], PORT_FUNCTIONS+1);
  }
  printf("%s(%d,%a,%a,%a)\n", Port_name, Port_argument, x, y, z);
  Port_routine(Port_argument, x, y, z, dChi);
  for (i=0; i<4; i++) Port_d(" dChi", dChi[i], PORT_FUNCTIONS+1);
}

/* The work arrays of Get_dOrbitals_work, with the lengths that Get_dOrbitals_init
 * gives them. */
static struct WORK_DORBITAL Port_buffer;

static void Port_each_row(void (*Port_row)(double *Port_v, int Port_n))
{
  int i, Port_mul = List_YOUSO[24], Port_m = 2*(List_YOUSO[25]+1) + 1;
  for (i=0; i<=List_YOUSO[25]; i++) {
    Port_row(Port_buffer.RF[i], Port_mul);
    Port_row(Port_buffer.dRF[i], Port_mul);
    Port_row(Port_buffer.AF[i], Port_m);
    Port_row(Port_buffer.dAFQ[i], Port_m);
    Port_row(Port_buffer.dAFP[i], Port_m);
  }
}

static void Port_print_row(double *Port_v, int Port_n)
{
  Port_d(" buffer", Port_v, Port_n);
}

static void Port_with_buffer(int wan, double x, double y, double z, double **dChi)
{
  Port_each_row(Port_fill);
  Get_dOrbitals_work(wan, x, y, z, dChi, Port_buffer);
  Port_each_row(Port_print_row);
}

static void Port_at_orbitals(int wan, double x, double y, double z)
{
  Port_values("Get_Orbitals", Get_Orbitals, wan, x, y, z);
}

static void Port_at_orbital_derivatives(int wan, double x, double y, double z)
{
  Port_derivatives("Get_dOrbitals", Get_dOrbitals, wan, x, y, z);
  Port_derivatives("Get_dOrbitals_work", Port_with_buffer, wan, x, y, z);
  Port_derivatives("Get_dOrbitals2", Get_dOrbitals2, wan, x, y, z);
}

static void Port_at_contracted_orbitals(int Mc_AN, double x, double y, double z)
{
  Port_values("Get_Cnt_Orbitals", Get_Cnt_Orbitals, Mc_AN, x, y, z);
}

static void Port_at_contracted_derivatives(int Mc_AN, double x, double y, double z)
{
  Port_derivatives("Get_Cnt_dOrbitals", Get_Cnt_dOrbitals, Mc_AN, x, y, z);
  Port_derivatives("Get_Cnt_dOrbitals2", Get_Cnt_dOrbitals2, Mc_AN, x, y, z);
}

static void Port_case_orbitals(void)
{
  int wan;
  Port_set_basis();
  for (wan=0; wan<PORT_SPECIES; wan++) Port_around(Port_at_orbitals, wan, wan, Spe_Num_Basis);
}

static void Port_case_orbital_derivatives(void)
{
  int wan;
  Port_set_basis();
  Get_dOrbitals_init(&Port_buffer);
  for (wan=0; wan<PORT_SPECIES; wan++) Port_around(Port_at_orbital_derivatives, wan, wan, Spe_Num_Basis);
  Get_dOrbitals_free(Port_buffer);
}

/* Every atom, in the order in which the routine counts them. */
static void Port_on_atoms(void (*Port_call)(int, double, double, double), const int *Port_atoms)
{
  int Mc_AN;
  for (Mc_AN=1; Mc_AN<=PORT_SPECIES; Mc_AN++)
    Port_around(Port_call, Mc_AN, WhatSpecies[Port_atoms[Mc_AN]], Spe_Num_CBasis);
}

static void Port_case_contracted_orbitals(void)
{
  Port_set_basis();
  Port_on_atoms(Port_at_contracted_orbitals, F_M2G);
}

static void Port_case_contracted_derivatives(void)
{
  Port_set_basis();
  Port_on_atoms(Port_at_contracted_derivatives, M2G);
}

/* ---- QuickSort.c, Cluster_DFT_ON2.c -------------------------------------- */

static void Port_case_sort(void)
{
  long a[] = {12, -3, 0, 12, 7, -3, 4000000000, 1}, n = PORT_RUNS(a);
  double b[PORT_RUNS(a)][2];
  int i;
  Port_sort_cases();
  for (i=0; i<n; i++) { b[i][0] = i; b[i][1] = 0.25 - i; }
  Port_Cluster_DFT_ON2_qsort_complex(n, a, (double _Complex *)b);
  for (i=0; i<n; i++) printf("qsort_complex %ld %a %a\n", a[i], b[i][0], b[i][1]);
}

/* ---- the private inversions of the mixing units and others, LNO.c -------- */

/* Complex_Inverse of two units eliminates without pivoting. -1 for the last
 * index asks for zeros. */
static void Port_complex_inverse(const Port_inverse_run *Port_inverse_runs, int Port_runs)
{
  Port_case_inverse("DIIS_Mixing_Rhok.c Complex_Inverse", NULL, Port_DIIS_Mixing_Rhok_Complex_Inverse, &List_YOUSO[38], 0,
                    Port_inverse_runs, Port_runs);
  Port_case_inverse("Mixing_V.c Complex_Inverse", NULL, Port_Mixing_V_Complex_Inverse, &List_YOUSO[38], 0,
                    Port_inverse_runs, Port_runs);
}

static void Port_case_complex_inverse(void)
{
  Port_complex_inverse(Port_inverse_regular, PORT_RUNS(Port_inverse_regular));
  Port_complex_inverse(Port_inverse_near, PORT_RUNS(Port_inverse_near));
}

static void Port_case_complex_inverse_singular(void)
{
  Port_complex_inverse(Port_inverse_singular, PORT_RUNS(Port_inverse_singular));
}

/* Inverse is a private function of ten units. In five of them it eliminates
 * without pivoting, and -1 for the last index asks for zeros, which no caller
 * does. That of SetPara_DFT.c has no caller at all. The other five call
 * LAPACK or an eigensolver that requires a matrix with at least one row. */
static void Port_case_private_inverse(void)
{
  static const struct {
    const char *Port_unit;
    Port_inverse_real *Port_routine;
    int *Port_room, Port_less, Port_first;
  } Port_units[] = {
    {"ADIIS_Mixing_DM.c Inverse", Port_ADIIS_Mixing_DM_Inverse, &List_YOUSO[16], 0, 0},
    {"DIIS_Mixing_DM.c Inverse", Port_DIIS_Mixing_DM_Inverse, &List_YOUSO[16], 0, 0},
    {"GR_Pulay_DM.c Inverse", Port_GR_Pulay_DM_Inverse, &List_YOUSO[16], 0, 0},
    {"Opt_Contraction.c Inverse", Port_Opt_Contraction_Inverse, &orbitalOpt_History, 2, 0},
    {"SetPara_DFT.c Inverse", Port_SetPara_DFT_Inverse, NULL, 0, 0},
    {"DIIS_Mixing_Rhok.c Inverse", Port_DIIS_Mixing_Rhok_Inverse, &List_YOUSO[38], 0, 1},
    {"Mixing_V.c Inverse", Port_Mixing_V_Inverse, &List_YOUSO[38], 0, 1},
    {"Mixing_H.c Inverse", Port_Mixing_H_Inverse, &List_YOUSO[39], 0, 1},
    {"neb.c Inverse", Port_neb_Inverse, &List_YOUSO[39], 0, 1},
    {"RestartFileDFT.c Inverse", Port_RestartFileDFT_Inverse, &Extrapolated_Charge_History, 0, 1}
  };
  int Port_k;
  for (Port_k=0; Port_k<PORT_RUNS(Port_units); Port_k++) {
    /* RestartFileDFT fills only the one-based part of the matrix. The C eigensolver
     * also backs up row and column zero. Give both builds defined padding. */
    Port_clean_memory = Port_units[Port_k].Port_routine == Port_RestartFileDFT_Inverse;
    Port_real_inverses(Port_units[Port_k].Port_unit, Port_units[Port_k].Port_routine, Port_units[Port_k].Port_room,
                       Port_units[Port_k].Port_less, Port_units[Port_k].Port_first);
    Port_clean_memory = 0;
  }
}

static void Port_case_grid_inverse(void)
{
  Port_real_inverses("Set_XC_Grid.c Inverse", Inverse, NULL, 0, 1);
}

/* A matrix with a row of zeros is reported and has no inverse. */
static void Port_case_lno_inverse(void)
{
  static const struct { int n, Port_zero_row; } Port_calls[] = {{1, -1}, {2, -1}, {5, -1}, {24, -1}, {3, 1}, {1, 0}};
  int Port_k, i, j;
  for (Port_k=0; Port_k<PORT_RUNS(Port_calls); Port_k++) {
    int n = Port_calls[Port_k].n;
    double *A = malloc(sizeof(double)*n*n);
    for (i=0; i<n; i++)
      for (j=0; j<n; j++) A[j*n+i] = i==Port_calls[Port_k].Port_zero_row ? 0.0 : Port_value(29*i + j);
    printf("Calc_Inverse n=%d\n", n);
    Port_LNO_Calc_Inverse(n, A);
    Port_d(" A", A, n*n);
    free(A);
  }
  printf("myselect %ld %ld\n", (long)Port_LNO_myselect(1.5, -2.0), (long)Port_LNO_myselect(-0.5, 0.0));
}

/* ---- Poisson_ESM.c ------------------------------------------------------- */

/* sgn1=1 prints the transform along the first axis, 2 returns it, and another
 * value does neither. */
static void Port_case_esm_fft(void)
{
  static const int Port_grids[] = {1, 8, 15, 30};
  double ReF2[40], ImF2[40];
  int Port_k, sgn1, sgn2, i;
  List_YOUSO[17] = 30;
  for (i=0; i<4; i++) tv[1][i] = 10.0 + 2.5*i;
  for (ESM_direction=1; ESM_direction<=3; ESM_direction++)
    for (Port_k=0; Port_k<PORT_RUNS(Port_grids); Port_k++)
      for (sgn1=0; sgn1<=2; sgn1++)
        for (sgn2=-1; sgn2<=1; sgn2+=2) {
          Ngrid1 = Port_grids[Port_k];
          Port_radial(ReF2, 40, 8000, 0.01);
          Port_radial(ImF2, 40, 8100, 0.02);
          printf("One_dim_FFT(%d,%d) Ngrid1 %d ESM_direction %d\n", sgn1, sgn2, Ngrid1, ESM_direction);
          Port_Poisson_ESM_One_dim_FFT(stdout, sgn1, sgn2, 5, ReF2, ImF2, 0.75);
          Port_d(" ReF2", ReF2, 40);
          Port_d(" ImF2", ImF2, 40);
        }
}

/* ---- neb.c --------------------------------------------------------------- */

/* The norm of the gradients changes the step of iterations 5, 9, ...: it grows
 * after the third shorter one in a row and shrinks after a longer one. The force
 * bounds every step. */
static void Port_case_neb_descent(void)
{
  static const struct { int iter; double norm, Max_Force; } Port_steps[] = {
    {1, 2.0, 0.5}, {2, 1.9, 0.5}, {3, 1.8, 0.4}, {4, 1.7, 0.4}, {5, 1.6, 0.4}, {6, 1.5, 0.4}, {7, 1.4, 0.4},
    {8, 1.3, 0.4}, {9, 1.7, 0.4}, {10, 1.8, 0.4}, {13, 1.8, 0.4}, {17, 1.5, 0.4}, {18, 1.0, 100.0}, {19, 1.0, 1.0e-6}
  };
  double ***neb_atom_coordinates;
  int Port_k, p, j, k;
  NEB_Num_Images = 3;
  atomnum = 2;
  PORT_ROWS(neb_atom_coordinates, NEB_Num_Images+2, atomnum+1);
  for (p=0; p<NEB_Num_Images+2; p++)
    for (j=0; j<=atomnum; j++) {
      neb_atom_coordinates[p][j] = malloc(sizeof(double)*7);
      for (k=0; k<7; k++) neb_atom_coordinates[p][j][k] = Port_value(9000 + 50*p + 7*j + k);
    }
  Port_fill(Past_Norm, PORT_RUNS(Past_Norm));
  for (Port_k=0; Port_k<PORT_RUNS(Port_steps); Port_k++) {
    int iter = Port_steps[Port_k].iter;
    Port_neb_Steepest_Decent(iter, neb_atom_coordinates, Port_steps[Port_k].norm, Port_steps[Port_k].Max_Force);
    printf("Steepest_Decent iter %d SD_scaling %a\n", iter, SD_scaling);
    Port_d(" Past_Norm", Past_Norm, PORT_RUNS(Past_Norm));
    for (p=0; p<NEB_Num_Images+2; p++)
      for (j=0; j<=atomnum; j++) Port_d(" neb_atom_coordinates", neb_atom_coordinates[p][j], 7);
  }
}

/* ---- Runtest.c ----------------------------------------------------------- */

static void Port_case_stored_names(void)
{
  static char Port_names[][YOUSO10] = {
    "Methane.out", "C60.out", "Methane", "", "CG15c-Kry.out", "Methane.ou", "m", "C60.out"
  };
  int Port_k, Port_j;
  for (Port_k=0; Port_k<PORT_RUNS(Port_names); Port_k++)
    for (Port_j=0; Port_j<PORT_RUNS(Port_names); Port_j++) {
      int Port_order = stringcomp(Port_names[Port_k], Port_names[Port_j]);
      printf("stringcomp(%s,%s) %d\n", Port_names[Port_k], Port_names[Port_j], (Port_order>0) - (Port_order<0));
    }
  qsort(Port_names, PORT_RUNS(Port_names), sizeof(Port_names[0]), stringcomp);
  for (Port_k=0; Port_k<PORT_RUNS(Port_names); Port_k++) printf(" %s\n", Port_names[Port_k]);
}

/* ---- dispatch ------------------------------------------------------------ */

int Port_numeric_case(const char *Port_name, int argc, char **argv)
{
  static const struct { const char *Port_name; void (*Port_run)(void); } Port_cases[] = {
    {"xc-lda", Port_case_xc_lda},
    {"xc-pbe", Port_case_xc_pbe},
    {"radial-tables", Port_case_radial_tables},
    {"uniform-mesh", Port_case_uniform_mesh},
    {"damping", Port_case_damping},
    {"spherical-coordinates", Port_case_spherical_coordinates},
    {"spherical-bessel", Port_case_spherical_bessel},
    {"spherical-bessel-negative", Port_case_spherical_bessel_negative},
    {"spherical-bessel-order", Port_case_spherical_bessel_order},
    {"gaunt", Port_case_gaunt},
    {"fractional-coordinates", Port_case_fractional_coordinates},
    {"find-cgrids", Port_case_find_cgrids},
    {"orbitals", Port_case_orbitals},
    {"orbital-derivatives", Port_case_orbital_derivatives},
    {"contracted-orbitals", Port_case_contracted_orbitals},
    {"contracted-derivatives", Port_case_contracted_derivatives},
    {"cell-cutoff", Port_case_cell_cutoff},
    {"cell-cutoff-invalid", Port_case_cell_cutoff_invalid},
    {"fuzzy-weight", Port_case_fuzzy_weight},
    {"sort", Port_case_sort},
    {"complex-inverse", Port_case_complex_inverse},
    {"complex-inverse-singular", Port_case_complex_inverse_singular},
    {"private-inverse", Port_case_private_inverse},
    {"grid-inverse", Port_case_grid_inverse},
    {"lno-inverse", Port_case_lno_inverse},
    {"esm-fft", Port_case_esm_fft},
    {"neb-descent", Port_case_neb_descent},
    {"stored-names", Port_case_stored_names}
  };
  int Port_k;
  for (Port_k=0; Port_k<PORT_RUNS(Port_cases); Port_k++)
    if (!strcmp(Port_name, Port_cases[Port_k].Port_name)) {
      Port_cases[Port_k].Port_run();
      return 1;
    }
  return 0;
}
