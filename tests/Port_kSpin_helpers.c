/* Shared finite inputs for the original and Rust kSpin-family helper bodies.
 *
 * No original executable reaches Circular_Search, kgrid_dotprod, Eigen_HH,
 * lapack_dstevx2, k_inversion or either func_Newton copy; the remaining
 * Tools_BandCalc functions are observed here as well. Link this observer to
 * either implementation. With PORT_KSPIN_CIRCULAR the kSpin link set is used
 * (Tools_Search's func_Newton, Circular_Search); without it the plain
 * FermiLoop set (FermiLoop.c's own func_Newton). Define
 * PORT_KSPIN_HELPERS_MAIN for the original-C executable. Define
 * PORT_INPUTTOOLS_MAIN to run just the input reader cases without MPI.
 *
 * argv: <SCFOUT> <Circular_Search input>. Circular_Search receives the
 * orbital tables that the disabled original kSpin main prepared before its
 * (now disabled) call (Port_kSpin_former_main.h). */
#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifndef PORT_INPUTTOOLS_MAIN
#include <mpi.h>
#include "Port_kSpin_former_main.h"

typedef struct { double r, i; } dcomplex;

extern double **rtv;
extern double *EIGEN;
extern int switch_Eigen_Newton;
extern char fname[256], fname_out[256];

void read_scfout(char *argv[]);
void free_scfout();
double kgrid_dist(double x1, double x2, double y1, double y2, double z1, double z2);
void Print_kxyzEig(char *Pdata_s, double kx, double ky, double kz, int l, double EIG);
void name_Nband(char *fname1, char *fname2, int l);
void k_inversion(int i, int j, int k, int mi, int mj, int mk, int *ii, int *ij, int *ik);
double sgn(double nu);
void xyz2spherical(double x, double y, double z, double xo, double yo, double zo,
                   double S_coordinate[3]);
void EulerAngle_Spin(int quickcalc_flag, double Re11, double Re22, double Re12, double Im12,
                     double Re21, double Im21, double Nup[2], double Ndown[2], double t[2],
                     double p[2]);
void Eigen_HH(dcomplex **ac, double *ko, int n, int EVmax, int ev_flag);
void lapack_dstevx2(int N, int EVmax, double *D, double *E, double *W, dcomplex **ev, int ev_flag);
void func_Newton(double *k1, double E1, double *k2, double E2, double *k3, double *E3,
                 double EF, int l, int loopMAX);
void EigenValue_Problem(double k1, double k2, double k3, int calc_switch);
double scaleVector(double *v, double *v1, double *v2);
void vectorize(double scale, double *v1, double *v2, double *v, int n);
void func_Brent(double *k1, double E1, double *k2, double E2, double *k3, double *E3,
                double EF, int l, int loopMAX);
#endif
int input_open(const char *fname);
int input_close();
int input_errorCount();
int input_cmpstring(const char *str, int *ret, int nvals, char **strval, int *ivals);
int input_logical(const char *key, int *ret, const int defval);
int input_int(const char *key, int *ret, const int defval);
int input_double(const char *key, double *ret, const double defval);
int input_string(const char *key, char *ret, const char *defval);
int input_string2int(const char *key, int *ret, int nvals, char **strval, int *ivals);
int input_stringv(const char *key, const int nret, char **ret, char **defval);
int input_doublev(const char *key, int nret, double *ret, double *defval);
int input_intv(const char *key, int nret, int *ret, int *defval);
FILE *input_find(const char *key);
int input_last(const char *key);
#ifdef PORT_KSPIN_CIRCULAR
double kgrid_dotprod(double x1, double x2, double y1, double y2, double z1, double z2);
int Circular_Search();
#else
void BandDispersion();
void GridCalc();
void FermiLoop();
void MulPOnly();
#endif

/* Observations are printed by rank 0 only, so streams of several ranks do not
 * interleave; every rank still checks its values. */
static int Port_rank;

static void Port_printf(const char *Port_format, ...)
{
  va_list Port_arguments;
  if (Port_rank) return;
  va_start(Port_arguments, Port_format);
  vprintf(Port_format, Port_arguments);
  va_end(Port_arguments);
}

static void Port_double(const char *Port_label, int Port_i, int Port_j, double Port_value)
{
  if (!isfinite(Port_value)) {
    fprintf(stderr, "nonfinite helper observation %s %d %d\n", Port_label, Port_i, Port_j);
    exit(90);
  }
  Port_printf("F %s %d %d %a\n", Port_label, Port_i, Port_j, Port_value);
}

