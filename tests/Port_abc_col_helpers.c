/* Shared observer for the abc_col functions that no original main reaches.
 *
 * Each original abc_col-vN main fixes job_id and the k mesh, so the other
 * job branches and several helpers are never executed by the program. This
 * observer repeats the original main sequence (MPI_Init, Nk1-3/job_id,
 * read_scfout, allocate_free_arrays, Set_Kpoints or v1's
 * Calc_Projection_Functions, one job, free, MPI_Finalize) for a selected job
 * and mesh, and calls the helpers that no job reaches on matrices built from
 * the SCFOUT (lapack_zheevx/dsyevx, Calc_Inverse_SVD,
 * Calc_Momentum_Matrix_CCLee, Check_Anti_Hermiticity, Cadd/Cmul/Csub, sgn,
 * func_HG_eta, v2's Calc_Guiding_Functions_1_2/Calc_FR_1_2, Complex) and, for
 * v5/v6, fread_A/fread_rho (called only by the never-executed statements after
 * an unconditional exit(0) of pth_Harmonic_Generation) and fact (called only
 * inside an original `if (0)` block), with their file diagnostics.
 *
 * Original build: -DPORT_ABC_COL_ORIGINAL='"abc_col-vN.c"' -DPORT_ABC_COL_VERSION=N
 *   includes the fixed original translation unit (its main renamed) and calls
 *   its own functions and globals; link with the original read_scfout.o.
 * Rust build: -DPORT_ABC_COL_VERSION=N asks Port_abc_col_address of
 *   runtime/abc_col/examples/Port_abc_col_helpers.rs for each of them by name.
 * Every helper observation is printed exactly (%a); no tolerance is applied.
 * v2 job 2 and all calls of Calc_FR_1(_2), including leaf, need odd meshes. They index
 * FR[l+Nk/2] for |l|<=Nk/2 in arrays of extent Nk (an even Nk overruns them in
 * the original). Jobs 1, 5 and 6 do not call them. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
#include <mpi.h>

#ifdef PORT_ABC_COL_ORIGINAL
#define main Port_original_main
#include PORT_ABC_COL_ORIGINAL
#undef main
#define PORT(Port_name) Port_name
#else
typedef struct { double r,i; } dcomplex;
extern int SpinP_switch;
void read_scfout(char *argv[]);
const void *Port_abc_col_address(int Port_version, const char *Port_name);
#define PORT(Port_name) (*(__typeof__(Port_name)*)Port_abc_col_address(PORT_ABC_COL_VERSION, #Port_name))
/* The original declarations: PORT takes nothing but the types from them. */
extern int Nk1, Nk2, Nk3, MatDim, No[2], Nuo[2], Nomax, Nuomax;
extern double **PF1, **PF2;
void allocate_free_arrays(char *mode);
dcomplex Complex(double re, double im);
void Calc_Hk_Sk(dcomplex *Hk, dcomplex *Sk, int spin, double k1, double k2, double k3);
void lapack_zheevx(int N, dcomplex *A, dcomplex *WF, double *W);
void Dispersion_Berry_Connections(void);
void Polarization(void);
void SHG(void);
#if PORT_ABC_COL_VERSION == 1
void Calc_Projection_Functions(double **PF1, double **PF2);
#else
extern int job_id;
extern double *****FR1, *****FR2;
void Set_Kpoints(void);
void Chern_Number(void);
void Linear_Opt_Conductivity(void);
void Linear_Opt_Conductivity_Berry_Connection(void);
void lapack_zhegvx(int N, dcomplex *A, dcomplex *B, dcomplex *Z, double *W);
void lapack_dsyevx(int N, int IL, int IU, double *A, double *WF, double *W);
void Calc_Inverse_SVD(int n, dcomplex *A);
void Calc_Momentum_Matrix_CCLee(int spin, double k1, double k2, double k3, dcomplex *WF, double *eval, dcomplex **P);
void Calc_Guiding_Functions_1_2(double **PF1, double **PF2);
void Calc_FR_1_2(double **PF1, double **PF2);
dcomplex Cadd(dcomplex a, dcomplex b);
dcomplex Cmul(dcomplex a, dcomplex b);
#endif
#if PORT_ABC_COL_VERSION >= 3
void Calc_A11_A12_A21_A22(int spin, double k1, double k2, double k3, dcomplex *WF, double *eval, double **PF1, double **PF2,
                          dcomplex ***A11, dcomplex ***A12, dcomplex ***A21, dcomplex ***A22);
