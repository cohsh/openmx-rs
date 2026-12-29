/* Shared finite inputs for the standalone-tool functions and states that no
 * original main reaches: rnd of find_Emin/find_Emin2/find_Emin_withS, the
 * find_Emin of find_Emin_withS on fully initialized matrices, the three
 * TRAN_Read readers, the dc helpers (Calc_Scissor_Matrix, Calc_r_VNL_Matrix,
 * Csub, sgn, find_index with generate_combinations/init_independent_components/
 * map_to_independent, test) and the unchanged check_lead main after the
 * observer stores a data path in DFT_DATA_PATH, which check_lead.c never sets.
 *
 * Original build: -DPORT_STANDALONE_ORIGINAL='"<unit>.c"' -DPORT_UNIT_<unit>
 *   -DPORT_STANDALONE_UNIT=<unit> includes the fixed original translation unit
 *   (its main renamed) and calls its own functions and globals.
 * Rust build: the same flags without PORT_STANDALONE_ORIGINAL call the
 *   port_test_<unit>_<name> forwarding probes of the Rust units.
 * Every observation is printed exactly (%a); no tolerance is applied. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef PORT_UNIT_dc
#include <mpi.h>
#endif

#ifdef PORT_STANDALONE_ORIGINAL
#define main Port_original_main
#include PORT_STANDALONE_ORIGINAL
#undef main
#define PORT_F(Port_name) Port_name
#else
#define PORT_CAT_(Port_a, Port_b, Port_c, Port_d) Port_a##Port_b##Port_c##Port_d
#define PORT_CAT(Port_a, Port_b, Port_c, Port_d) PORT_CAT_(Port_a, Port_b, Port_c, Port_d)
#define PORT_F(Port_name) PORT_CAT(port_test_, PORT_STANDALONE_UNIT, _, Port_name)
#if defined(PORT_UNIT_TRAN_Read) || defined(PORT_UNIT_dc)
typedef struct { double r,i; } dcomplex;
#endif
#if defined(PORT_UNIT_find_Emin) || defined(PORT_UNIT_find_Emin2) || defined(PORT_UNIT_find_Emin_withS)
double PORT_F(rnd)(double Port_width);
#endif
#ifdef PORT_UNIT_find_Emin_withS
double PORT_F(find_Emin)(int Port_n, double **Port_a, double **Port_s);
#endif
#ifdef PORT_UNIT_find_Emin0
double PORT_F(find_Emin)(int Port_n, double **Port_a);
#endif
#ifdef PORT_UNIT_chi_symmetry
void PORT_F(generate_combinations)(int Port_p, int Port_start, int Port_depth, int *Port_current,
                                   int ***Port_combo_list, int *Port_combo_count);
void PORT_F(init_independent_components)(int Port_p, int ***Port_out_list, int *Port_out_count);
int PORT_F(equal_indices)(const int *Port_a, const int *Port_b, int Port_p);
int PORT_F(map_to_independent)(int Port_p, const int *Port_idx, int **Port_ind_list, int Port_ind_count);
#endif
#ifdef PORT_UNIT_TRAN_Read
void PORT_F(TRAN_Read_double)(char *Port_str, int Port_n1, int Port_n2, double *Port_a);
void PORT_F(TRAN_Read_dcomplex)(char *Port_str, int Port_n1, int Port_n2, dcomplex *Port_a);
void PORT_F(TRAN_FRead2_binary_double)(FILE *Port_fp, int Port_n1, int Port_n2, double *Port_gc);
#endif
#ifdef PORT_UNIT_check_lead
char *PORT_F(DFT_DATA_PATH)(void);
int PORT_F(main)(int Port_argc, char **Port_argv);
#endif
#ifdef PORT_UNIT_dc
void read_scfout(char *argv[]);
void PORT_F(allocate_free_arrays)(char *Port_mode);
void PORT_F(Calc_Hk_Sk)(dcomplex *Port_Hk, dcomplex *Port_Sk, int Port_spin, double Port_k1, double Port_k2,
                        double Port_k3);
void PORT_F(lapack_zhegvx)(int Port_N, dcomplex *Port_A, dcomplex *Port_B, dcomplex *Port_Z, double *Port_W);
void PORT_F(Calc_Scissor_Matrix)(int Port_spin, double Port_k1, double Port_k2, double Port_k3,
                                 double Port_scissor, dcomplex *Port_WF, dcomplex **Port_SCI);
void PORT_F(Calc_r_VNL_Matrix)(int Port_spin, double Port_k1, double Port_k2, double Port_k3,
                               dcomplex *Port_WF, dcomplex **Port_SCI, dcomplex **Port_r_VNL);
dcomplex PORT_F(Csub)(dcomplex Port_a, dcomplex Port_b);
double PORT_F(sgn)(double Port_nu);
int PORT_F(find_index)(int Port_p, int *Port_list, int Port_xyz, int ***Port_independent_list,
                       int *Port_independent_count);
int PORT_F(test)(void);
void PORT_F(generate_combinations)(int Port_p, int Port_start, int Port_depth, int *Port_current,
                                   int ***Port_combo_list, int *Port_combo_count);
void PORT_F(init_independent_components)(int Port_p, int ***Port_out_list, int *Port_out_count);
int PORT_F(map_to_independent)(int Port_p, const int *Port_idx, int **Port_ind_list, int Port_ind_count);
int *PORT_F(MatDim)(void);
#endif
#endif

#ifdef PORT_STANDALONE_ORIGINAL
#define PORT_G_MatDim (MatDim)
#ifdef PORT_UNIT_check_lead
#define PORT_DFT_DATA_PATH ((char *)DFT_DATA_PATH)
#define PORT_CHECK_LEAD_MAIN Port_original_main
#endif
#else
#define PORT_G_MatDim (*PORT_F(MatDim)())
#define PORT_DFT_DATA_PATH (PORT_F(DFT_DATA_PATH)())
#define PORT_CHECK_LEAD_MAIN PORT_F(main)
#endif

int Port_standalone_tools_helpers(int Port_argc, char **Port_argv);

#if defined(PORT_UNIT_find_Emin) || defined(PORT_UNIT_find_Emin2) || defined(PORT_UNIT_find_Emin_withS)
static void Port_rnd_sequence(void)
{
  /* Widths below, near and above RAND_MAX: the halving loop runs 0..31 times. */
  static const double Port_widths[] = {1.0, 0.1, 0.5, 0.01, 1.0e-10, 7.5, 1.0e9, 2.0e9, 3.0e9};
  int Port_i, Port_k;
  for (Port_i = 0; Port_i < (int)(sizeof(Port_widths)/sizeof(Port_widths[0])); Port_i++){
    for (Port_k = 0; Port_k < 4; Port_k++){
      printf("rnd(%a) = %a\n", Port_widths[Port_i], PORT_F(rnd)(Port_widths[Port_i]));
    }
  }
}
#endif