#ifndef PORT_INPUTTOOLS_MAIN
/* Port_block: the first row and column are decoupled, so the Householder
   column below the diagonal vanishes (|ac[2][1]| <= ABSTOL, uu = 0). */
static void Port_eigen_hh(int Port_n, int Port_EVmax, int Port_ev_flag, int Port_block)
{
  int i, j, Port_size = Port_n + 5;
  dcomplex **ac = (dcomplex**)malloc(sizeof(dcomplex*) * Port_size);
  double *ko = (double*)malloc(sizeof(double) * Port_size);
  for (i = 0; i < Port_size; i++) {
    ac[i] = (dcomplex*)malloc(sizeof(dcomplex) * Port_size);
    for (j = 0; j < Port_size; j++) { ac[i][j].r = 0.0; ac[i][j].i = 0.0; }
    ko[i] = 0.0;
  }
  for (i = 1; i <= Port_n; i++) {
    ac[i][i].r = 0.7 * i - 1.3;
    ac[i][i].i = 0.0;
    for (j = i + 1; j <= Port_n; j++) {
      ac[i][j].r = 0.31 * sin((double)(i + 2 * j));
      ac[i][j].i = 0.17 * cos((double)(3 * i - j));
      ac[j][i].r = ac[i][j].r;
      ac[j][i].i = -ac[i][j].i;
    }
  }
  if (Port_block) {
    for (j = 2; j <= Port_n; j++) {
      ac[1][j].r = 0.0; ac[1][j].i = 0.0;
      ac[j][1].r = 0.0; ac[j][1].i = 0.0;
    }
  }
  Port_printf("CASE Eigen_HH %d %d %d %d\n", Port_n, Port_EVmax, Port_ev_flag, Port_block);
  Eigen_HH(ac, ko, Port_n, Port_EVmax, Port_ev_flag);
  for (i = 1; i <= Port_EVmax; i++) Port_double("Eigen_HH_ko", i, 0, ko[i]);
  if (Port_ev_flag) {
    for (i = 1; i <= Port_n; i++) {
      for (j = 1; j <= Port_EVmax; j++) {
        Port_double("Eigen_HH_ac_r", i, j, ac[i][j].r);
        Port_double("Eigen_HH_ac_i", i, j, ac[i][j].i);
      }
    }
  }
  for (i = 0; i < Port_size; i++) free(ac[i]);
  free(ac);
  free(ko);
}

static void Port_dstevx2(int Port_N, int Port_EVmax, int Port_ev_flag)
{
  int i, j;
  double D[16], E[16], W[16];
  dcomplex **ev = (dcomplex**)malloc(sizeof(dcomplex*) * (Port_N + 3));
  for (i = 0; i < Port_N + 3; i++) {
    ev[i] = (dcomplex*)malloc(sizeof(dcomplex) * (Port_N + 3));
    for (j = 0; j < Port_N + 3; j++) { ev[i][j].r = 0.0; ev[i][j].i = 0.0; }
  }
  for (i = 0; i < 16; i++) { D[i] = 1.5 - 0.4 * i + 0.05 * i * i; E[i] = 0.3 + 0.1 * sin((double)i); W[i] = 0.0; }
  Port_printf("CASE lapack_dstevx2 %d %d %d\n", Port_N, Port_EVmax, Port_ev_flag);
  lapack_dstevx2(Port_N, Port_EVmax, D, E, W, ev, Port_ev_flag);
  for (i = 0; i < 16; i++) Port_double("dstevx2_W", i, 0, W[i]);
  if (Port_ev_flag) {
    for (i = 0; i < Port_N + 3; i++)
      for (j = 0; j < Port_N + 3; j++) {
        Port_double("dstevx2_ev_r", i, j, ev[i][j].r);
        Port_double("dstevx2_ev_i", i, j, ev[i][j].i);
      }
  }
  for (i = 0; i < Port_N + 3; i++) free(ev[i]);
  free(ev);
}

static void Port_newton(const char *Port_label, double E1, double E2, double EF, int l, int loopMAX)
{
  int k;
  double k1[3] = {0.0, 0.11, -0.07}, k2[3] = {0.05, -0.2, 0.13}, k3[3] = {0.0, 0.0, 0.0}, E3 = 0.0;
  Port_printf("CASE func_Newton %s %d %d %d\n", Port_label, switch_Eigen_Newton, l, loopMAX);
  func_Newton(k1, E1, k2, E2, k3, &E3, EF, l, loopMAX);
  for (k = 0; k < 3; k++) {
    Port_double("Newton_k1", k, 0, k1[k]);
    Port_double("Newton_k2", k, 0, k2[k]);
    Port_double("Newton_k3", k, 0, k3[k]);
  }
  Port_double("Newton_E3", 0, 0, E3);
}

