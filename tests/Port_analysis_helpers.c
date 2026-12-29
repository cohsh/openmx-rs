/* Shared finite inputs for the analysis-utility functions that no original
 * main reaches: Eigen_HH (with lapack_dstevx2) and LU_fact (with RCdiv, Csub,
 * Cmul) of polB/calB/Z2FH, Cdiv and the collinear Hamiltonian_Band of
 * calB/Z2FH, Dot_Product of calB, and SEQ/Species2int/read_vna of esp.
 *
 * Original build: -DPORT_ANALYSIS_ORIGINAL='"<unit>.c"' -DPORT_UNIT_<unit>
 *   -DPORT_ANALYSIS_UNIT=<unit> includes the fixed original translation unit
 *   (its main renamed) and calls its own functions and globals.
 * Rust build: the same flags without PORT_ANALYSIS_ORIGINAL call the
 *   port_test_<unit>_<name> forwarding probes of the Rust units.
 * Every observation is printed exactly (%a); no tolerance is applied. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <mpi.h>

#ifdef PORT_ANALYSIS_ORIGINAL
#define main Port_original_main
#include PORT_ANALYSIS_ORIGINAL
#undef main
#define PORT_F(Port_name) Port_name
#define PORT_G(Port_name) (Port_name)
#else
#include "lapack_prototypes.h"
#define PORT_CAT_(Port_a, Port_b, Port_c, Port_d) Port_a##Port_b##Port_c##Port_d
#define PORT_CAT(Port_a, Port_b, Port_c, Port_d) PORT_CAT_(Port_a, Port_b, Port_c, Port_d)
#define PORT_F(Port_name) PORT_CAT(port_test_, PORT_ANALYSIS_UNIT, _, Port_name)
#define PORT_G(Port_name) (*PORT_F(Port_name)())
#if defined(PORT_UNIT_polB) || defined(PORT_UNIT_calB) || defined(PORT_UNIT_Z2FH)
extern int atomnum;
extern int *Total_NumOrbs;
extern double *****Hks;
void read_scfout(char *argv[]);
void PORT_F(Eigen_HH)(dcomplex **ac, double *ko, int n, int EVmax);
void PORT_F(LU_fact)(int n, dcomplex **a);
#endif
#if defined(PORT_UNIT_calB) || defined(PORT_UNIT_Z2FH)
dcomplex PORT_F(Cdiv)(dcomplex a, dcomplex b);
void PORT_F(Hamiltonian_Band)(double ****RH, dcomplex **H, int *MP, double k1, double k2, double k3);
#endif
#ifdef PORT_UNIT_calB
double PORT_F(Dot_Product)(double a[4], double b[4]);
#endif
#ifdef PORT_UNIT_esp
int PORT_F(SEQ)(char str1[], char str2[]);
int PORT_F(Species2int)(char Species[]);
void PORT_F(read_vhart)(char *file);
void PORT_F(read_vna)(char *file);
int *PORT_F(SpeciesNum)(void);
char ***PORT_F(SpeName)(void);
int *PORT_F(atomnum)(void);
double (*PORT_F(Grid_Origin)(void))[4];
double (*PORT_F(gtv)(void))[4][4];
int *PORT_F(Ngrid1)(void);
int *PORT_F(Ngrid2)(void);
int *PORT_F(Ngrid3)(void);
int **PORT_F(WhatSpecies)(void);
double ***PORT_F(Gxyz)(void);
double ****PORT_F(VNA)(void);
#endif
#endif

static void Port_value(const char *Port_label, int Port_i, int Port_j, double Port_x)
{
  printf("%s %d %d %a\n", Port_label, Port_i, Port_j, Port_x);
}

#if defined(PORT_UNIT_polB) || defined(PORT_UNIT_calB) || defined(PORT_UNIT_Z2FH)
static dcomplex **Port_matrix(int Port_n)
{
  dcomplex **Port_a = (dcomplex**)malloc(sizeof(dcomplex*)*(Port_n+5));
  for (int Port_i=0; Port_i<Port_n+5; Port_i++) {
    Port_a[Port_i] = (dcomplex*)malloc(sizeof(dcomplex)*(Port_n+5));
    for (int Port_j=0; Port_j<Port_n+5; Port_j++) { Port_a[Port_i][Port_j].r = 0.0; Port_a[Port_i][Port_j].i = 0.0; }
  }
  return Port_a;
}

static void Port_free_matrix(dcomplex **Port_a, int Port_n)
{
  for (int Port_i=0; Port_i<Port_n+5; Port_i++) free(Port_a[Port_i]);
  free(Port_a);
}

/* Hermitian finite matrices with exact binary entries. */
static void Port_eigen(int Port_n, int Port_EVmax, int Port_case)
{
  dcomplex **Port_ac = Port_matrix(Port_n);
  double *Port_ko = (double*)malloc(sizeof(double)*(Port_n+5));
  for (int Port_i=0; Port_i<Port_n+5; Port_i++) Port_ko[Port_i] = 0.0;
  for (int Port_i=1; Port_i<=Port_n; Port_i++) {
    for (int Port_j=1; Port_j<=Port_n; Port_j++) {
      Port_ac[Port_i][Port_j].r = (Port_i+Port_j)/8.0 + (Port_i==Port_j ? Port_i*(Port_case+1) : 0.0);
      Port_ac[Port_i][Port_j].i = (Port_case ? (Port_i-Port_j)/16.0 : 0.0);
    }
  }
  PORT_F(Eigen_HH)(Port_ac, Port_ko, Port_n, Port_EVmax);
  printf("eigen n=%d EVmax=%d case=%d\n", Port_n, Port_EVmax, Port_case);
  for (int Port_i=1; Port_i<=Port_n; Port_i++) Port_value("ko", Port_i, 0, Port_ko[Port_i]);
  for (int Port_i=1; Port_i<=Port_n; Port_i++) {
    for (int Port_j=1; Port_j<=Port_n; Port_j++) {
      Port_value("ac.r", Port_i, Port_j, Port_ac[Port_i][Port_j].r);
      Port_value("ac.i", Port_i, Port_j, Port_ac[Port_i][Port_j].i);
    }
  }
  free(Port_ko);
  Port_free_matrix(Port_ac, Port_n);
}