#ifdef PORT_UNIT_find_Emin_withS
static double **Port_matrix(int Port_n)
{
  int Port_i, Port_j;
  double **Port_m = (double**)malloc(sizeof(double*)*(Port_n+3));
  for (Port_i = 0; Port_i < Port_n+3; Port_i++){
    Port_m[Port_i] = (double*)malloc(sizeof(double)*(Port_n+3));
    for (Port_j = 0; Port_j < Port_n+3; Port_j++) Port_m[Port_i][Port_j] = 0.0;
  }
  return Port_m;
}
#endif

#ifdef PORT_UNIT_TRAN_Read
static void Port_print_doubles(const char *Port_label, double *Port_a, int Port_count)
{
  int Port_i;
  for (Port_i = 0; Port_i < Port_count; Port_i++) printf("%s[%d] = %a\n", Port_label, Port_i, Port_a[Port_i]);
}
#endif

#if defined(PORT_UNIT_dc) || defined(PORT_UNIT_chi_symmetry)
static void Port_print_list(const char *Port_label, int Port_p, int **Port_list, int Port_count)
{
  int Port_i, Port_j;
  printf("%s p=%d count=%d\n", Port_label, Port_p, Port_count);
  for (Port_i = 0; Port_i < Port_count; Port_i++){
    printf("  [%d]", Port_i);
    for (Port_j = 0; Port_j < Port_p; Port_j++) printf(" %d", Port_list[Port_i][Port_j]);
    printf("\n");
  }
}
#endif

#ifdef PORT_UNIT_dc
static void Port_print_matrix(const char *Port_label, int Port_index, dcomplex *Port_m, int Port_count)
{
  int Port_i;
  for (Port_i = 0; Port_i < Port_count; Port_i++){
    printf("%s[%d][%d] = %a %a\n", Port_label, Port_index, Port_i, Port_m[Port_i].r, Port_m[Port_i].i);
  }
}
#endif