static void Port_brent(const char *Port_label, double E1, double E2, double EF, int l, int loopMAX)
{
  int k;
  double k1[3] = {0.0, 0.11, -0.07}, k2[3] = {0.05, -0.2, 0.13}, k3[3] = {0.0, 0.0, 0.0}, E3 = 0.0;
  Port_printf("CASE func_Brent %s %d %d %d\n", Port_label, switch_Eigen_Newton, l, loopMAX);
  func_Brent(k1, E1, k2, E2, k3, &E3, EF, l, loopMAX);
  for (k = 0; k < 3; k++) Port_double("Brent_k3", k, 0, k3[k]);
  Port_double("Brent_E3", 0, 0, E3);
}

#endif

/* Original Inputtools_kSpin domain: success, missing value, invalid value and
 * default for every reader, the block finder, the error count and the nest
 * limit (left open at the end: its overflowing open does not set fp). */
static const char Port_input_text[] =
  "\n"
  "Logical.ok        on\n"
  "Logical.no        off\n"
  "Logical.bad       maybe\n"
  "Logical.missing\n"
  "Int.ok            12\n"
  "Int.bad           x12\n"
  "Int.missing\n"
  "Double.ok         1.5e-3\n"
  "Double.bad        y\n"
  "Double.missing\n"
  "String.ok         hello\n"
  "String.missing\n"
  "Choice.ok         Second\n"
  "Choice.bad        Fourth\n"
  "Choice.missing\n"
  "Strings.ok        a b c\n"
  "Strings.short     a\n"
  "Doubles.ok        1.0 2.0 3.0\n"
  "Doubles.short     1.0\n"
  "Ints.ok           1 2 3\n"
  "Ints.short        1\n"
  "<Block\n"
  "1 2\n"
  "Block>\n"
  "<Open\n"
  "1 2\n"
  "Other>\n";

