/* Shared finite inputs for the original and Rust jx helper bodies.
 * Link this observer to either implementation, with --wrap=gettimeofday.
 * Define PORT_JX_HELPERS_MAIN for the original-C executable. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/time.h>
#include <mpi.h>
#include "lapack_prototypes.h"
#include "jx_tools.h"
#include "jx_quicksort.h"

extern int atomnum;
extern int *Total_NumOrbs, *FNAN, **natn, **ncn, **atv_ijk;

#define PORT_DIM 5
#define PORT_SORT_DIM 10

static int Port_clock_enabled, Port_clock_position;
static const struct timeval Port_clock_inputs[] = {
  {0, 0}, {17, 999999}, {1700000000, 123456}
};

int __real_gettimeofday(struct timeval *, void *);
int __wrap_gettimeofday(struct timeval *Port_tv, void *Port_tz)
{
  if (!Port_clock_enabled) return __real_gettimeofday(Port_tv, Port_tz);
  if (Port_tz != NULL || Port_clock_position >= 3) exit(94);
  *Port_tv = Port_clock_inputs[Port_clock_position++];
  return 0;
}

static void Port_double(const char *Port_label, int Port_i, int Port_j, double Port_value)
{
  if (!isfinite(Port_value)) {
    fprintf(stderr, "nonfinite helper observation %s %d %d\n", Port_label, Port_i, Port_j);
    exit(90);
  }
  printf("F %s %d %d %a\n", Port_label, Port_i, Port_j, Port_value);
}

static void Port_real_matrix(double Port_data[PORT_DIM][PORT_DIM], double *Port_rows[PORT_DIM])
{
  for (int Port_i=0; Port_i<PORT_DIM; Port_i++) {
    Port_rows[Port_i]=Port_data[Port_i];
    for (int Port_j=0; Port_j<PORT_DIM; Port_j++)
      Port_data[Port_i][Port_j]=-512.0-8.0*Port_i-Port_j;
  }
}

static void Port_complex_matrix(dcomplex Port_data[PORT_DIM][PORT_DIM], dcomplex *Port_rows[PORT_DIM])
{
  for (int Port_i=0; Port_i<PORT_DIM; Port_i++) {
    Port_rows[Port_i]=Port_data[Port_i];
    for (int Port_j=0; Port_j<PORT_DIM; Port_j++) {
      Port_data[Port_i][Port_j].r=-512.0-8.0*Port_i-Port_j;
      Port_data[Port_i][Port_j].i=256.0+4.0*Port_i+Port_j;
    }
  }
}

static void Port_print_real(const char *Port_label, double **Port_rows)
{
  for (int Port_i=0; Port_i<PORT_DIM; Port_i++)
    for (int Port_j=0; Port_j<PORT_DIM; Port_j++)
      Port_double(Port_label, Port_i, Port_j, Port_rows[Port_i][Port_j]);
}

static void Port_print_square(const char *Port_label, dcomplex **Port_rows, int Port_n)
{
  for (int Port_i=0; Port_i<Port_n; Port_i++)
    for (int Port_j=0; Port_j<Port_n; Port_j++) {
      Port_double(Port_label, Port_i, 2*Port_j, Port_rows[Port_i][Port_j].r);
      Port_double(Port_label, Port_i, 2*Port_j+1, Port_rows[Port_i][Port_j].i);
    }
}

static void Port_print_complex(const char *Port_label, dcomplex **Port_rows)
{
  Port_print_square(Port_label, Port_rows, PORT_DIM);
}

static void Port_print_vector(const char *Port_label, const double *Port_values, int Port_count)
{
  for (int Port_i=0; Port_i<Port_count; Port_i++)
    Port_double(Port_label, Port_i, 0, Port_values[Port_i]);
}

static void Port_matmul_cases(void)
{
  char Port_trans[3][2] = {"N", "T", "C"};
  for (int Port_a=0; Port_a<3; Port_a++) for (int Port_b=0; Port_b<3; Port_b++) {
    double Port_A_data[PORT_DIM][PORT_DIM], Port_B_data[PORT_DIM][PORT_DIM], Port_C_data[PORT_DIM][PORT_DIM];
    double *Port_A[PORT_DIM], *Port_B[PORT_DIM], *Port_C[PORT_DIM];
    dcomplex Port_X_data[PORT_DIM][PORT_DIM], Port_Y_data[PORT_DIM][PORT_DIM], Port_Z_data[PORT_DIM][PORT_DIM];
    dcomplex *Port_X[PORT_DIM], *Port_Y[PORT_DIM], *Port_Z[PORT_DIM];
    Port_real_matrix(Port_A_data, Port_A); Port_real_matrix(Port_B_data, Port_B); Port_real_matrix(Port_C_data, Port_C);
    Port_complex_matrix(Port_X_data, Port_X); Port_complex_matrix(Port_Y_data, Port_Y); Port_complex_matrix(Port_Z_data, Port_Z);
    for (int Port_i=1; Port_i<PORT_DIM; Port_i++) for (int Port_j=1; Port_j<PORT_DIM; Port_j++) {
      Port_A[Port_i][Port_j]=(3.0*Port_i-2.0*Port_j)/16.0;
      Port_B[Port_i][Port_j]=(5.0*Port_i+Port_j)/32.0;
      Port_X[Port_i][Port_j]=(dcomplex){Port_A[Port_i][Port_j], (Port_i+2.0*Port_j)/64.0};
      Port_Y[Port_i][Port_j]=(dcomplex){Port_B[Port_i][Port_j], (2.0*Port_i-Port_j)/32.0};
    }
    printf("CASE matmul %s %s 2 3 4\n", Port_trans[Port_a], Port_trans[Port_b]);
    matmul_double_lapack(Port_trans[Port_a], Port_trans[Port_b], 2, 3, 4, Port_A, Port_B, Port_C);
    matmul_dcomplex_lapack(Port_trans[Port_a], Port_trans[Port_b], 2, 3, 4, Port_X, Port_Y, Port_Z);
    Port_print_real("matmul_double", Port_C);
    Port_print_complex("matmul_dcomplex", Port_Z);
    Port_print_real("matmul_A", Port_A); Port_print_real("matmul_B", Port_B);
    Port_print_complex("matmul_X", Port_X); Port_print_complex("matmul_Y", Port_Y);
  }
}

static void Port_band_cases(void)
{
  int Port_orbs[3]={0,2,1}, Port_fnan[3]={0,1,1};
  int Port_natn_data[3][2]={{0,0},{1,2},{2,1}};
  int Port_ncn_data[3][2]={{0,0},{0,1},{0,2}};
  int Port_cells_data[3][4]={{0,0,0,0},{0,1,-1,0},{0,-1,1,0}};
  int *Port_natn[3], *Port_ncn[3], *Port_cells[3];
  double Port_values[3][2][2][2];
  double *Port_orbital_rows[3][2][2], **Port_neighbor_rows[3][2], ***Port_atom_rows[3];
  for (int Port_a=0; Port_a<3; Port_a++) {
    Port_natn[Port_a]=Port_natn_data[Port_a]; Port_ncn[Port_a]=Port_ncn_data[Port_a]; Port_cells[Port_a]=Port_cells_data[Port_a];
    Port_atom_rows[Port_a]=Port_neighbor_rows[Port_a];
    for (int Port_b=0; Port_b<2; Port_b++) {
      Port_neighbor_rows[Port_a][Port_b]=Port_orbital_rows[Port_a][Port_b];
      for (int Port_i=0; Port_i<2; Port_i++) {
        Port_orbital_rows[Port_a][Port_b][Port_i]=Port_values[Port_a][Port_b][Port_i];
        for (int Port_j=0; Port_j<2; Port_j++)
          Port_values[Port_a][Port_b][Port_i][Port_j]=(8.0*Port_a+4.0*Port_b+2.0*Port_i+Port_j)/32.0;
      }
    }
  }
  atomnum=2; Total_NumOrbs=Port_orbs; FNAN=Port_fnan; natn=Port_natn; ncn=Port_ncn; atv_ijk=Port_cells;
  for (int Port_case=0; Port_case<2; Port_case++) {
    dcomplex Port_S_data[PORT_DIM][PORT_DIM], Port_H_data[PORT_DIM][PORT_DIM];
    dcomplex *Port_S[PORT_DIM], *Port_H[PORT_DIM];
    int Port_MP[3]={-99,-99,-99};
    double Port_k1=Port_case*0.125, Port_k2=Port_case*(-0.25), Port_k3=Port_case*0.375;
    Port_complex_matrix(Port_S_data, Port_S); Port_complex_matrix(Port_H_data, Port_H);
    printf("CASE band %d\n", Port_case);
    Overlap_Band(Port_atom_rows, Port_S, Port_MP, Port_k1, Port_k2, Port_k3);
    Port_print_complex("Overlap_Band", Port_S);
    for (int Port_i=0; Port_i<3; Port_i++) printf("I Overlap_MP %d %d\n", Port_i, Port_MP[Port_i]);
    Hamiltonian_Band(Port_atom_rows, Port_H, Port_MP, Port_k1, Port_k2, Port_k3);
    Port_print_complex("Hamiltonian_Band", Port_H);
    for (int Port_i=0; Port_i<3; Port_i++) printf("I Hamiltonian_MP %d %d\n", Port_i, Port_MP[Port_i]);
  }
  atomnum=0; Total_NumOrbs=NULL; FNAN=NULL; natn=NULL; ncn=NULL; atv_ijk=NULL;
}

static void Port_seed_real(double **Port_A)
{
  const double Port_seed[3][3]={{4.0,0.5,-0.25},{0.5,2.0,0.125},{-0.25,0.125,1.0}};
  for (int Port_i=0; Port_i<3; Port_i++) for (int Port_j=0; Port_j<3; Port_j++)
    Port_A[Port_i+1][Port_j+1]=Port_seed[Port_i][Port_j];
}

static void Port_seed_complex(dcomplex **Port_A, int Port_B)
{
  const dcomplex Port_first[3][3]={
    {{4.0,0.0},{0.5,0.125},{-0.25,0.0625}},
    {{0.5,-0.125},{2.0,0.0},{0.125,-0.25}},
    {{-0.25,-0.0625},{0.125,0.25},{1.0,0.0}}};
  const dcomplex Port_second[3][3]={
    {{2.0,0.0},{0.125,0.25},{0.0,0.0}},
    {{0.125,-0.25},{3.0,0.0},{0.0625,0.0}},
    {{0.0,0.0},{0.0625,0.0},{4.0,0.0}}};
  for (int Port_i=0; Port_i<3; Port_i++) for (int Port_j=0; Port_j<3; Port_j++)
    Port_A[Port_i+1][Port_j+1]=Port_B ? Port_second[Port_i][Port_j] : Port_first[Port_i][Port_j];
}

static void Port_lapack_cases(void)
{
  for (int Port_n=1; Port_n<=3; Port_n+=2) {
    double Port_A_data[PORT_DIM][PORT_DIM], *Port_A[PORT_DIM], Port_W[PORT_DIM];
    dcomplex Port_X_data[PORT_DIM][PORT_DIM], Port_Y_data[PORT_DIM][PORT_DIM], Port_Z_data[PORT_DIM][PORT_DIM];
    dcomplex *Port_X[PORT_DIM], *Port_Y[PORT_DIM], *Port_Z[PORT_DIM];
    printf("CASE lapack %d\n", Port_n);
    Port_real_matrix(Port_A_data, Port_A); Port_seed_real(Port_A);
    for (int Port_i=0; Port_i<PORT_DIM; Port_i++) Port_W[Port_i]=-100.0-Port_i;
    Eigen_lapack(Port_A, Port_W, Port_n);
    Port_print_real("Eigen_lapack", Port_A); Port_print_vector("Eigen_lapack_W", Port_W, PORT_DIM);
    Port_complex_matrix(Port_X_data, Port_X); Port_seed_complex(Port_X, 0);
    for (int Port_i=0; Port_i<PORT_DIM; Port_i++) Port_W[Port_i]=-100.0-Port_i;
    EigenBand_lapack(Port_X, Port_W, Port_n);
    Port_print_complex("EigenBand_lapack", Port_X); Port_print_vector("EigenBand_lapack_W", Port_W, PORT_DIM);
    Port_real_matrix(Port_A_data, Port_A); Port_seed_real(Port_A);
    matinv_double_lapack(Port_A, Port_n);
    Port_print_real("matinv_double_lapack", Port_A);
    Port_complex_matrix(Port_X_data, Port_X); Port_seed_complex(Port_X, 0);
    matinv_dcplx_lapack(Port_X, Port_n);
    Port_print_complex("matinv_dcplx_lapack", Port_X);
    for (int Port_method=0; Port_method<2; Port_method++) {
      Port_complex_matrix(Port_X_data, Port_X); Port_seed_complex(Port_X, 0);
      Port_complex_matrix(Port_Y_data, Port_Y); Port_seed_complex(Port_Y, 1);
      for (int Port_i=0; Port_i<PORT_DIM; Port_i++) Port_W[Port_i]=-100.0-Port_i;
      printf("CASE gen_eigval %d %d\n", Port_n, Port_method);
      if (Port_method==0) gen_eigval_herm(Port_X, Port_Y, Port_W, Port_n);
      else gen_eigval_herm_lapack(Port_X, Port_Y, Port_W, Port_n);
      Port_print_complex("gen_eigval_A", Port_X); Port_print_complex("gen_eigval_B", Port_Y);
      Port_print_vector("gen_eigval_W", Port_W, PORT_DIM);
    }
    Port_complex_matrix(Port_X_data, Port_X); Port_seed_complex(Port_X, 0);
    Port_complex_matrix(Port_Y_data, Port_Y); Port_seed_complex(Port_Y, 1);
    Port_complex_matrix(Port_Z_data, Port_Z); Port_seed_complex(Port_Z, 0);
    dcplx_basis_transformation(Port_n, Port_X, Port_Z, Port_Y);
    Port_print_complex("dcplx_basis_transformation", Port_Z);
    Port_print_complex("dcplx_basis_left", Port_X); Port_print_complex("dcplx_basis_right", Port_Y);
  }
  for (int Port_n=1; Port_n<=4; Port_n+=3) {
    dcomplex Port_zp[PORT_DIM], Port_Rp[PORT_DIM];
    for (int Port_i=0; Port_i<PORT_DIM; Port_i++) {
      Port_zp[Port_i]=(dcomplex){-100.0-Port_i,200.0+Port_i};
      Port_Rp[Port_i]=(dcomplex){-300.0-Port_i,400.0+Port_i};
    }
    printf("CASE zero_cfrac %d\n", Port_n);
    zero_cfrac(Port_n, Port_zp, Port_Rp);
    for (int Port_i=0; Port_i<PORT_DIM; Port_i++) {
      Port_double("zero_cfrac_zp", Port_i, 0, Port_zp[Port_i].r);
      Port_double("zero_cfrac_zp", Port_i, 1, Port_zp[Port_i].i);
      Port_double("zero_cfrac_Rp", Port_i, 0, Port_Rp[Port_i].r);
      Port_double("zero_cfrac_Rp", Port_i, 1, Port_Rp[Port_i].i);
    }
  }
}

static void Port_sort_cases(void)
{
  const int Port_sizes[]={0,1,8};
  const int Port_ints[PORT_SORT_DIM]={2,-1,7,0,-1,3,7,1,8,-9};
  const double Port_doubles[PORT_SORT_DIM]={-2.0,4.0,0.0,-0.0,4.0,-3.5,1.25,-2.0,8.0,-9.0};
  for (int Port_size=0; Port_size<3; Port_size++) for (int Port_kind=0; Port_kind<8; Port_kind++) {
    int Port_a[PORT_SORT_DIM], Port_b[PORT_SORT_DIM], Port_c[PORT_SORT_DIM];
    double Port_x[PORT_SORT_DIM], Port_y[PORT_SORT_DIM];
    for (int Port_i=0; Port_i<PORT_SORT_DIM; Port_i++) {
      Port_a[Port_i]=Port_ints[Port_i]; Port_b[Port_i]=100+Port_i; Port_c[Port_i]=200+Port_i;
      Port_x[Port_i]=Port_doubles[Port_i]; Port_y[Port_i]=300.0+Port_i;
    }
    long Port_n=Port_sizes[Port_size];
    printf("CASE sort %d %ld\n", Port_kind, Port_n);
    switch (Port_kind) {
      case 0: qsort_int1(Port_n,Port_a); break;
      case 1: qsort_int(Port_n,Port_a,Port_b); break;
      case 2: qsort_int3(Port_n,Port_a,Port_b,Port_c); break;
      case 3: qsort_double(Port_n,Port_x,Port_y); break;
      case 4: qsort_double_int(Port_n,Port_x,Port_b); break;
      case 5: qsort_double_int2(Port_n,Port_x,Port_b); break;
      case 6: qsort_double3(Port_n,Port_x,Port_b,Port_c); break;
      case 7: qsort_double3B(Port_n,Port_x,Port_b,Port_c); break;
    }
    for (int Port_i=0; Port_i<PORT_SORT_DIM; Port_i++) {
      printf("I sort %d %d %d %d\n", Port_i, Port_a[Port_i], Port_b[Port_i], Port_c[Port_i]);
      Port_double("sort_x",Port_i,0,Port_x[Port_i]); Port_double("sort_y",Port_i,0,Port_y[Port_i]);
    }
  }
  for (int Port_order=-1; Port_order<=1; Port_order++) {
    dlists Port_x={(double)Port_order,11.0}, Port_y={0.0,12.0};
    ilists Port_a={Port_order,11}, Port_b={0,12};
    printf("I comparator %d %d %d %d\n",Port_order,dlists_cmp(&Port_x,&Port_y),dlists_cmp2(&Port_x,&Port_y),ilists_cmp(&Port_a,&Port_b));
  }
  dlists Port_x={-0.0,11.0}, Port_y={0.0,12.0};
  printf("I comparator_zero %d %d\n",dlists_cmp(&Port_x,&Port_y),dlists_cmp2(&Port_x,&Port_y));
}

int Port_jx_helpers(void)
{
  const int Port_points[2][6]={{0,2,5,1,4,8},{3,0,1,4,2,3}};
  for (int Port_case=0; Port_case<2; Port_case++) {
    int Port_ii=-99,Port_ij=-99,Port_ik=-99;
    k_inversion(Port_points[Port_case][0],Port_points[Port_case][1],Port_points[Port_case][2],
                Port_points[Port_case][3],Port_points[Port_case][4],Port_points[Port_case][5],
                &Port_ii,&Port_ij,&Port_ik);
    printf("I k_inversion %d %d %d %d\n",Port_case,Port_ii,Port_ij,Port_ik);
  }
  Port_matmul_cases(); Port_band_cases(); Port_lapack_cases(); Port_sort_cases();
  Port_clock_enabled=1;
  for (int Port_i=0; Port_i<3; Port_i++) {
    double Port_t=-1.0;
    printf("CLOCK_INPUT %d %ld %ld\n",Port_i,(long)Port_clock_inputs[Port_i].tv_sec,(long)Port_clock_inputs[Port_i].tv_usec);
    dtime(&Port_t);
    Port_double("dtime",Port_i,0,Port_t);
  }
  Port_clock_enabled=0;
  if (Port_clock_position!=3) return 95;
  puts("END Port_jx_helpers");
  return 0;
}

#ifdef PORT_JX_HELPERS_MAIN
int main(void) { return Port_jx_helpers(); }
#endif