int Port_standalone_tools_helpers(int Port_argc, char **Port_argv)
{
  if (Port_argc < 2){
    fprintf(stderr, "usage: %s <case> ...\n", Port_argv[0]);
    return 2;
  }

#if defined(PORT_UNIT_find_Emin) || defined(PORT_UNIT_find_Emin2)
  if (strcmp(Port_argv[1], "rnd") == 0){
    Port_rnd_sequence();
    return 0;
  }
#endif

#ifdef PORT_UNIT_find_Emin_withS
  if (strcmp(Port_argv[1], "rnd") == 0){
    Port_rnd_sequence();
    return 0;
  }
  if (strcmp(Port_argv[1], "defined3") == 0){
    /* The original main's 3x3 values with every element of the n+3 rows defined. */
    double **Port_a = Port_matrix(10), **Port_s = Port_matrix(10);
    Port_a[1][1] = 1.0;  Port_a[1][2] = 1.0;  Port_a[2][1] = 1.0;  Port_a[2][2] =-1.0;
    Port_a[2][3] = 0.5;  Port_a[3][2] = 0.5;  Port_a[3][3] =-0.5;
    Port_s[1][1] = 1.0;  Port_s[1][2] = 0.1;  Port_s[2][1] = 0.1;  Port_s[2][2] = 1.0;
    Port_s[2][3] = 0.2;  Port_s[3][2] = 0.2;  Port_s[3][3] = 1.0;
    printf("Emin=%a\n", PORT_F(find_Emin)(3, Port_a, Port_s));
    return 0;
  }
  if (strcmp(Port_argv[1], "random10") == 0){
    /* The initialization that the original main keeps after its exit(0). */
    int Port_n = 10, Port_i, Port_j;
    double **Port_a = Port_matrix(Port_n), **Port_s = Port_matrix(Port_n);
    for (Port_i = 1; Port_i <= Port_n; Port_i++){
      for (Port_j = Port_i; Port_j <= Port_n; Port_j++){
        Port_a[Port_i][Port_j] = PORT_F(rnd)(1.0);
        Port_a[Port_j][Port_i] = Port_a[Port_i][Port_j];
      }
    }
    for (Port_i = 1; Port_i <= Port_n; Port_i++){
      Port_s[Port_i][Port_i] = 1.0;
      for (Port_j = Port_i+1; Port_j <= Port_n; Port_j++){
        Port_s[Port_i][Port_j] = PORT_F(rnd)(0.1);
        Port_s[Port_j][Port_i] = Port_s[Port_i][Port_j];
      }
    }
    printf("Emin=%a\n", PORT_F(find_Emin)(Port_n, Port_a, Port_s));
    return 0;
  }
#endif

#ifdef PORT_UNIT_find_Emin0
  if (strcmp(Port_argv[1], "nummax") == 0){
    /* Shifted eigenvalues -1 and -(1-1e-5): the Rayleigh quotient still changes by
       about 1e-6 per iteration at num=31000, so the loop ends by nummax. */
    int Port_n = 2, Port_i, Port_j;
    double **Port_a = (double**)malloc(sizeof(double*)*(Port_n+1));
    for (Port_i = 0; Port_i <= Port_n; Port_i++){
      Port_a[Port_i] = (double*)malloc(sizeof(double)*(Port_n+1));
      for (Port_j = 0; Port_j <= Port_n; Port_j++) Port_a[Port_i][Port_j] = 0.0;
    }
    Port_a[1][1] = 34.0;
    Port_a[2][2] = 34.00001;
    printf("Emin=%a\n", PORT_F(find_Emin)(Port_n, Port_a));
    printf("a[1][1]=%a a[2][2]=%a\n", Port_a[1][1], Port_a[2][2]);
    return 0;
  }
#endif

#ifdef PORT_UNIT_chi_symmetry
  if (strcmp(Port_argv[1], "helpers") == 0){
    int **Port_lists[5], Port_counts[5], Port_p, Port_code, Port_k, Port_idx[4], Port_current[4], Port_combo_count;
    int **Port_combo_list;
    static const int Port_x[] = {0, 1, 2, 2}, Port_y[] = {0, 1, 2, 1};
    for (Port_p = 0; Port_p <= 4; Port_p++){
      PORT_F(init_independent_components)(Port_p, &Port_lists[Port_p], &Port_counts[Port_p]);
      Port_print_list("init_independent_components", Port_p, Port_lists[Port_p], Port_counts[Port_p]);
    }
    Port_combo_list = NULL;
    Port_combo_count = 0;
    Port_current[0] = 2;
    PORT_F(generate_combinations)(4, 1, 1, Port_current, &Port_combo_list, &Port_combo_count);
    Port_print_list("generate_combinations(4,1,1)", 4, Port_combo_list, Port_combo_count);
    for (Port_p = 0; Port_p <= 4; Port_p++){
      printf("equal_indices p=%d -> %d\n", Port_p, PORT_F(equal_indices)(Port_x, Port_y, Port_p));
    }
    for (Port_p = 1; Port_p <= 4; Port_p++){
      int Port_total = 1;
      for (Port_k = 0; Port_k < Port_p; Port_k++) Port_total *= 3;
      for (Port_code = 0; Port_code < Port_total; Port_code++){
        int Port_c = Port_code;
        for (Port_k = 0; Port_k < Port_p; Port_k++){ Port_idx[Port_k] = Port_c % 3; Port_c /= 3; }
        printf("map_to_independent p=%d idx=", Port_p);
        for (Port_k = 0; Port_k < Port_p; Port_k++) printf("%d", Port_idx[Port_k]);
        printf(" -> %d\n", PORT_F(map_to_independent)(Port_p, Port_idx, Port_lists[Port_p], Port_counts[Port_p]));
      }
    }
    /* An index outside the generated range is not found (-1). */
    Port_idx[0] = 3;
    printf("map_to_independent p=1 idx=3 -> %d\n", PORT_F(map_to_independent)(1, Port_idx, Port_lists[1], Port_counts[1]));
    return 0;
  }
#endif

#ifdef PORT_UNIT_TRAN_Read
  if (strcmp(Port_argv[1], "text") == 0 && Port_argc == 5){
    int Port_n1 = atoi(Port_argv[3]), Port_n2 = atoi(Port_argv[4]), Port_i, Port_count;
    double *Port_a;
    dcomplex *Port_c;
    Port_count = Port_n1*Port_n2 > 0 ? Port_n1*Port_n2 : 0;
    Port_a = (double*)malloc(sizeof(double)*(Port_count+1));
    Port_c = (dcomplex*)malloc(sizeof(dcomplex)*(Port_count+1));
    for (Port_i = 0; Port_i < Port_count+1; Port_i++){
      Port_a[Port_i] = -7.5;  Port_c[Port_i].r = -7.5;  Port_c[Port_i].i = 6.25;
    }
    PORT_F(TRAN_Read_double)(Port_argv[2], Port_n1, Port_n2, Port_a);
    Port_print_doubles("a", Port_a, Port_count+1);
    PORT_F(TRAN_Read_dcomplex)(Port_argv[2], Port_n1, Port_n2, Port_c);
    for (Port_i = 0; Port_i < Port_count+1; Port_i++){
      printf("c[%d] = %a %a\n", Port_i, Port_c[Port_i].r, Port_c[Port_i].i);
    }
    fflush(stdout);
    return 0;
  }
  if (strcmp(Port_argv[1], "binary") == 0 && Port_argc == 5){
    int Port_n1 = atoi(Port_argv[3]), Port_n2 = atoi(Port_argv[4]), Port_i;
    double *Port_gc = (double*)malloc(sizeof(double)*(Port_n1*Port_n2+1));
    FILE *Port_fp = fopen(Port_argv[2], "rb");
    if (Port_fp == NULL){
      printf("observer: cannot open %s\n", Port_argv[2]);
      return 3;
    }
    for (Port_i = 0; Port_i < Port_n1*Port_n2+1; Port_i++) Port_gc[Port_i] = -7.5;
    fflush(stdout);
    PORT_F(TRAN_FRead2_binary_double)(Port_fp, Port_n1, Port_n2, Port_gc);
    Port_print_doubles("gc", Port_gc, Port_n1*Port_n2+1);
    fclose(Port_fp);
    return 0;
  }
#endif

#ifdef PORT_UNIT_check_lead
  if (strcmp(Port_argv[1], "main") == 0 && Port_argc == 4){
    /* argv: main <DFT_DATA_PATH> <input file>; the original main reads argv[1]. */
    char *Port_main_argv[3];
    strcpy(PORT_DFT_DATA_PATH, Port_argv[2]);
    Port_main_argv[0] = Port_argv[0];
    Port_main_argv[1] = Port_argv[3];
    Port_main_argv[2] = NULL;
    /* The original main has no return statement: only the real main returns 0
       at its closing brace (C99), so the renamed C copy's value is not used.
       Its exit(0)/exit(1) diagnostics remain observable as the exit code. */
    PORT_CHECK_LEAD_MAIN(2, Port_main_argv);
    return 0;
  }
#endif

#ifdef PORT_UNIT_dc
  if (strcmp(Port_argv[1], "scissor") == 0 && Port_argc == 8){
    /* argv: scissor <scfout> <spin> <k1> <k2> <k3> <scissor in Hartree> */
    char *Port_reader_argv[3];
    int Port_spin = atoi(Port_argv[3]), Port_n, Port_i;
    double Port_k1 = strtod(Port_argv[4], NULL), Port_k2 = strtod(Port_argv[5], NULL);
    double Port_k3 = strtod(Port_argv[6], NULL), Port_scissor = strtod(Port_argv[7], NULL);
    dcomplex *Port_Hk, *Port_Sk, *Port_WF, *Port_SCI[4], *Port_r_VNL[3];
    double *Port_eval;
    MPI_Init(&Port_argc, &Port_argv);
    Port_reader_argv[0] = Port_argv[0];
    Port_reader_argv[1] = Port_argv[2];
    Port_reader_argv[2] = NULL;
    read_scfout(Port_reader_argv);
    PORT_F(allocate_free_arrays)("allocate");
    Port_n = PORT_G_MatDim;
    printf("MatDim=%d\n", Port_n);
    Port_Hk = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
    Port_Sk = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
    Port_WF = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
    Port_eval = (double*)malloc(sizeof(double)*Port_n);
    PORT_F(Calc_Hk_Sk)(Port_Hk, Port_Sk, Port_spin, Port_k1, Port_k2, Port_k3);
    PORT_F(lapack_zhegvx)(Port_n, Port_Hk, Port_Sk, Port_WF, Port_eval);
    for (Port_i = 0; Port_i < Port_n; Port_i++) printf("eval[%d] = %a\n", Port_i, Port_eval[Port_i]);
    for (Port_i = 0; Port_i < 4; Port_i++) Port_SCI[Port_i] = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
    for (Port_i = 0; Port_i < 3; Port_i++) Port_r_VNL[Port_i] = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
    PORT_F(Calc_Scissor_Matrix)(Port_spin, Port_k1, Port_k2, Port_k3, Port_scissor, Port_WF, Port_SCI);
    for (Port_i = 0; Port_i < 4; Port_i++) Port_print_matrix("SCI", Port_i, Port_SCI[Port_i], Port_n*Port_n);
    PORT_F(Calc_r_VNL_Matrix)(Port_spin, Port_k1, Port_k2, Port_k3, Port_WF, Port_SCI, Port_r_VNL);
    for (Port_i = 0; Port_i < 3; Port_i++) Port_print_matrix("r_VNL", Port_i, Port_r_VNL[Port_i], Port_n*Port_n);
    fflush(stdout);
    MPI_Finalize();
    return 0;
  }
  if (strcmp(Port_argv[1], "combinatorics") == 0){
    int **Port_lists[5], Port_counts[5], Port_p, Port_code, Port_xyz, Port_k, Port_m;
    int Port_idx[4], Port_current[4], Port_combo_count;
    int **Port_combo_list;
    for (Port_p = 0; Port_p <= 4; Port_p++){
      PORT_F(init_independent_components)(Port_p, &Port_lists[Port_p], &Port_counts[Port_p]);
      Port_print_list("init_independent_components", Port_p, Port_lists[Port_p], Port_counts[Port_p]);
    }
    /* A direct call from a nonzero start and depth. */
    Port_combo_list = NULL;
    Port_combo_count = 0;
    Port_current[0] = 1;
    PORT_F(generate_combinations)(3, 1, 1, Port_current, &Port_combo_list, &Port_combo_count);
    Port_print_list("generate_combinations(3,1,1)", 3, Port_combo_list, Port_combo_count);
    for (Port_p = 1; Port_p <= 4; Port_p++){
      int Port_total = 1;
      for (Port_k = 0; Port_k < Port_p; Port_k++) Port_total *= 3;
      for (Port_code = 0; Port_code < Port_total; Port_code++){
        int Port_c = Port_code;
        for (Port_k = 0; Port_k < Port_p; Port_k++){ Port_idx[Port_k] = Port_c % 3; Port_c /= 3; }
        printf("map_to_independent p=%d idx=", Port_p);
        for (Port_k = 0; Port_k < Port_p; Port_k++) printf("%d", Port_idx[Port_k]);
        printf(" -> %d\n", PORT_F(map_to_independent)(Port_p, Port_idx, Port_lists[Port_p], Port_counts[Port_p]));
        for (Port_xyz = 0; Port_xyz <= 3; Port_xyz++){
          printf("find_index p=%d xyz=%d -> %d\n", Port_p, Port_xyz,
                 PORT_F(find_index)(Port_p, Port_idx, Port_xyz, Port_lists, Port_counts));
        }
      }
    }
    Port_m = PORT_F(find_index)(0, Port_idx, 0, Port_lists, Port_counts);
    printf("find_index p=0 -> %d\n", Port_m);
    printf("test() = %d\n", PORT_F(test)());
    fflush(stdout);
    return 0;
  }
  if (strcmp(Port_argv[1], "complex") == 0){
    static const double Port_values[] = {0.0, -0.0, 1.5, -2.25, 1.0e-300, -1.0e300, 3.0e-320};
    int Port_i, Port_j, Port_count = (int)(sizeof(Port_values)/sizeof(Port_values[0]));
    for (Port_i = 0; Port_i < Port_count; Port_i++){
      printf("sgn(%a) = %a\n", Port_values[Port_i], PORT_F(sgn)(Port_values[Port_i]));
      for (Port_j = 0; Port_j < Port_count; Port_j++){
        dcomplex Port_a = {Port_values[Port_i], Port_values[Port_j]};
        dcomplex Port_b = {Port_values[Port_j], -Port_values[Port_i]};
        dcomplex Port_c = PORT_F(Csub)(Port_a, Port_b);
        printf("Csub(%a,%a) = %a %a\n", Port_values[Port_i], Port_values[Port_j], Port_c.r, Port_c.i);
      }
    }
    return 0;
  }
#endif

  fprintf(stderr, "unknown case %s\n", Port_argv[1]);
  return 2;
}