static void Port_inputtools(void)
{
  FILE *Port_file;
  int i, Port_return, Port_int, Port_ints[3], Port_default_ints[3] = {7, 8, 9}, Port_values[3] = {1, 2, 3};
  double Port_double_value, Port_doubles[3], Port_default_doubles[3] = {0.5, 0.25, 0.125};
  char Port_string[64], Port_words[3][16], *Port_word_pointers[3], *Port_word_defaults[3];
  char *Port_choices[3];
  static char Port_choice_names[3][8] = {"First", "Second", "Third"};
  static char Port_default_names[3][8] = {"d1", "d2", "d3"};
  static const char *Port_logicals[] = {"Logical.ok", "Logical.no", "Logical.bad", "Logical.missing", "Logical.absent"};
  static const char *Port_ints_keys[] = {"Int.ok", "Int.bad", "Int.missing", "Int.absent"};
  static const char *Port_doubles_keys[] = {"Double.ok", "Double.bad", "Double.missing", "Double.absent"};
  static const char *Port_strings_keys[] = {"String.ok", "String.missing", "String.absent"};
  static const char *Port_choice_keys[] = {"Choice.ok", "Choice.bad", "Choice.missing", "Choice.absent"};
  static const char *Port_vector_keys[] = {"ok", "short", "absent"};

  Port_file = fopen("Port_inputtools.dat", "w");
  if (!Port_file || fputs(Port_input_text, Port_file) == EOF || fclose(Port_file)) exit(91);
  for (i = 0; i < 3; i++) {
    Port_choices[i] = Port_choice_names[i];
    Port_word_pointers[i] = Port_words[i];
    Port_word_defaults[i] = Port_default_names[i];
  }
  Port_printf("CASE input_open %d\n", input_open("Port_inputtools.dat"));
  for (i = 0; i < 5; i++) {
    Port_int = -1;
    Port_return = input_logical(Port_logicals[i], &Port_int, 1);
    Port_printf("I input_logical %s %d %d\n", Port_logicals[i], Port_return, Port_int);
  }
  for (i = 0; i < 4; i++) {
    Port_int = -1;
    Port_return = input_int(Port_ints_keys[i], &Port_int, 5);
    Port_printf("I input_int %s %d %d\n", Port_ints_keys[i], Port_return, Port_int);
  }
  for (i = 0; i < 4; i++) {
    Port_double_value = -1.0;
    Port_return = input_double(Port_doubles_keys[i], &Port_double_value, 0.75);
    Port_printf("I input_double %s %d\n", Port_doubles_keys[i], Port_return);
    Port_double("input_double", i, 0, Port_double_value);
  }
  for (i = 0; i < 3; i++) {
    strcpy(Port_string, "unset");
    Port_return = input_string(Port_strings_keys[i], Port_string, "fallback");
    Port_printf("S input_string %s %d %s\n", Port_strings_keys[i], Port_return, Port_string);
  }
  for (i = 0; i < 4; i++) {
    Port_int = -1;
    Port_return = input_string2int(Port_choice_keys[i], &Port_int, 3, Port_choices, Port_values);
    Port_printf("I input_string2int %s %d %d\n", Port_choice_keys[i], Port_return, Port_int);
  }
  Port_int = -1;
  Port_return = input_cmpstring("third", &Port_int, 3, Port_choices, Port_values);
  Port_printf("I input_cmpstring %d %d\n", Port_return, Port_int);
  for (i = 0; i < 3; i++) {
    char Port_key[32];
    int k;
    sprintf(Port_key, "Strings.%s", Port_vector_keys[i]);
    for (k = 0; k < 3; k++) strcpy(Port_words[k], "-");
    Port_return = input_stringv(Port_key, 3, Port_word_pointers, Port_word_defaults);
    Port_printf("S input_stringv %s %d %s %s %s\n", Port_key, Port_return, Port_words[0], Port_words[1],
                Port_words[2]);
    sprintf(Port_key, "Doubles.%s", Port_vector_keys[i]);
    for (k = 0; k < 3; k++) Port_doubles[k] = -1.0;
    Port_return = input_doublev(Port_key, 3, Port_doubles, Port_default_doubles);
    Port_printf("I input_doublev %s %d\n", Port_key, Port_return);
    for (k = 0; k < 3; k++) Port_double("input_doublev", i, k, Port_doubles[k]);
    sprintf(Port_key, "Ints.%s", Port_vector_keys[i]);
    for (k = 0; k < 3; k++) Port_ints[k] = -1;
    Port_return = input_intv(Port_key, 3, Port_ints, Port_default_ints);
    Port_printf("I input_intv %s %d %d %d %d\n", Port_key, Port_return, Port_ints[0], Port_ints[1], Port_ints[2]);
  }
  Port_printf("I input_find <Block %d\n", input_find("<Block") != NULL);
  Port_printf("I input_last Block> %d\n", input_last("Block>"));
  Port_printf("I input_find <Open %d\n", input_find("<Open") != NULL);
  Port_printf("I input_last Open> %d\n", input_last("Open>"));
  Port_printf("I input_find <Absent %d\n", input_find("<Absent") != NULL);
  Port_printf("I input_errorCount %d\n", input_errorCount());
  Port_printf("I input_close %d\n", input_close());
  Port_printf("I input_open_missing %d\n", input_open("Port_absent_input.dat"));
  for (i = 0; i < 14; i++) Port_printf("I input_open_nested %d %d\n", i, input_open("Port_inputtools.dat"));
  fflush(stdout);
}