void Check_Anti_Hermiticity(int spin, dcomplex ***A11, dcomplex ***A12, dcomplex ***A21, dcomplex ***A22);
#endif
#if PORT_ABC_COL_VERSION >= 5
double fread_A(char filename[], int spin, int ki, int kj, int kk, dcomplex *Afull);
double fread_rho(char filename[], int p, int I, int spin, int ki, int kj, int kk, dcomplex *rho);
double fwrite_rho(char filename[], int p, int I, int spin, int ki, int kj, int kk, dcomplex *rho);
void pth_Harmonic_Generation(int pth);
void pth_Harmonic_Generation_chi(int pth);
void pth_Harmonic_Generation_sigma(int pth);
dcomplex Csub(dcomplex a, dcomplex b);
double sgn(double nu);
int fact(int N);
void init_independent_components(int p, int ***out_list, int *out_count);
int map_to_independent(int p, const int *idx, int **ind_list, int ind_count);
int find_index(int p, int *list, int xyz, int ***independent_list, int *independent_count);
int remove_files_in_dir(const char *dirpath, int *removed_count);
#endif
#if PORT_ABC_COL_VERSION == 6
double func_HG_eta(int p, double og, double gap);
#endif
#endif

static void Port_value(const char *Port_label, int Port_i, int Port_j, double Port_x)
{
  printf("%s %d %d %a\n", Port_label, Port_i, Port_j, Port_x);
}

static void Port_real(const char *Port_label, int Port_n, const double *Port_x)
{
  for (int Port_i=0; Port_i<Port_n; Port_i++) Port_value(Port_label, Port_i, 0, Port_x[Port_i]);
}

static void Port_complex(const char *Port_label, int Port_n, const dcomplex *Port_a)
{
  for (int Port_i=0; Port_i<Port_n; Port_i++) {
    printf("%s %d %a %a\n", Port_label, Port_i, Port_a[Port_i].r, Port_a[Port_i].i);
  }
}

#if PORT_ABC_COL_VERSION >= 5
static void Port_text(const char *Port_name, const char *Port_line)
{
  FILE *Port_fp = fopen(Port_name, "w");
  fputs(Port_line, Port_fp);
  fclose(Port_fp);
}
#endif

/* Visit every allocated FR block in leaf output order, including the points
 * omitted from the reduced k mesh by Set_Kpoints. */
#define PORT_FOR_EACH_FR(Port_a, Port_b, Port_c) \
  for (int Port_a=0, Port_na=PORT(Nk1); Port_a<Port_na; Port_a++) \
    for (int Port_b=0, Port_nb=PORT(Nk2); Port_b<Port_nb; Port_b++) \
      for (int Port_c=0, Port_nc=PORT(Nk3); Port_c<Port_nc; Port_c++)