#ifdef PORT_STANDALONE_ORIGINAL
int main(int Port_argc, char **Port_argv)
{
  return Port_standalone_tools_helpers(Port_argc, Port_argv);
}
#endif

#ifdef PORT_TRAN_PRODUCER
/* Input producer only (not a compared program): the original
 * TRAN_FPrint2_binary_double of the fixed source/TRAN_Print.c writes the binary
 * matrices that both TRAN_FRead2_binary_double builds then read.
 * argv: <output> <n1> <n2> <values file> <zero columns as a 0/1 string>.
 * The comparator derives the two defined exit(0) diagnostics by editing the
 * header size or one column index of such a file. */
#include "TRAN_Print.c"
int main(int Port_argc, char **Port_argv)
{
  int Port_n1, Port_n2, Port_i, Port_j, Port_k = 0;
  double *Port_gc, Port_value;
  FILE *Port_values, *Port_fp;
  if (Port_argc != 6) return 2;
  Port_n1 = atoi(Port_argv[2]);
  Port_n2 = atoi(Port_argv[3]);
  Port_gc = (double*)malloc(sizeof(double)*Port_n1*Port_n2);
  Port_values = fopen(Port_argv[4], "r");
  if (Port_values == NULL || (int)strlen(Port_argv[5]) != Port_n2) return 3;
  for (Port_j = 0; Port_j < Port_n2; Port_j++){
    for (Port_i = 0; Port_i < Port_n1; Port_i++){
      if (fscanf(Port_values, "%lf", &Port_value) != 1) return 4;
      /* Column j stays zero when requested; otherwise keep the real value, with
         leading/trailing zero runs so that i0..i1 covers a strict sub-range. */
      if (Port_argv[5][Port_j] == '1' || (Port_j % 2 == 1 && (Port_i == 0 || Port_i == Port_n1-1)))
        Port_gc[Port_j*Port_n1+Port_i] = 0.0;
      else
        Port_gc[Port_j*Port_n1+Port_i] = Port_value;
      Port_k++;
    }
  }
  fclose(Port_values);
  Port_fp = fopen(Port_argv[1], "wb");
  if (Port_fp == NULL) return 5;
  TRAN_FPrint2_binary_double(Port_fp, Port_n1, Port_n2, Port_gc);
  fclose(Port_fp);
  free(Port_gc);
  return 0;
}
#endif