#ifdef PORT_INPUTTOOLS_MAIN
int main(void)
{
  Port_inputtools();
  puts("END Port_inputtools");
  return fflush(stdout) || ferror(stdout);
}
#else
int Port_kSpin_helpers(int argc, char *argv[])
{
  int i, j, k, n, n2, ii, ij, ik, myrank;
  char Port_name[256], Pdata_s[256];
  static const double Port_vectors[][6] = {
    {1.0, 2.0, 3.0, 0.0, 0.0, 0.0}, {-1.0, 2.0, -3.0, 0.0, 0.0, 0.0},
    {0.0, 0.0, 0.0, 0.0, 0.0, 0.0}, {0.0, 0.0, 5.0, 0.0, 0.0, 0.0},
    {-1.0, -1.0, 0.0, 0.0, 0.0, 0.0}, {3.0, -4.0, 0.25, 1.0, 1.0, 1.0},
    {1.0e-16, 0.0, 0.0, 0.0, 0.0, 0.0}, {0.0, -2.0, 1.0e-3, 0.0, 0.0, 0.0},
  };
  static const double Port_spins[][6] = {
    {0.6, 0.4, 0.1, -0.05, 0.1, 0.05}, {0.5, 0.5, 0.0, 0.0, 0.0, 0.0},
    {0.2, 0.7, -0.3, 0.2, -0.3, -0.2}, {1.0, 0.0, 0.0, 0.25, 0.0, -0.25},
  };
  static const int Port_bands[] = {1, 9, 10, 55, 99, 100, 12345};
  char *Port_argv[3];

  if (argc < 3) return 2;
  MPI_Comm_rank(MPI_COMM_WORLD, &myrank);
  Port_rank = myrank;

  for (i = 0; i < 5; i++) {
    static const double Port_signs[] = {-2.5, -0.0, 0.0, 1.0e-300, 3.0};
    Port_double("sgn", i, 0, sgn(Port_signs[i]));
  }
  for (i = 0; i < (int)(sizeof(Port_vectors) / sizeof(Port_vectors[0])); i++) {
    double S_coordinate[3];
    xyz2spherical(Port_vectors[i][0], Port_vectors[i][1], Port_vectors[i][2],
                  Port_vectors[i][3], Port_vectors[i][4], Port_vectors[i][5], S_coordinate);
    for (k = 0; k < 3; k++) Port_double("xyz2spherical", i, k, S_coordinate[k]);
  }
  for (i = 0; i < (int)(sizeof(Port_spins) / sizeof(Port_spins[0])); i++) {
    double Nup[2], Ndw[2], t[2], p[2];
    EulerAngle_Spin(1, Port_spins[i][0], Port_spins[i][1], Port_spins[i][2], Port_spins[i][3],
                    Port_spins[i][4], Port_spins[i][5], Nup, Ndw, t, p);
    for (k = 0; k < 2; k++) {
      Port_double("EulerAngle_Nup", i, k, Nup[k]);
      Port_double("EulerAngle_Ndown", i, k, Ndw[k]);
      Port_double("EulerAngle_t", i, k, t[k]);
      Port_double("EulerAngle_p", i, k, p[k]);
    }
  }
  k_inversion(1, 2, 3, 4, 7, 9, &ii, &ij, &ik);
  Port_printf("I k_inversion %d %d %d\n", ii, ij, ik);
  k_inversion(0, 0, 0, 1, 1, 1, &ii, &ij, &ik);
  Port_printf("I k_inversion %d %d %d\n", ii, ij, ik);
  for (i = 0; i < (int)(sizeof(Port_bands) / sizeof(Port_bands[0])); i++) {
    strcpy(Port_name, "Port_base");
    name_Nband(Port_name, ".band_", Port_bands[i]);
    Port_printf("S name_Nband %d %s\n", Port_bands[i], Port_name);
  }
  for (n = 2; n <= 7; n++) {
    Port_eigen_hh(n, n, 1, 0);
    Port_eigen_hh(n, n - 1, 1, 0);
    Port_eigen_hh(n, n, 0, 0);
  }
  Port_eigen_hh(5, 5, 1, 1);
  Port_eigen_hh(6, 4, 0, 1);
  Port_dstevx2(4, 4, 1);
  Port_dstevx2(5, 3, 1);
  Port_dstevx2(6, 6, 0);
  switch_Eigen_Newton = 1;
  Port_newton("interpolation", -1.0, 1.0, 0.2, 1, 5);
  Port_newton("loopMAX-zero", -0.3, 0.9, 0.1, 1, 0);
  Port_newton("outside", 0.5, 1.5, -0.4, 1, 3);
  Port_newton("reached", -0.000001, 0.000002, 0.0, 1, 4);
  {
    double v = 0.3, v1 = -0.1, v2 = 0.9, a[3] = {0.1, 0.2, 0.3}, b[3] = {-0.4, 0.5, 1.5}, c[3];
    Port_double("scaleVector", 0, 0, scaleVector(&v, &v1, &v2));
    vectorize(0.375, a, b, c, 3);
    for (i = 0; i < 3; i++) Port_double("vectorize", i, 0, c[i]);
  }
  switch_Eigen_Newton = 0;
  Port_brent("linear", -1.0, 1.0, 0.2, 1, 0);
  Port_brent("linear-swapped", 0.15, -0.25, 0.1, 1, 3);
#ifndef PORT_KSPIN_CIRCULAR
  /* The separate executables store these empty functions in mode. */
  BandDispersion();
  GridCalc();
  FermiLoop();
  MulPOnly();
  Port_printf("I SigmaEK_distinct %d\n",
              (void (*)())BandDispersion != (void (*)())GridCalc && (void (*)())GridCalc != (void (*)())FermiLoop
              && (void (*)())FermiLoop != (void (*)())MulPOnly && (void (*)())BandDispersion != (void (*)())MulPOnly);
#endif

  /* Original SCFOUT state for the k-space helpers. */
  Port_argv[0] = "Port_kSpin_helpers";
  Port_argv[1] = argv[1];
  Port_argv[2] = NULL;
  read_scfout(Port_argv);
  k = 1;
  for (i = 1; i <= atomnum; i++) k += Total_NumOrbs[i];
  n = k - 1;
  n2 = 2 * k + 2;
  EIGEN = (double*)malloc(sizeof(double) * n2);
  for (i = 0; i < n2; i++) EIGEN[i] = 0.0;
  Port_double("kgrid_dist", 0, 0, kgrid_dist(0.0, 0.5, 0.1, -0.2, 0.0, 0.3));
  Port_double("kgrid_dist", 1, 0, kgrid_dist(0.25, 0.25, 0.0, 0.0, -0.5, -0.5));
  Print_kxyzEig(Pdata_s, 0.1, -0.2, 0.3, 55, -0.123456789);
  Port_printf("S Print_kxyzEig %s|\n", Pdata_s);
  EigenValue_Problem(0.0, 0.1, 0.2, 0);
  for (i = 1; i <= 2 * n; i++) Port_double("EIGEN", i, 0, EIGEN[i]);
  switch_Eigen_Newton = 0;
  Port_newton("eigen", EIGEN[n], EIGEN[n + 1], 0.5 * (EIGEN[n] + EIGEN[n + 1]), n, 5);
  switch_Eigen_Newton = 1;
  Port_brent("eigen", EIGEN[n] - 0.05, EIGEN[n] + 0.05, EIGEN[n], n, 6);
  Port_brent("eigen-far", EIGEN[n] - 2.0, EIGEN[n] + 0.01, EIGEN[n] + 0.005, n, 6);
  Port_brent("eigen-near-b", EIGEN[n] - 0.5, EIGEN[n] + 0.5, EIGEN[n] + 0.4999, n, 6);
  if (argc > 3 && !strcmp(argv[3], "species-exit")) {
    /* The original SpeciesString2int exits for a two-digit multiplicity. */
    FILE *Port_file = fopen("temporal_12345.input", "w");
    fputs("Species.Number 1\n<Definition.of.Atomic.Species\n Au Au7.0-s12p2d2 Au_CA19\n"
          "Definition.of.Atomic.Species>\n", Port_file);
    fclose(Port_file);
    An2Spe = (char**)malloc(sizeof(char*)*(atomnum+1));
    for (i = 0; i <= atomnum; i++) An2Spe[i] = (char*)malloc(sizeof(char)*10);
    ClaOrb = (int**)malloc(sizeof(int*)*(atomnum+1));
    for (i = 0; i <= atomnum; i++) ClaOrb[i] = (int*)calloc(64, sizeof(int));
    Port_printf("CASE SpeciesString2int-exit\n");
    fflush(stdout);
    Classify_OrbNum(ClaOrb, An2Spe, 0);
    Port_printf("unreachable\n");
  }
#ifdef PORT_KSPIN_CIRCULAR
  Port_double("kgrid_dotprod", 0, 0, kgrid_dotprod(0.0, 0.5, 0.1, -0.2, 0.0, 0.3));
  Port_double("kgrid_dotprod", 1, 0, kgrid_dotprod(0.25, 0.25, 0.0, 0.0, -0.5, -0.5));
  sprintf(fname, "%s", argv[2]);
  strcpy(fname_out, "Port_Circular_Search");
  free(EIGEN);

  Port_former_main_setup(myrank);

  Port_printf("CASE Circular_Search\n");
  fflush(stdout);
  Port_printf("I Circular_Search_return %d\n", Circular_Search());
#endif
  fflush(stdout);
  /* Last: the nest-limit check leaves the input files open. */
  if (myrank == 0) Port_inputtools();
  Port_printf("END Port_kSpin_helpers\n");
  return 0;
}

#ifdef PORT_KSPIN_HELPERS_MAIN
int main(int argc, char *argv[])
{
  int Port_code;
  MPI_Init(&argc, &argv);
  Port_code = Port_kSpin_helpers(argc, argv);
  MPI_Finalize();
  return Port_code;
}
#endif
#endif