/* The original main sequence up to the job dispatch. */
static void Port_setup(char *Port_program, char *Port_scfout, int Port_job, int Port_n1, int Port_n2,
                       int Port_n3)
{
  char *Port_argv[3] = {Port_program, Port_scfout, NULL};
#if PORT_ABC_COL_VERSION >= 5
  /* The pth functions (9/10/11) run with the original job_id 8 of main's
   * pth-order dispatch, so Set_Kpoints takes the same full-mesh branch. */
  PORT(job_id) = Port_job >= 9 ? 8 : Port_job;
#elif PORT_ABC_COL_VERSION >= 2
  PORT(job_id) = Port_job;
#else
  (void)Port_job;
#endif
  PORT(Nk1) = Port_n1;
  PORT(Nk2) = Port_n2;
  PORT(Nk3) = Port_n3;
  read_scfout(Port_argv);
  PORT(allocate_free_arrays)("allocate");
#if PORT_ABC_COL_VERSION == 1
  PORT(Calc_Projection_Functions)(PORT(PF1), PORT(PF2));
#else
  PORT(Set_Kpoints)();
#endif
#if PORT_ABC_COL_VERSION == 2
  /* Give C and Rust the same bytes where v2 reads unwritten inputs.
   * The baseline and heap255 use zero. Only heap165 uses 0x5a. */
  if (Port_job==2 || Port_job==7) {
    const char *Port_perturb = getenv("MALLOC_PERTURB_");
    const int Port_byte = Port_perturb && !strcmp(Port_perturb, "165") ? 0x5a : 0;
    const size_t Port_column_bytes = sizeof(double)*PORT(MatDim);
    if (Port_job==2) {
      /* Dispersion fixes spin=0. Calc_ABC_A11 ignores its PF1 argument. */
      double ****Port_FR1 = PORT(FR1)[0];
      const size_t Port_bytes = Port_column_bytes*PORT(No)[0];
      PORT_FOR_EACH_FR(Port_a, Port_b, Port_c) {
        memset(Port_FR1[Port_a][Port_b][Port_c], Port_byte, Port_bytes);
      }
    }
    else {
      /* SHG calls Calc_ABC_Full with the occupied and unoccupied columns. */
      for (int Port_spin=0; Port_spin<=SpinP_switch; Port_spin++) {
        memset(PORT(PF1)[Port_spin], Port_byte, Port_column_bytes*PORT(No)[Port_spin]);
        memset(PORT(PF2)[Port_spin], Port_byte, Port_column_bytes*PORT(Nuo)[Port_spin]);
      }
    }
  }
#endif
}

/* job: the original dispatch of main for another job_id (v1: 2 Dispersion,
 * 4 Polarization, 7 SHG; v5 8: pth_Harmonic_Generation(2), v6 8:
 * pth_Harmonic_Generation_sigma(2), as in each main), and 9/10/11 for
 * pth_Harmonic_Generation / _chi / _sigma(pth) of v5/v6 with job_id 8. */
static int Port_job(int Port_id, int Port_pth)
{
  (void)Port_pth;
#if PORT_ABC_COL_VERSION == 1
  if (Port_id==2) PORT(Dispersion_Berry_Connections)();
  else if (Port_id==4) PORT(Polarization)();
  else if (Port_id==7) PORT(SHG)();
  else return 0;
#else
  if (Port_id==1) PORT(Chern_Number)();
  else if (Port_id==2) PORT(Dispersion_Berry_Connections)();
  else if (Port_id==3) ;
  else if (Port_id==4) PORT(Polarization)();
  else if (Port_id==5) PORT(Linear_Opt_Conductivity)();
  else if (Port_id==6) PORT(Linear_Opt_Conductivity_Berry_Connection)();
  else if (Port_id==7) PORT(SHG)();
#if PORT_ABC_COL_VERSION == 5
  else if (Port_id==8) PORT(pth_Harmonic_Generation)(2);
#endif
#if PORT_ABC_COL_VERSION == 6
  else if (Port_id==8) PORT(pth_Harmonic_Generation_sigma)(2);
#endif
#if PORT_ABC_COL_VERSION >= 5
  else if (Port_id==9) PORT(pth_Harmonic_Generation)(Port_pth);
  else if (Port_id==10) PORT(pth_Harmonic_Generation_chi)(Port_pth);
  else if (Port_id==11) PORT(pth_Harmonic_Generation_sigma)(Port_pth);
#endif
  else return 0;
#endif
  return 1;
}

static const double Port_k[3][3] = {{0.0, 0.0, 0.0}, {0.125, -0.25, 0.375}, {0.3125, 0.0625, -0.4375}};