/* Diagonally dominant complex matrix: every RCdiv pivot is nonzero. */
static void Port_lu(int Port_n)
{
  dcomplex **Port_a = Port_matrix(Port_n);
  for (int Port_i=1; Port_i<=Port_n; Port_i++) {
    for (int Port_j=1; Port_j<=Port_n; Port_j++) {
      Port_a[Port_i][Port_j].r = (Port_i==Port_j ? 4.0*Port_n : 0.0) + (Port_i-2*Port_j)/4.0;
      Port_a[Port_i][Port_j].i = (Port_i*Port_j)/8.0 - (Port_i==Port_j ? 1.0 : 0.0);
    }
  }
  PORT_F(LU_fact)(Port_n, Port_a);
  printf("lu n=%d\n", Port_n);
  for (int Port_i=0; Port_i<=Port_n; Port_i++) {
    for (int Port_j=0; Port_j<=Port_n; Port_j++) {
      Port_value("a.r", Port_i, Port_j, Port_a[Port_i][Port_j].r);
      Port_value("a.i", Port_i, Port_j, Port_a[Port_i][Port_j].i);
    }
  }
  Port_free_matrix(Port_a, Port_n);
}
#endif

#if defined(PORT_UNIT_calB) || defined(PORT_UNIT_Z2FH)
static void Port_hamiltonian(char *Port_scfout)
{
  char *Port_argv[3] = {"Port_analysis_helpers", Port_scfout, NULL};
  read_scfout(Port_argv);
  int Port_NUM = 0;
  for (int Port_i=1; Port_i<=atomnum; Port_i++) Port_NUM += Total_NumOrbs[Port_i];
  int *Port_MP = (int*)malloc(sizeof(int)*(atomnum+1));
  dcomplex **Port_H = Port_matrix(Port_NUM);
  const double Port_k[3][3] = {{0.0, 0.0, 0.0}, {0.25, -0.5, 0.125}, {0.375, 0.0625, -0.75}};
  for (int Port_k_index=0; Port_k_index<3; Port_k_index++) {
    PORT_F(Hamiltonian_Band)(Hks[0], Port_H, Port_MP, Port_k[Port_k_index][0], Port_k[Port_k_index][1], Port_k[Port_k_index][2]);
    printf("hamiltonian k=%d NUM=%d\n", Port_k_index, Port_NUM);
    for (int Port_i=1; Port_i<=atomnum; Port_i++) printf("MP %d %d\n", Port_i, Port_MP[Port_i]);
    Port_value("H0.r", 0, 0, Port_H[0][0].r);
    for (int Port_i=1; Port_i<=Port_NUM; Port_i++) {
      for (int Port_j=1; Port_j<=Port_NUM; Port_j++) {
        Port_value("H.r", Port_i, Port_j, Port_H[Port_i][Port_j].r);
        Port_value("H.i", Port_i, Port_j, Port_H[Port_i][Port_j].i);
      }
    }
  }
  free(Port_MP);
  Port_free_matrix(Port_H, Port_NUM);
}

static void Port_cdiv(void)
{
  const double Port_values[5][4] = {{1.0, 2.0, 3.0, -4.0}, {-0.5, 0.25, 0.125, 8.0}, {7.0, 0.0, 0.0, 2.0},
                                     {1e-3, -3e2, 5e-1, 5e-1}, {-2.0, -6.0, -1.0, 0.0}};
  for (int Port_i=0; Port_i<5; Port_i++) {
    dcomplex Port_a, Port_b;
    Port_a.r = Port_values[Port_i][0]; Port_a.i = Port_values[Port_i][1];
    Port_b.r = Port_values[Port_i][2]; Port_b.i = Port_values[Port_i][3];
    dcomplex Port_c = PORT_F(Cdiv)(Port_a, Port_b);
    Port_value("Cdiv.r", Port_i, 0, Port_c.r);
    Port_value("Cdiv.i", Port_i, 0, Port_c.i);
  }
}
#endif