/* leaf: helpers that no original job reaches, on the SCFOUT matrices. */
static void Port_leaf(void)
{
  int Port_n = PORT(MatDim);
  dcomplex *Port_Hk = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
  dcomplex *Port_Sk = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
  dcomplex *Port_WF = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
  double *Port_W = (double*)malloc(sizeof(double)*Port_n);
  printf("leaf MatDim=%d SpinP_switch=%d\n", Port_n, SpinP_switch);
  for (int Port_spin=0; Port_spin<=SpinP_switch; Port_spin++) {
    for (int Port_q=0; Port_q<3; Port_q++) {
      double Port_k1 = Port_k[Port_q][0], Port_k2 = Port_k[Port_q][1], Port_k3 = Port_k[Port_q][2];
      printf("leaf spin=%d k=%d\n", Port_spin, Port_q);
      /* lapack_zheevx on H(k) (never called by an original job). */
      PORT(Calc_Hk_Sk)(Port_Hk, Port_Sk, Port_spin, Port_k1, Port_k2, Port_k3);
      PORT(lapack_zheevx)(Port_n, Port_Hk, Port_WF, Port_W);
      Port_real("zheevx.W", Port_n, Port_W);
      Port_complex("zheevx.WF", Port_n*Port_n, Port_WF);
#if PORT_ABC_COL_VERSION >= 2
      /* lapack_dsyevx on the symmetric Re S(k), lowest No[spin] states. */
      PORT(Calc_Hk_Sk)(Port_Hk, Port_Sk, Port_spin, Port_k1, Port_k2, Port_k3);
      {
        double *Port_A = (double*)malloc(sizeof(double)*Port_n*Port_n);
        double *Port_Z = (double*)malloc(sizeof(double)*Port_n*Port_n);
        int Port_IU = PORT(No)[Port_spin];
        for (int Port_i=0; Port_i<Port_n*Port_n; Port_i++) { Port_A[Port_i] = Port_Sk[Port_i].r; Port_Z[Port_i] = 0.0; }
        PORT(lapack_dsyevx)(Port_n, 1, Port_IU, Port_A, Port_Z, Port_W);
        Port_real("dsyevx.W", Port_IU, Port_W);
        Port_real("dsyevx.WF", Port_n*Port_IU, Port_Z);
        free(Port_A);
        free(Port_Z);
      }
      /* Calc_Inverse_SVD of S(k). */
      {
        dcomplex *Port_A = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
        memcpy(Port_A, Port_Sk, sizeof(dcomplex)*Port_n*Port_n);
        PORT(Calc_Inverse_SVD)(Port_n, Port_A);
        Port_complex("InverseSVD", Port_n*Port_n, Port_A);
        free(Port_A);
      }
      /* Calc_Momentum_Matrix_CCLee after the original H(k)/S(k) eigenproblem. */
      {
        dcomplex *Port_P[3];
        for (int Port_i=0; Port_i<3; Port_i++) Port_P[Port_i] = (dcomplex*)calloc((size_t)Port_n*Port_n, sizeof(dcomplex));
        PORT(Calc_Hk_Sk)(Port_Hk, Port_Sk, Port_spin, Port_k1, Port_k2, Port_k3);
        PORT(lapack_zhegvx)(Port_n, Port_Hk, Port_Sk, Port_WF, Port_W);
        PORT(Calc_Momentum_Matrix_CCLee)(Port_spin, Port_k1, Port_k2, Port_k3, Port_WF, Port_W, Port_P);
        for (int Port_i=0; Port_i<3; Port_i++) {
          char Port_label[16];
          snprintf(Port_label, sizeof(Port_label), "CCLee.P%d", Port_i);
          Port_complex(Port_label, Port_n*Port_n, Port_P[Port_i]);
          free(Port_P[Port_i]);
        }
      }
#endif
    }
  }
#if PORT_ABC_COL_VERSION >= 2
  /* Guiding functions and FR arrays (v2: never called by any job). */
  PORT(Calc_Guiding_Functions_1_2)(PORT(PF1), PORT(PF2));
  PORT(Calc_FR_1_2)(PORT(PF1), PORT(PF2));
  for (int Port_spin=0; Port_spin<=SpinP_switch; Port_spin++) {
    double ****Port_FR1 = PORT(FR1)[Port_spin], ****Port_FR2 = PORT(FR2)[Port_spin];
    printf("leaf spin=%d\n", Port_spin);
    Port_real("PF1", Port_n*Port_n, PORT(PF1)[Port_spin]);
    Port_real("PF2", Port_n*Port_n, PORT(PF2)[Port_spin]);
    PORT_FOR_EACH_FR(Port_a, Port_b, Port_c) {
      printf("leaf spin=%d mesh=%d %d %d\n", Port_spin, Port_a, Port_b, Port_c);
      Port_real("FR1", Port_n*PORT(No)[Port_spin], Port_FR1[Port_a][Port_b][Port_c]);
      Port_real("FR2", Port_n*PORT(Nuo)[Port_spin], Port_FR2[Port_a][Port_b][Port_c]);
    }
  }
#endif
#if PORT_ABC_COL_VERSION >= 3
  /* Check_Anti_Hermiticity on the original A11/A12/A21/A22 of one k point. */
  for (int Port_spin=0; Port_spin<=SpinP_switch; Port_spin++) {
    dcomplex ***Port_A[4];
    int Port_sizes[4] = {PORT(Nomax)*PORT(Nomax), PORT(Nomax)*PORT(Nuomax),
                         PORT(Nomax)*PORT(Nuomax), PORT(Nuomax)*PORT(Nuomax)};
    for (int Port_a=0; Port_a<4; Port_a++) {
      Port_A[Port_a] = (dcomplex***)malloc(sizeof(dcomplex**)*2);
      for (int Port_m=0; Port_m<2; Port_m++) {
        Port_A[Port_a][Port_m] = (dcomplex**)malloc(sizeof(dcomplex*)*3);
        for (int Port_i=0; Port_i<3; Port_i++)
          Port_A[Port_a][Port_m][Port_i] = (dcomplex*)calloc((size_t)Port_sizes[Port_a], sizeof(dcomplex));
      }
    }
    PORT(Calc_Hk_Sk)(Port_Hk, Port_Sk, Port_spin, Port_k[1][0], Port_k[1][1], Port_k[1][2]);
    PORT(lapack_zhegvx)(Port_n, Port_Hk, Port_Sk, Port_WF, Port_W);
    PORT(Calc_A11_A12_A21_A22)(Port_spin, Port_k[1][0], Port_k[1][1], Port_k[1][2], Port_WF, Port_W,
                                 PORT(PF1), PORT(PF2), Port_A[0], Port_A[1], Port_A[2], Port_A[3]);
    printf("Check_Anti_Hermiticity spin=%d\n", Port_spin);
    PORT(Check_Anti_Hermiticity)(Port_spin, Port_A[0], Port_A[1], Port_A[2], Port_A[3]);
    for (int Port_a=0; Port_a<4; Port_a++) {
      for (int Port_m=0; Port_m<2; Port_m++) {
        for (int Port_i=0; Port_i<3; Port_i++) {
          char Port_label[24];
          snprintf(Port_label, sizeof(Port_label), "A%d.%d.%d", Port_a, Port_m, Port_i);
          Port_complex(Port_label, Port_sizes[Port_a], Port_A[Port_a][Port_m][Port_i]);
          free(Port_A[Port_a][Port_m][Port_i]);
        }
        free(Port_A[Port_a][Port_m]);
      }
      free(Port_A[Port_a]);
    }
  }
#endif
#if PORT_ABC_COL_VERSION >= 5
  {
    const double Port_nu[5] = {-2.5, -0.0, 0.0, 1e-300, 3.75};
    for (int Port_i=0; Port_i<5; Port_i++) Port_value("sgn", Port_i, 0, PORT(sgn)(Port_nu[Port_i]));
  }
#endif
  {
    /* Complex (inlined or folded at every original use under -O2), and the arithmetic on every pair of what it returns. */
    const double Port_parts[7][2] = {{0.0, 0.0}, {1.5, -2.25}, {-0.0, 3.0e-300}, {1e150, -7.0},
                                     {-0.125, 8.0}, {1e-3, -3e2}, {0.1, 0.7}};
    dcomplex Port_z[7];
    for (int Port_i=0; Port_i<7; Port_i++) Port_z[Port_i] = PORT(Complex)(Port_parts[Port_i][0], Port_parts[Port_i][1]);
    Port_complex("Complex", 7, Port_z);
#if PORT_ABC_COL_VERSION >= 2
    for (int Port_i=0; Port_i<49; Port_i++) {
      dcomplex Port_c = PORT(Cadd)(Port_z[Port_i/7], Port_z[Port_i%7]);
      Port_complex("Cadd", 1, &Port_c);
      Port_c = PORT(Cmul)(Port_z[Port_i/7], Port_z[Port_i%7]);
      Port_complex("Cmul", 1, &Port_c);
#if PORT_ABC_COL_VERSION >= 5
      Port_c = PORT(Csub)(Port_z[Port_i/7], Port_z[Port_i%7]);
      Port_complex("Csub", 1, &Port_c);
#endif
    }
#endif
  }
#if PORT_ABC_COL_VERSION >= 5
  /* fact: its only callers are inside an original `if (0)` block. */
  for (int Port_i=-1; Port_i<=12; Port_i++) printf("fact %d %d\n", Port_i, PORT(fact)(Port_i));
  /* map_to_independent with unsorted index arrays (its sort/swap branch; the
   * original callers pass sorted lists) on the original combination lists, and
   * with one that no list holds. */
  for (int Port_p=1; Port_p<=3; Port_p++) {
    int **Port_list = NULL, Port_count = 0;
    const int Port_idx[6][3] = {{2, 0, 1}, {1, 0, 0}, {0, 2, 2}, {2, 2, 1}, {0, 1, 2}, {3, 3, 3}};
    PORT(init_independent_components)(Port_p, &Port_list, &Port_count);
    for (int Port_i=0; Port_i<6; Port_i++)
      printf("map_to_independent p=%d idx=%d -> %d\n", Port_p, Port_i,
             PORT(map_to_independent)(Port_p, Port_idx[Port_i], Port_list, Port_count));
    for (int Port_i=0; Port_i<Port_count; Port_i++) free(Port_list[Port_i]);
    free(Port_list);
  }
  /* No caller passes the order 0 or leaves the counter out. */
  printf("find_index p=0 -> %d\n", PORT(find_index)(0, NULL, 0, NULL, NULL));
  mkdir("Port_abc_col_leaf", 0775);
  Port_text("Port_abc_col_leaf/file", "one\n");
  printf("remove_files_in_dir -> %d\n", PORT(remove_files_in_dir)("Port_abc_col_leaf", NULL));
#endif
#if PORT_ABC_COL_VERSION == 6
  {
    const double Port_og[4] = {0.0, 0.01, 0.05, 0.2};
    for (int Port_p=1; Port_p<=3; Port_p++)
      for (int Port_i=0; Port_i<4; Port_i++)
        Port_value("func_HG_eta", Port_p, Port_i, PORT(func_HG_eta)(Port_p, Port_og[Port_i], 0.03));
  }
#endif
  PORT(allocate_free_arrays)("neither"); /* does nothing */
  free(Port_Hk);
  free(Port_Sk);
  free(Port_WF);
  free(Port_W);
}

#if PORT_ABC_COL_VERSION >= 5
/* fread_A/fread_rho on files of the original formats: the A_ file as
 * pth_Harmonic_Generation writes it (3*MatDim*MatDim dcomplex), the R_ file
 * through the original fwrite_rho. Their dtime differences are wall-clock
 * values and are not printed. Port_missing 1/2 removes the A_/R_ file, so the
 * original missing-file diagnostic (MPI_Finalize, exit(0)) ends the run; 3
 * makes fwrite_rho write into a missing directory (its original diagnostic). */
static void Port_files(int Port_missing)
{
  char Port_dir[500] = "Port_abc_col_files";
  char Port_name[600];
  int Port_n = PORT(MatDim);
  int Port_size = 3*Port_n*Port_n;
  dcomplex *Port_A = (dcomplex*)malloc(sizeof(dcomplex)*Port_size);
  dcomplex *Port_B = (dcomplex*)calloc((size_t)Port_size, sizeof(dcomplex));
  mkdir(Port_dir, 0775);
  for (int Port_i=0; Port_i<Port_size; Port_i++) {
    Port_A[Port_i].r = 0.25*Port_i - 3.0;
    Port_A[Port_i].i = 1.0/(Port_i + 1.0);
  }
  if (Port_missing != 1) {
    snprintf(Port_name, sizeof(Port_name), "%s/A_%i_%i_%i_%i", Port_dir, 1, 2, 0, 1);
    FILE *Port_fp = fopen(Port_name, "wb");
    fwrite(Port_A, sizeof(dcomplex), (size_t)Port_size, Port_fp);
    fclose(Port_fp);
  }
  (void)PORT(fread_A)(Port_dir, 1, 2, 0, 1, Port_B);
  Port_complex("fread_A", Port_size, Port_B);
  if (Port_missing == 3) {
    char Port_absent[500] = "Port_abc_col_absent";
    (void)PORT(fwrite_rho)(Port_absent, 2, 1, 0, 1, 0, 2, Port_A + Port_n);
  }
  if (Port_missing != 2) (void)PORT(fwrite_rho)(Port_dir, 2, 1, 0, 1, 0, 2, Port_A + Port_n);
  memset(Port_B, 0, sizeof(dcomplex)*Port_size);
  (void)PORT(fread_rho)(Port_dir, 2, 1, 0, 1, 0, 2, Port_B);
  Port_complex("fread_rho", Port_n*Port_n, Port_B);
  free(Port_A);
  free(Port_B);
}
#endif