#ifdef PORT_UNIT_esp
static void Port_esp_seq(void)
{
  char *Port_pairs[6][2] = {{"C", "C"}, {"C", "H"}, {"Cl", "C"}, {"Na", "Nb"}, {"", ""}, {"O", "O "}};
  for (int Port_i=0; Port_i<6; Port_i++)
    printf("SEQ %d %d\n", Port_i, PORT_F(SEQ)(Port_pairs[Port_i][0], Port_pairs[Port_i][1]));
}

static void Port_esp_species(void)
{
  static char Port_names[4][8] = {"H", "C", "Cl", "O"};
  char *Port_list[4] = {Port_names[0], Port_names[1], Port_names[2], Port_names[3]};
  PORT_G(SpeciesNum) = 4;
  PORT_G(SpeName) = Port_list;
  char *Port_queries[4] = {"O", "H", "Cl", "C"};
  for (int Port_i=0; Port_i<4; Port_i++)
    printf("Species2int %s %d\n", Port_queries[Port_i], PORT_F(Species2int)(Port_queries[Port_i]));
}

static void Port_esp_vna(char *Port_vhart, char *Port_vna)
{
  PORT_F(read_vhart)(Port_vhart);
  PORT_F(read_vna)(Port_vna);
  printf("read_vna atomnum=%d Ngrid=%d %d %d\n", PORT_G(atomnum), PORT_G(Ngrid1), PORT_G(Ngrid2), PORT_G(Ngrid3));
  for (int Port_i=1; Port_i<=3; Port_i++) {
    Port_value("Grid_Origin", Port_i, 0, PORT_G(Grid_Origin)[Port_i]);
    for (int Port_j=1; Port_j<=3; Port_j++) Port_value("gtv", Port_i, Port_j, PORT_G(gtv)[Port_i][Port_j]);
  }
  for (int Port_i=1; Port_i<=PORT_G(atomnum); Port_i++) {
    printf("WhatSpecies %d %d\n", Port_i, PORT_G(WhatSpecies)[Port_i]);
    for (int Port_j=1; Port_j<=3; Port_j++) Port_value("Gxyz", Port_i, Port_j, PORT_G(Gxyz)[Port_i][Port_j]);
  }
  for (int Port_i=0; Port_i<PORT_G(Ngrid1); Port_i++)
    for (int Port_j=0; Port_j<PORT_G(Ngrid2); Port_j++)
      for (int Port_k=0; Port_k<PORT_G(Ngrid3); Port_k++)
        printf("VNA %d %d %d %a\n", Port_i, Port_j, Port_k, PORT_G(VNA)[Port_i][Port_j][Port_k]);
}
#endif

int Port_analysis_helpers(int Port_argc, char **Port_argv)
{
  if (Port_argc < 2) return 2;
#ifdef PORT_UNIT_esp
  if (!strcmp(Port_argv[1], "seq")) Port_esp_seq();
  else if (!strcmp(Port_argv[1], "species")) Port_esp_species();
  else if (!strcmp(Port_argv[1], "vna") && Port_argc == 4) Port_esp_vna(Port_argv[2], Port_argv[3]);
  else if (!strcmp(Port_argv[1], "vna-missing") && Port_argc == 3) PORT_F(read_vna)(Port_argv[2]);
  else return 3;
#else
  MPI_Init(&Port_argc, &Port_argv);
  if (!strcmp(Port_argv[1], "eigen")) {
    const int Port_cases[6][3] = {{1, 1, 1}, {2, 2, 0}, {2, 2, 1}, {5, 5, 1}, {5, 3, 1}, {9, 9, 1}};
    for (int Port_i=0; Port_i<6; Port_i++) Port_eigen(Port_cases[Port_i][0], Port_cases[Port_i][1], Port_cases[Port_i][2]);
  }
  else if (!strcmp(Port_argv[1], "lu")) { Port_lu(1); Port_lu(4); Port_lu(7); }
#if defined(PORT_UNIT_calB) || defined(PORT_UNIT_Z2FH)
  else if (!strcmp(Port_argv[1], "cdiv")) Port_cdiv();
  else if (!strcmp(Port_argv[1], "hamiltonian") && Port_argc == 3) Port_hamiltonian(Port_argv[2]);
#endif
#ifdef PORT_UNIT_calB
  else if (!strcmp(Port_argv[1], "dot")) {
    double Port_a[4] = {9.0, 1.5, -2.25, 0.125}, Port_b[4] = {-7.0, 4.0, 0.5, -16.0};
    Port_value("Dot_Product", 0, 0, PORT_F(Dot_Product)(Port_a, Port_b));
    Port_value("Dot_Product", 1, 0, PORT_F(Dot_Product)(Port_b, Port_b));
  }
#endif
  else { MPI_Finalize(); return 3; }
  MPI_Finalize();
#endif
  fflush(stdout);
  return 0;
}

#ifdef PORT_ANALYSIS_ORIGINAL
int main(int Port_argc, char **Port_argv)
{
  return Port_analysis_helpers(Port_argc, Port_argv);
}
#endif