#if PORT_ABC_COL_VERSION >= 5
static void Port_searchable(void)
{
  chmod("test1234", 0755);
}

/* What pth_Harmonic_Generation may find at ./test1234. populated: it removes
 * stale regular files and links and keeps folders; file: opendir of
 * remove_files_in_dir fails; noexec: its lstat fails, twice; nowrite: its unlink
 * fails, twice. After the last three the A_ files cannot be saved either. */
static void Port_scratch(const char *Port_state)
{
  if (!strcmp(Port_state, "file")) {
    Port_text("test1234", "not a directory\n");
    return;
  }
  mkdir("test1234", 0775);
  Port_text("test1234/A_9_9_9_9", "stale\n");
  Port_text("test1234/A_8_8_8_8", "stale\n");
  if (!strcmp(Port_state, "populated")) {
    if (symlink("A_9_9_9_9", "test1234/link")) perror("Port_scratch");
    mkdir("test1234/keep", 0775);
    Port_text("test1234/keep/inner.dat", "inner\n");
  }
  else {
    chmod("test1234", !strcmp(Port_state, "noexec") ? 0444 : 0555);
    atexit(Port_searchable);
  }
}
#endif

/* argv: job <id> <pth> <Nk1> <Nk2> <Nk3> <scfout> [populated|file|noexec|nowrite] | leaf <Nk1> <Nk2> <Nk3> <scfout>
 *       | files <0|1|2|3> <Nk1> <Nk2> <Nk3> <scfout> (v5/v6) */
int Port_abc_col_helpers(int Port_argc, char **Port_argv)
{
  MPI_Init(&Port_argc, &Port_argv);
  if ((Port_argc == 8 || Port_argc == 9) && !strcmp(Port_argv[1], "job")) {
    int Port_id = atoi(Port_argv[2]);
#if PORT_ABC_COL_VERSION >= 5
    if (Port_argc == 9) Port_scratch(Port_argv[8]);
#endif
    Port_setup(Port_argv[0], Port_argv[7], Port_id, atoi(Port_argv[4]), atoi(Port_argv[5]), atoi(Port_argv[6]));
    if (!Port_job(Port_id, atoi(Port_argv[3]))) { MPI_Finalize(); return 3; }
    PORT(allocate_free_arrays)("free");
  }
  else if (Port_argc == 6 && !strcmp(Port_argv[1], "leaf")) {
    Port_setup(Port_argv[0], Port_argv[5], 0, atoi(Port_argv[2]), atoi(Port_argv[3]), atoi(Port_argv[4]));
    Port_leaf();
    PORT(allocate_free_arrays)("free");
  }
#if PORT_ABC_COL_VERSION >= 5
  else if (Port_argc == 7 && !strcmp(Port_argv[1], "files")) {
    Port_setup(Port_argv[0], Port_argv[6], 0, atoi(Port_argv[3]), atoi(Port_argv[4]), atoi(Port_argv[5]));
    Port_files(atoi(Port_argv[2]));
    PORT(allocate_free_arrays)("free");
  }
#endif
  else { MPI_Finalize(); return 2; }
  fflush(stdout);
  MPI_Finalize();
  return 0;
}

#ifdef PORT_ABC_COL_ORIGINAL
int main(int Port_argc, char **Port_argv)
{
  return Port_abc_col_helpers(Port_argc, Port_argv);
}
#endif
