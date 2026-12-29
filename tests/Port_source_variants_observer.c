/* openmx with a library variant in it.
 * The same object is linked into the original, with the variants compiled from the
 * original sources and their functions renamed Port_<module>_<function>, and into the
 * port, whose feature port-test-probes exports the same names. PORT_SOURCE_VARIANT
 * is <unit>[:<part>[,<part>]], the variant that a run uses:
 * - in place of its built counterpart: the wrapper of the built function calls the
 *   variant with the same arguments, or with those that its former caller passed;
 * - beside it: the built function runs as always, and the variant runs on the same
 *   arguments into storage of its own;
 * - at the entry of DFT, for TRAN_Band and for the part `chains`, which end the run.
 * A part gives the variant what no input can: `supplied` the functions that it calls and
 * the reference does not have, the others a state (each is explained where it is made).
 * What the variant returns goes to the standard output of its rank, printed exactly.
 * Without PORT_SOURCE_VARIANT every wrapper only calls the built function. No
 * numerical routine of OpenMX is written here. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <omp.h>
#include <sys/stat.h>
#include "openmx_common.h"
#include "tran_prototypes.h"
#include "tran_variables.h"
#include "mpi.h"
#include "exx_file_eri.h"
#include "exx_vector.h"
#include "Port_observer.h"

typedef dcomplex Port_complex;
#include "Port_complex_eigen.h"

/* The objects that TRAN_Band.c uses and no header of the reference declares; only the
 * runs of TRAN_Band read them. */
dcomplex **H_Band_Col, **S_Band, **SU_Band, **SL_Band;
double *koSU, *koSL, *ReVk, *ImVk, *ReRhoAtomk, *ImRhoAtomk;
double ***ReRhok, ***ImRhok, **Residual_ReRhok, **Residual_ImRhok;

void Port_Hamiltonian_NC_Hs2_Hamiltonian_NC_Hs2(double *rHs11, double *rHs22, double *rHs12,
    double *iHs11, double *iHs22, double *iHs12, dcomplex *Hs2);
void Port_TRAN_Calc_SurfGreen_Sanvito_TRAN_Calc_SurfGreen_Sanvito(int side, dcomplex w, int n,
    dcomplex *h00, dcomplex *h01, dcomplex *s00, dcomplex *s01, int iteration_max, double eps,
    dcomplex *gr);
void Port_TRAN_Input_std_Atoms0_TRAN_Input_std_Atoms(MPI_Comm comm1, int Solver);
void Port_Occupation_Number_LDA_U_0_Occupation_Number_LDA_U(int SCF_iter, int SucceedReadingDMfile,
    double dUele, double ECE[], char *mode);
void Port_Occupation_Number_LDA_U_2_Occupation_Number_LDA_U(int SCF_iter, int SucceedReadingDMfile,
    double dUele, double ECE[], char *mode);
#define PORT_DERIVATIVE_PARAMETERS dcomplex TN[2][2], dcomplex dSx[2][2], dcomplex dSy[2][2], dcomplex dSz[2][2], \
    double Nup[2], double Ndn[2], double theta[2], double phi[2]
void Port_Occupation_Number_LDA_U_0_Calc_dSxyz(PORT_DERIVATIVE_PARAMETERS);
void Port_Occupation_Number_LDA_U_2_Calc_dSxyz(PORT_DERIVATIVE_PARAMETERS);
double Port_OutData_Binary_OutData_Binary(char *inputfile);
/* The parameters of the solvers, each list with the same names as arguments. Those of the band solvers have three parts,
 * with the matrices of the solver between the last two. */
#define PORT_BAND_GRID int SCF_iter, int knum_i, int knum_j, int knum_k, int SpinP_switch
#define PORT_GRID_ARGUMENTS SCF_iter, knum_i, knum_j, knum_k, SpinP_switch
#define PORT_BAND_STATE double *****nh, double *****ImNL, double ****CntOLP, double *****CDM, double *****EDM, \
    double Eele0[2], double Eele1[2], int *MP, int *order_GA, double *ko, double *koS, \
    double ***EIGEN, double *H1, double *S1
#define PORT_STATE_ARGUMENTS nh, ImNL, CntOLP, CDM, EDM, Eele0, Eele1, MP, order_GA, ko, koS, EIGEN, H1, S1
#define PORT_BAND_WORLDS int ***k_op, int *T_k_op, int **T_k_ID, double *T_KGrids1, double *T_KGrids2, \
    double *T_KGrids3, int myworld1, int *NPROCS_ID1, int *Comm_World1, int *NPROCS_WD1, \
    int *Comm_World_StartID1, MPI_Comm *MPI_CommWD1, int myworld2, int *NPROCS_ID2, int *NPROCS_WD2, \
    int *Comm_World2, int *Comm_World_StartID2, MPI_Comm *MPI_CommWD2
#define PORT_WORLD_ARGUMENTS k_op, T_k_op, T_k_ID, T_KGrids1, T_KGrids2, T_KGrids3, myworld1, NPROCS_ID1, Comm_World1, \
    NPROCS_WD1, Comm_World_StartID1, MPI_CommWD1, myworld2, NPROCS_ID2, NPROCS_WD2, Comm_World2, Comm_World_StartID2, \
    MPI_CommWD2
#define PORT_BAND_PARAMETERS PORT_BAND_GRID, PORT_BAND_STATE, double *CDM1, double *EDM1, dcomplex **H, \
    dcomplex **S, dcomplex **C, dcomplex *BLAS_S, PORT_BAND_WORLDS
double Port_TRAN_Band_Col_TRAN_Band_Col(PORT_BAND_PARAMETERS);
double Port_Band_DFT_Col_NEGF_Band_DFT_Col_NEGF(PORT_BAND_PARAMETERS, EXX_t *exx,
    dcomplex ****exx_CDM, double *Uexx);
#define PORT_DIVIDE_PARAMETERS char *mode, int SCF_iter, double *****Hks, double *****ImNL, double ****OLP0, \
    double *****CDM, double *****EDM, double Eele0[2], double Eele1[2]
#define PORT_DIVIDE_ARGUMENTS mode, SCF_iter, Hks, ImNL, OLP0, CDM, EDM, Eele0, Eele1
double Port_Embedded_GFM_Embedded_GFM(PORT_DIVIDE_PARAMETERS);
double Port_Cluster_DFT_OptOrb_Cluster_DFT(char *mode, int SCF_iter, int SpinP_switch,
    double ***Cluster_ReCoes, double **Cluster_ko, double *****nh, double *****ImNL,
    double ****CntOLP, double *****CDM, double *****EDM, EXX_t *exx, dcomplex ****exx_CDM,
    double *Uexx, double Eele0[2], double Eele1[2]);
void Port_Unfolding_Bands_c_Unfolding_Bands(int nkpoint, double **kpoint, int SpinP_switch,
    double *****nh, double *****ImNL, double ****CntOLP);
double Port_TRAN_Band_TRAN_Band(void);
void Port_TRAN_Band_Allocate_Free_GridData(int todo_flag);

/* PORT_SOURCE_VARIANT_THREADS controls only the variant's parallel regions. The reference uses one
 * worker elsewhere because the order of calls to rand() in Set_OLP_Kin affects reproducibility. */
static void Port_workers(int Port_runs_variant)
{
  const char *Port_number = getenv("PORT_SOURCE_VARIANT_THREADS");
  omp_set_num_threads(Port_runs_variant && Port_number ? atoi(Port_number) : openmp_threads_num);
}

/* Log each entry into the selected variant and return whether the name matches. */
static int Port_enters(const char *Port_name)
{
  static int Port_count;
  const char *Port_variant = getenv("PORT_SOURCE_VARIANT");
  size_t Port_length = strlen(Port_name);
  if (!Port_variant || strncmp(Port_variant, Port_name, Port_length) || strcspn(Port_variant, ":") != Port_length) return 0;
  printf("ENTER %s %d\n", Port_variant, ++Port_count);
  Port_workers(1);
  return 1;
}

static int Port_part(const char *Port_name)
{
  const char *Port_variant = getenv("PORT_SOURCE_VARIANT"), *Port_at = Port_variant ? strchr(Port_variant, ':') : NULL;
  size_t Port_length = strlen(Port_name);
  for (; Port_at; Port_at = strchr(Port_at + 1, ','))
    if (!strncmp(Port_at + 1, Port_name, Port_length) && strcspn(Port_at + 1, ",") == Port_length) return 1;
  return 0;
}

/* The number of basis functions of the system. */
static int Port_orbitals(void)
{
  int i, n = 0;
  for (i = 1; i <= atomnum; i++) n += Spe_Total_CNO[WhatSpecies[i]];
  return n;
}

static int Port_kpoints(int ***k_op, int knum_i, int knum_j, int knum_k)
{
  int i, j, k, T_knum = 0;
  for (i = 0; i < knum_i; i++) for (j = 0; j < knum_j; j++)
    for (k = 0; k < knum_k; k++) T_knum += 0 < k_op[i][j][k];
  return T_knum;
}

/* Measure MaxN before .EV is written. The basis size is only an upper bound, e.g. for charged
 * clusters and truncated noncollinear spectra. No occupation calculation is repeated here. */
static struct {
  const double *first;
  int capacity, rows, points;
} Port_ev;

static void Port_ev_begin(const double *first, int capacity)
{
  Port_ev.first = first;
  Port_ev.capacity = capacity;
  Port_ev.rows = Port_ev.points = 0;
}

/* Cluster_DFT_OptOrb.c:832 broadcasts ko[0]+1, length MaxN. The band variants broadcast EIGEN[0][0]
 * including element zero (Band_DFT_Col_NEGF.c:1316, TRAN_Band_Col.c:1276), even with a single rank. */
int __real_MPI_Bcast(void *, int, MPI_Datatype, int, MPI_Comm);
int __wrap_MPI_Bcast(void *buffer, int count, MPI_Datatype datatype, int root, MPI_Comm comm)
{
  if (Port_ev.first && buffer == Port_ev.first && datatype == MPI_DOUBLE && comm == mpi_comm_level1)
    Port_ev.rows = count;
  return __real_MPI_Bcast(buffer, count, datatype, root, comm);
}

/* Cluster_DFT_OptOrb.c:1955-1958 passes MaxN directly to either complex solver. Keep the outer
 * call only, since Eigen_PHH can itself call EigenBand_lapack. */
static Port_complex_result Port_observe_complex(const Port_complex_call *call)
{
  if (Port_ev.capacity && !Port_ev.first && Port_ev.capacity == call->dimension && !Port_ev.rows)
    Port_ev.rows = call->maximum;
  return NULL;
}

/* The end of a run that has done what it is for. */
static void Port_end(void)
{
  MPI_Finalize();
  exit(0);
}

/* ---------------- states that no input gives ---------------- */

/* The coupling case enables spin-orbit coupling in a collinear run rejected by Input_std (Input_std.c:902-909).
 * Other variants require only the flag. Return the previous value for restoration. */
static int Port_coupling(void)
{
  int Port_switch = SO_switch;
  if (Port_part("coupling")) SO_switch = 1;
  return Port_switch;
}

/* The part `special`: the points of the regular mesh, which the first call has made, as those of Generating_MP_Special_Kpt.
 * openmx ends a run with such points before its band solver (DFT.c:3073-3214 makes the arrays for the other two kinds). The
 * arrays of the solver are spoiled, so that it has to take the points. */
static void Port_special_points(int Port_points, double *Port_from[3], int *T_k_op)
{
  double **Port_to[] = {&NE_KGrids1, &NE_KGrids2, &NE_KGrids3};
  int Port_i3, Port_k;
  way_of_kpoint = 2;
  num_non_eq_kpt = Port_points;
  NE_T_k_op = (int*)malloc(sizeof(int)*Port_points);
  for (Port_k = 0; Port_k < Port_points; Port_k++) { NE_T_k_op[Port_k] = T_k_op[Port_k]; T_k_op[Port_k] = -7; }
  for (Port_i3 = 0; Port_i3 < 3; Port_i3++) {
    *Port_to[Port_i3] = (double*)malloc(sizeof(double)*Port_points);
    for (Port_k = 0; Port_k < Port_points; Port_k++) {
      (*Port_to[Port_i3])[Port_k] = Port_from[Port_i3][Port_k];
      Port_from[Port_i3][Port_k] = -7.0;
    }
  }
}

/* The part `exchange`: the exact exchange. No statement of the reference sets g_exx_switch (exx_interface_openmx.c:30) or calls
 * EXX_on_OpenMX_Init, whose integrals (EXX_Step1, EXX_Step2) need LIBERI. This makes the object and the density matrix that
 * it makes (exx_interface_openmx.c:63-338), and one record of integrals with plain values: atom 1 with itself in the home cell. */
static EXX_t *Port_exx;
static dcomplex ****Port_exx_CDM;

static void Port_exchange(int Port_system, double Port_cut)
{
  int i, j, k, n = Spe_Total_CNO[WhatSpecies[1]], Port_home, Port_columns;
  double Port_pvec[9], *Port_places, *Port_integrals;
  g_exx_switch = 1;
  if (Port_exx) return;
  g_exx_mpicomm = mpi_comm_level1;
  EXX_Log_Open();
  for (i = 0; i < 9; i++) Port_pvec[i] = tv[i/3 + 1][i%3 + 1];
  Port_places = (double*)malloc(sizeof(double)*3*atomnum);
  for (i = 0; i < atomnum; i++) EXX_Vector_C2F(&Port_places[3*i], &Gxyz[i + 1][1], Port_pvec);
  Port_exx = EXX_New(atomnum, Port_places, WhatSpecies + 1, SpeciesNum, Spe_Atom_Cut1, Spe_Total_CNO, Port_pvec, 0.0,
                     Port_cut, Port_system, ".");
  Port_exx_CDM = (dcomplex****)malloc(sizeof(dcomplex***)*(SpinP_switch + 1));
  for (i = 0; i <= SpinP_switch; i++) {
    Port_exx_CDM[i] = (dcomplex***)malloc(sizeof(dcomplex**)*EXX_Number_of_EP(Port_exx));
    for (j = 0; j < EXX_Number_of_EP(Port_exx); j++) {
      Port_exx_CDM[i][j] = (dcomplex**)malloc(sizeof(dcomplex*)*Spe_Total_CNO[WhatSpecies[EXX_Array_EP_Atom1(Port_exx)[j] + 1]]);
      Port_columns = Spe_Total_CNO[WhatSpecies[EXX_Array_EP_Atom2(Port_exx)[j] + 1]];
      for (k = 0; k < Spe_Total_CNO[WhatSpecies[EXX_Array_EP_Atom1(Port_exx)[j] + 1]]; k++)
        Port_exx_CDM[i][j][k] = (dcomplex*)calloc(Port_columns, sizeof(dcomplex));
    }
  }
  k = 2*EXX_Number_of_EP_Shells(Port_exx) + 1;
  Port_home = (k*k*k - 1)/2;
  Port_integrals = (double*)malloc(sizeof(double)*n*n*n*n);
  for (i = 0; i < n*n*n*n; i++) Port_integrals[i] = 0.01/(1.0 + i%7);
  EXX_File_ERI_Create(Port_exx);
  EXX_File_ERI_Write(Port_exx, Port_integrals, 0, 0, n, n, n, n, 1, &Port_home);
  free(Port_integrals);
  free(Port_places);
}

static void Port_exchange_shown(const double *Uexx)
{
  int i, j, k, Port_first, Port_second;
  if (Uexx) Port_d("Uexx", Uexx, 2);
  for (i = 0; i <= SpinP_switch; i++) for (j = 0; j < EXX_Number_of_EP(Port_exx); j++) {
    Port_first = EXX_Array_EP_Atom1(Port_exx)[j] + 1; Port_second = EXX_Array_EP_Atom2(Port_exx)[j] + 1;
    for (k = 0; k < Spe_Total_CNO[WhatSpecies[Port_first]]; k++)
      Port_d("exx_CDM", &Port_exx_CDM[i][j][k][0].r, 2*Spe_Total_CNO[WhatSpecies[Port_second]]);
  }
}

/* The part `orbitals`: what neither the optimization of the orbitals nor Read_PAO leaves to out_OrbOpt, a second contracted
 * function that is nearly the first one, and files of the primitive functions that end without the line at which out_OrbOpt
 * stops to copy their head (they are written below the folder of the run, and DFT_DATA_PATH names it). */
static void Port_unusual_orbitals(void)
{
  char Port_name[2*YOUSO10];
  int Port_k;
  FILE *Port_file;
  for (Port_k = 0; Port_k < Spe_Specified_Num[WhatSpecies[M2G[1]]][0]; Port_k++)
    CntCoes[1][1][Port_k] = CntCoes[1][0][Port_k] + (Port_k == 1 ? 1.0e-9 : 0.0);
  strcpy(DFT_DATA_PATH, ".");
  mkdir("PAO", 0755);
  for (Port_k = 0; Port_k < SpeciesNum; Port_k++) {
    sprintf(Port_name, "PAO/%s.pao", SpeBasisName[Port_k]);
    if ((Port_file = fopen(Port_name, "w")) != NULL) { fprintf(Port_file, "a head without its end\n"); fclose(Port_file); }
  }
}

/* ---------------- beside the built function ---------------- */

void __real_Hamiltonian_Cluster_NC_Hs2(double *rHs11, double *rHs22, double *rHs12,
    double *iHs11, double *iHs22, double *iHs12, dcomplex *Hs2);
void __wrap_Hamiltonian_Cluster_NC_Hs2(double *rHs11, double *rHs22, double *rHs12,
    double *iHs11, double *iHs22, double *iHs12, dcomplex *Hs2)
{
  int Port_k, Port_size = na_rows2*na_cols2;
  dcomplex *Port_Hs2;
  __real_Hamiltonian_Cluster_NC_Hs2(rHs11, rHs22, rHs12, iHs11, iHs22, iHs12, Hs2);
  if (!Port_enters("Hamiltonian_NC_Hs2")) return;
  /* The variant does not clear Hs2 first: these values show the elements that it leaves. */
  Port_Hs2 = (dcomplex*)malloc(sizeof(dcomplex)*(Port_size + 1));
  for (Port_k = 0; Port_k < Port_size; Port_k++) { Port_Hs2[Port_k].r = -7777.0; Port_Hs2[Port_k].i = 7777.0; }
  Port_Hamiltonian_NC_Hs2_Hamiltonian_NC_Hs2(rHs11, rHs22, rHs12, iHs11, iHs22, iHs12, Port_Hs2);
  Port_d("Hs2", (double*)Port_Hs2, 2*Port_size);
  Port_d("built Hs2", (double*)Hs2, 2*Port_size);
  free(Port_Hs2);
}

void __real_TRAN_Calc_SurfGreen_direct(dcomplex w, int n, dcomplex *h00, dcomplex *h01,
    dcomplex *s00, dcomplex *s01, int iteration_max, double eps, dcomplex *gr);
void __wrap_TRAN_Calc_SurfGreen_direct(dcomplex w, int n, dcomplex *h00, dcomplex *h01,
    dcomplex *s00, dcomplex *s01, int iteration_max, double eps, dcomplex *gr)
{
  int Port_side;
  dcomplex *Port_gr;
  __real_TRAN_Calc_SurfGreen_direct(w, n, h00, h01, s00, s01, iteration_max, eps, gr);
  if (!Port_enters("TRAN_Calc_SurfGreen_Sanvito")) return;
  /* TRAN_DFT passes S00_e[side] of the left (0) or the right (1) electrode. */
  Port_side = (S00_e && s00 == S00_e[0]) ? 0 : (S00_e && s00 == S00_e[1]) ? 1 : -1;
  printf("side %d n %d iteration_max %d\n", Port_side, n, iteration_max);
  Port_d("w", &w.r, 1); Port_d("w", &w.i, 1); Port_d("eps", &eps, 1);
  if (Port_side < 0) return;
  Port_gr = (dcomplex*)calloc((size_t)n*n, sizeof(dcomplex));
  Port_TRAN_Calc_SurfGreen_Sanvito_TRAN_Calc_SurfGreen_Sanvito(Port_side, w, n, h00, h01, s00, s01,
                                                              iteration_max, eps, Port_gr);
  Port_d("gr", (double*)Port_gr, 2*n*n);
  free(Port_gr);
}

/* Electrodes with one orbital, for the kinds of states that those of the inputs do not have. The states of the chain have
 * the phase factors x of K01*x*x + K00*x + K10 = 0 with K00 = h00-w*s00, K10 = h01-w*s01 and K01 = conj(h01)-w*conj(s01). */
static void Port_small_chains(void)
{
  static const struct { double Port_w[2], Port_h00, Port_h01[2], Port_s01; int Port_iterations; } Port_chain[] = {
    /* x + 1/x = w: real and imaginary x of both signs, x in every quadrant, |x| = 1 */
    {{2.5, 0.0}, 0.0, {1.0, 0.0}, 0.0, 100}, {{-2.5, 0.0}, 0.0, {1.0, 0.0}, 0.0, 100},
    {{0.0, 1.5}, 0.0, {1.0, 0.0}, 0.0, 100}, {{1.0, 1.0}, 0.0, {1.0, 0.0}, 0.0, 100},
    {{-1.0, 1.0}, 0.0, {1.0, 0.0}, 0.0, 100}, {{0.7, 0.0}, 0.0, {1.0, 0.0}, 0.0, 100},
    /* K10 = 0: x = 0; K01 = 0: x infinite */
    {{0.0, 1.0}, 3.0, {0.0, 1.0}, 1.0, 100}, {{0.0, 1.0}, 3.0, {0.0, -1.0}, 1.0, 100},
    /* the recursive method, which stops before it has converged */
    {{0.0, 1.0e+10}, 0.3, {1.0, 0.0}, 0.1, 2}};
  int Port_k, Port_side;
  for (Port_k = 0; Port_k < (int)(sizeof(Port_chain)/sizeof(Port_chain[0])); Port_k++) {
    dcomplex w = {Port_chain[Port_k].Port_w[0], Port_chain[Port_k].Port_w[1]}, h00 = {Port_chain[Port_k].Port_h00, 0.0};
    dcomplex h01 = {Port_chain[Port_k].Port_h01[0], Port_chain[Port_k].Port_h01[1]}, s00 = {1.0, 0.0};
    dcomplex s01 = {Port_chain[Port_k].Port_s01, 0.0};
    for (Port_side = 0; Port_side < 2; Port_side++) {
      dcomplex gr = {0.0, 0.0};
      Port_TRAN_Calc_SurfGreen_Sanvito_TRAN_Calc_SurfGreen_Sanvito(Port_side, w, 1, &h00, &h01, &s00, &s01,
                                                                  Port_chain[Port_k].Port_iterations, 0.0, &gr);
      printf("chain %d side %d ", Port_k, Port_side);
      Port_d("gr", &gr.r, 2);
    }
  }
}

/* ---------------- in place of the built function ---------------- */

static int Port_solver = -1;  /* of the TRAN_Input_std_Atoms0 that is running */

static void Port_atoms(const char *Port_when)
{
  int Port_k;
  const double *Port_columns[] = {InitN_USpin, InitN_DSpin, Angle0_Spin, Angle1_Spin, Angle0_Orbital, Angle1_Orbital,
                                  InitAngle0_Spin, InitAngle1_Spin, InitAngle0_Orbital, InitAngle1_Orbital};
  const int *Port_rows[] = {WhatSpecies, TRAN_region, TRAN_Original_Id, OrbPol_flag, Constraint_SpinAngle};
  printf("%s Solver %d Catomnum %d Latomnum %d Ratomnum %d atomnum %d List_YOUSO1 %d coordinates_unit %d\n",
         Port_when, Port_solver, Catomnum, Latomnum, Ratomnum, atomnum, List_YOUSO[1], coordinates_unit);
  if (Port_solver != 4) return;
  for (Port_k = 1; Port_k <= 3; Port_k++) {
    Port_d("Left_tv", &Left_tv[Port_k][1], 3);
    Port_d("Right_tv", &Right_tv[Port_k][1], 3);
    Port_d("tv", &tv[Port_k][1], 3);
  }
  for (Port_k = 1; Port_k <= atomnum; Port_k++) if (Gxyz && Gxyz[Port_k]) Port_d("Gxyz", &Gxyz[Port_k][1], 3);
  /* Input_std allocates some of these for some inputs only, the angles of a collinear run for example. */
  for (Port_k = 0; Port_k < 5; Port_k++)
    if (Port_rows[Port_k]) Port_i("integers", Port_rows[Port_k] + 1, atomnum); else printf("integers absent\n");
  for (Port_k = 0; Port_k < 10; Port_k++)
    if (Port_columns[Port_k]) Port_d("values", Port_columns[Port_k] + 1, atomnum); else printf("values absent\n");
}

void __real_TRAN_Input_std_Atoms(MPI_Comm comm1, int Solver);
void __wrap_TRAN_Input_std_Atoms(MPI_Comm comm1, int Solver)
{
  if (!Port_enters("TRAN_Input_std_Atoms0")) { __real_TRAN_Input_std_Atoms(comm1, Solver); return; }
  Port_solver = Solver;
  Port_TRAN_Input_std_Atoms0_TRAN_Input_std_Atoms(comm1, Solver);
  Port_atoms("RETURN");
  Port_solver = -1;
}

/* Occupation_Number_LDA_U-2 is running. */
static int Port_potential;

static void Port_first_potential(void)
{
  int Port_s, Port_k, Port_n = Matomnum ? Spe_Total_NO[WhatSpecies[M2G[1]]] : 0;
  for (Port_s = 0; Port_s < 4; Port_s++) for (Port_k = 0; Port_k < Port_n; Port_k++)
    Port_d("NC_v_eff", &NC_v_eff[Port_s/2][Port_s%2][1][Port_k][0].r, 2*Port_n);
}

/* Two variants end a run themselves: TRAN_Input_std_Atoms0 one with electrodes, with exit(1), and Occupation_Number_LDA_U-2
 * a noncollinear one, with exit(0). */
int __real_MPI_Finalize(void);
int __wrap_MPI_Finalize(void)
{
  if (Port_solver >= 0) Port_atoms("FINALIZE");
  if (Port_potential) Port_first_potential();
  return __real_MPI_Finalize();
}

/* Calc_dSxyz, whose only call (Occupation_Number_LDA_U-0.c:4384) is a comment, with the arguments that stand before it. */
static void Port_spin_derivatives(void (*Port_function)(PORT_DERIVATIVE_PARAMETERS))
{
  dcomplex TN[2][2] = {{{1.3, 0.0}, {0.2, -0.1}}, {{0.2, 0.1}, {0.7, 0.0}}}, Port_dS[3][2][2] = {{{{0.0, 0.0}}}};
  double Nup[2], Ndn[2], theta[2], phi[2];
  EulerAngle_Spin(1, TN[0][0].r, TN[1][1].r, TN[0][1].r, TN[0][1].i, TN[1][0].r, TN[1][0].i, Nup, Ndn, theta, phi);
  Port_function(TN, Port_dS[0], Port_dS[1], Port_dS[2], Nup, Ndn, theta, phi);
  Port_d("dSx,dSy,dSz", &Port_dS[0][0][0].r, 24);
}

/* The part `constraint`: Occupation_Number_LDA_U-2 ends every noncollinear run after the potential of the first atom (lines
 * 3515-3517 for Hub_Type 1, 3853-3855 for Hub_Type 2). Here it gets a Hub_Type that has no potential, and zeros in its place:
 * then the potentials of the constraint and of the Zeeman terms, which the program stops before, are alone. */
static void Port_no_potential(void)
{
  int Port_s, Port_a, Port_k, Port_n;
  Hub_Type = 0;
  for (Port_s = 0; Port_s < 4; Port_s++) for (Port_a = 1; Port_a <= Matomnum; Port_a++) {
    Port_n = Spe_Total_NO[WhatSpecies[M2G[Port_a]]];
    for (Port_k = 0; Port_k < Port_n; Port_k++) memset(NC_v_eff[Port_s/2][Port_s%2][Port_a][Port_k], 0, sizeof(dcomplex)*Port_n);
  }
}

/* The part `simplified`: Hub_Type 1 also in a run without scf.Hubbard.U, for which Input_std of the reference leaves it at 0
 * (Input_std.c:207-210). Occupation_Number_LDA_U-2 then clears the potential of the first atom (lines 3492-3499) before it
 * ends the run. */

void __real_Occupation_Number_LDA_U(int SCF_iter, int SucceedReadingDMfile, double dUele,
    double ECE[], char *mode);
void __wrap_Occupation_Number_LDA_U(int SCF_iter, int SucceedReadingDMfile, double dUele,
    double ECE[], char *mode)
{
  int Port_type = Hub_Type;
  int Port_0 = Port_enters("Occupation_Number_LDA_U-0"), Port_2 = Port_enters("Occupation_Number_LDA_U-2");
  if (Port_0 || Port_2) printf("SCF_iter %d read %d mode %s\n", SCF_iter, SucceedReadingDMfile, mode);
  if (Port_part("constraint") && SpinP_switch == 3) Port_no_potential();
  if (Port_part("simplified")) Hub_Type = 1;
  Port_potential = Port_2 && SpinP_switch == 3;
  (Port_0 ? Port_Occupation_Number_LDA_U_0_Occupation_Number_LDA_U :
   Port_2 ? Port_Occupation_Number_LDA_U_2_Occupation_Number_LDA_U :
   __real_Occupation_Number_LDA_U)(SCF_iter, SucceedReadingDMfile, dUele, ECE, mode);
  Port_potential = 0;
  Hub_Type = Port_type;
  if (Port_0) Port_spin_derivatives(Port_Occupation_Number_LDA_U_0_Calc_dSxyz);
  if (Port_2) Port_spin_derivatives(Port_Occupation_Number_LDA_U_2_Calc_dSxyz);
}

double __real_OutData(char *inputfile);
double __wrap_OutData(char *inputfile)
{
  double Port_time;
  int Port_switch, i, j, k, Port_atom;
  if (!Port_enters("OutData_Binary")) return __real_OutData(inputfile);
  if (Port_part("orbitals")) Port_unusual_orbitals();
  Port_switch = Port_coupling();
  if (Port_part("coupling")) /* the imaginary parts, which a collinear run leaves at zero */
    for (i = 0; i <= SpinP_switch; i++) for (Port_atom = 1; Port_atom <= atomnum; Port_atom++)
      for (k = 0; k < Spe_Total_CNO[WhatSpecies[Port_atom]]; k++) {
        for (j = 0; j < num_HOMOs; j++) HOMOs_Coef[0][i][j][Port_atom][k].i = -0.5*HOMOs_Coef[0][i][j][Port_atom][k].r;
        for (j = 0; j < num_LUMOs; j++) LUMOs_Coef[0][i][j][Port_atom][k].i = 0.25*LUMOs_Coef[0][i][j][Port_atom][k].r;
      }
  Port_time = Port_OutData_Binary_OutData_Binary(inputfile);
  Port_workers(0);
  SO_switch = Port_switch;
  return Port_time;
}

/* What a solver has returned. */
static double Port_energies(const char *Port_name, double Port_time, double *Eele0, double *Eele1)
{
  Port_workers(0);
  Port_d(Port_name, &Port_time, 1);
  Port_d("Eele0", Eele0, 2);
  Port_d("Eele1", Eele1, 2);
  Port_d("ChemP", &ChemP, 1);
  if (Port_ev.capacity) {
    int MaxN = Port_ev.rows - (Port_ev.points > 0);
    printf("EV_EXPECTED %d %d\n", MaxN <= Port_ev.capacity ? MaxN : 0, Port_ev.points);
    Port_ev_begin(NULL, 0);
  }
  return Port_time;
}

#define PORT_BUILT_BAND_PARAMETERS PORT_BAND_GRID, int ParDM_flag, PORT_BAND_STATE, double *CDM1, double *EDM1, \
    dcomplex **EVec1, dcomplex *Ss, dcomplex *Cs, dcomplex *Hs, PORT_BAND_WORLDS
double __real_Band_DFT_Col(PORT_BUILT_BAND_PARAMETERS);
double __wrap_Band_DFT_Col(PORT_BUILT_BAND_PARAMETERS)
{
  /* The full matrices H, S and C [n+1][n+1] and BLAS_S [n*n] that the former caller
   * allocated; TRAN_Band.c allocates H_Band_Col the same way. */
  static dcomplex **Port_full[3], *Port_BLAS_S;
  static int Port_calls;
  int Port_tran = 0, Port_negf = 0, Port_n = Port_orbitals(), Port_k, Port_m, Port_way = way_of_kpoint, Port_functional = XC_switch;
  double Port_Uexx[2], Port_time;
  if (ParDM_flag == 0) {
    Port_tran = Port_enters("TRAN_Band_Col");
    Port_negf = Port_enters("Band_DFT_Col_NEGF");
  }
  if (!Port_tran && !Port_negf)
    return __real_Band_DFT_Col(PORT_GRID_ARGUMENTS, ParDM_flag, PORT_STATE_ARGUMENTS, CDM1, EDM1, EVec1, Ss, Cs, Hs,
                               PORT_WORLD_ARGUMENTS);
  if (!Port_BLAS_S) {
    for (Port_m = 0; Port_m < 3; Port_m++) {
      Port_full[Port_m] = (dcomplex**)malloc(sizeof(dcomplex*)*(Port_n+1));
      for (Port_k = 0; Port_k < Port_n+1; Port_k++)
        Port_full[Port_m][Port_k] = (dcomplex*)malloc(sizeof(dcomplex)*(Port_n+1));
    }
    Port_BLAS_S = (dcomplex*)malloc(sizeof(dcomplex)*Port_n*Port_n);
  }
#define PORT_BAND_ARGUMENTS PORT_GRID_ARGUMENTS, PORT_STATE_ARGUMENTS, CDM1, EDM1, Port_full[0], Port_full[1], \
      Port_full[2], Port_BLAS_S, PORT_WORLD_ARGUMENTS
  if (Port_part("special") && Port_calls++) {
    double *Port_points[] = {T_KGrids1, T_KGrids2, T_KGrids3};
    Port_special_points(Port_kpoints(k_op, knum_i, knum_j, knum_k), Port_points, T_k_op);
  }
  if (Port_part("exchange")) { Port_exchange(EXX_SYSTEM_PERIODIC, 10.0/BohrR); XC_switch = 5; }
  /* Without the part `exchange` the last three arguments are not read. */
  Port_ev_begin(EIGEN[0][0], Port_n);
  Port_time = Port_tran ? Port_TRAN_Band_Col_TRAN_Band_Col(PORT_BAND_ARGUMENTS)
                        : Port_Band_DFT_Col_NEGF_Band_DFT_Col_NEGF(PORT_BAND_ARGUMENTS, Port_exx, Port_exx_CDM, Port_Uexx);
  Port_ev.points = way_of_kpoint == 2 ? num_non_eq_kpt : Port_kpoints(k_op, knum_i, knum_j, knum_k);
  if (g_exx_switch) Port_exchange_shown(Port_Uexx);
  way_of_kpoint = Port_way; XC_switch = Port_functional; g_exx_switch = 0;
  return Port_energies("time", Port_time, Eele0, Eele1);
}

double __real_Divide_Conquer(PORT_DIVIDE_PARAMETERS);
double __wrap_Divide_Conquer(PORT_DIVIDE_PARAMETERS)
{
  int Port_switch;
  double Port_time;
  if (!Port_enters("Embedded_GFM")) return __real_Divide_Conquer(PORT_DIVIDE_ARGUMENTS);
  Port_switch = Port_coupling();
  Port_time = Port_Embedded_GFM_Embedded_GFM(PORT_DIVIDE_ARGUMENTS);
  SO_switch = Port_switch;
  return Port_energies(mode, Port_time, Eele0, Eele1);
}

/* The global full overlap matrix S[Size_Total_Matrix+2][Size_Total_Matrix+2], which
 * openmx_common.h describes and an earlier SetPara_DFT allocated for cluster
 * calculations; the reference allocates only EV_S and IEV_S. */
static double **Port_full_matrix(void)
{
  int Port_k;
  double **Port_matrix = (double**)malloc(sizeof(double*)*(Size_Total_Matrix+2));
  for (Port_k = 0; Port_k < Size_Total_Matrix+2; Port_k++)
    Port_matrix[Port_k] = (double*)malloc(sizeof(double)*(Size_Total_Matrix+2));
  return Port_matrix;
}

#define PORT_CLUSTER_NC_PARAMETERS char *mode, int SCF_iter, int SpinP_switch, double *ko, \
    double *****nh, double *****ImNL, double ****CntOLP, double *****CDM, double *****EDM, \
    double Eele0[2], double Eele1[2], int *MP, int *is2, int *ie2, double *Ss, double *Cs, \
    double *rHs11, double *rHs12, double *rHs22, double *iHs11, double *iHs12, double *iHs22, \
    dcomplex *Ss2, dcomplex *Hs2, dcomplex *Cs2, double *DM1, int size_H1, dcomplex *EVec1, \
    double *Work1
#define PORT_CLUSTER_NC_ARGUMENTS mode, SCF_iter, SpinP_switch, ko, nh, ImNL, CntOLP, CDM, EDM, Eele0, Eele1, MP, is2, ie2, \
    Ss, Cs, rHs11, rHs12, rHs22, iHs11, iHs12, iHs22, Ss2, Hs2, Cs2, DM1, size_H1, EVec1, Work1
double __real_Cluster_DFT_NonCol(PORT_CLUSTER_NC_PARAMETERS);
double __wrap_Cluster_DFT_NonCol(PORT_CLUSTER_NC_PARAMETERS)
{
  if (!Port_enters("Cluster_DFT_OptOrb")) return __real_Cluster_DFT_NonCol(PORT_CLUSTER_NC_ARGUMENTS);
  if (!S) S = Port_full_matrix();
  if (!strcasecmp(mode, "scf")) Port_ev_begin(NULL, 2*Port_orbitals());
  /* SpinP_switch 3 selects Cluster_non_collinear, which reads no argument of the collinear case and of the exact exchange. */
  return Port_energies(mode, Port_Cluster_DFT_OptOrb_Cluster_DFT(mode, SCF_iter, SpinP_switch, NULL, NULL, nh, ImNL,
                                                                CntOLP, CDM, EDM, NULL, NULL, NULL, Eele0, Eele1),
                       Eele0, Eele1);
}

#define PORT_CLUSTER_COL_PARAMETERS char *mode, int SCF_iter, int SpinP_switch, double **ko, \
    double *****nh, double ****CntOLP, double *****CDM, double *****EDM, double Eele0[2], \
    double Eele1[2], int myworld1, int *NPROCS_ID1, int *Comm_World1, int *NPROCS_WD1, \
    int *Comm_World_StartID1, MPI_Comm *MPI_CommWD1, int *MP, int *is2, int *ie2, double *Ss, \
    double *Cs, double *Hs, double *CDM1, double *EDM1, double *PDM1, int size_H1, int *SP_NZeros, \
    int *SP_Atoms, double **EVec1, double *Work1
#define PORT_CLUSTER_COL_ARGUMENTS mode, SCF_iter, SpinP_switch, ko, nh, CntOLP, CDM, EDM, Eele0, Eele1, myworld1, NPROCS_ID1, \
    Comm_World1, NPROCS_WD1, Comm_World_StartID1, MPI_CommWD1, MP, is2, ie2, Ss, Cs, Hs, CDM1, EDM1, PDM1, size_H1, \
    SP_NZeros, SP_Atoms, EVec1, Work1
double __real_Cluster_DFT_Col(PORT_CLUSTER_COL_PARAMETERS);
double __wrap_Cluster_DFT_Col(PORT_CLUSTER_COL_PARAMETERS)
{
  /* Cluster_ReCoes[spin][n+2][n+2] and Cluster_ko[spin][n+2] of the former caller. */
  static double **Port_C[2], *Port_ko[2];
  int Port_k, Port_switch;
  double Port_time;
  if (!Port_enters("Cluster_DFT_OptOrb")) return __real_Cluster_DFT_Col(PORT_CLUSTER_COL_ARGUMENTS);
  if (!S) S = Port_full_matrix();
  for (Port_k = 0; Port_k <= SpinP_switch; Port_k++) if (!Port_C[Port_k]) {
    Port_C[Port_k] = Port_full_matrix();
    Port_ko[Port_k] = (double*)malloc(sizeof(double)*(Size_Total_Matrix+2));
  }
  if (Port_part("exchange")) Port_exchange(EXX_SYSTEM_CLUSTER, 0.0);
  Port_switch = Port_coupling();
  if (!strcasecmp(mode, "scf")) Port_ev_begin(Port_ko[0] + 1, Port_orbitals());
  Port_time = Port_Cluster_DFT_OptOrb_Cluster_DFT(mode, SCF_iter, SpinP_switch, Port_C, Port_ko, nh, NULL, CntOLP, CDM, EDM,
                                                  Port_exx, Port_exx_CDM, NULL, Eele0, Eele1);
  if (g_exx_switch) Port_exchange_shown(NULL);
  SO_switch = Port_switch; g_exx_switch = 0;
  return Port_energies(mode, Port_time, Eele0, Eele1);
}

void __real_Unfolding_Bands(int SpinP_switch, double *****nh, double *****ImNL, double ****CntOLP);
void __wrap_Unfolding_Bands(int SpinP_switch, double *****nh, double *****ImNL, double ****CntOLP)
{
  if (!Port_enters("Unfolding_Bands.c")) { __real_Unfolding_Bands(SpinP_switch, nh, ImNL, CntOLP); return; }
  /* The former caller passed the points of Unfolding.kpoint, which Input_std reads. */
  Port_Unfolding_Bands_c_Unfolding_Bands(unfold_Nkpoint, unfold_kpoint, SpinP_switch, nh, ImNL, CntOLP);
  Port_workers(0);
}

/* TRAN_Band.c, a driver of its own, runs at the entry of DFT. */
static void Port_grid_data(void)
{
  int Port_spin, Port_m, Port_spins = SpinP_switch == 0 ? 1 : SpinP_switch == 1 ? 2 : 3;
  Port_TRAN_Band_Allocate_Free_GridData(0);
  Port_TRAN_Band_Allocate_Free_GridData(1);
  printf("My_Max_NumGridB %d My_NumGridB_CB %d List_YOUSO38 %d Mixing_switch %d\n",
         My_Max_NumGridB, My_NumGridB_CB, List_YOUSO[38], Mixing_switch);
  Port_d("ReVk", ReVk, My_Max_NumGridB);
  Port_d("ImVk", ImVk, My_Max_NumGridB);
  if (Mixing_switch == 3 || Mixing_switch == 4) {
    Port_d("ReRhoAtomk", ReRhoAtomk, My_Max_NumGridB);
    Port_d("ImRhoAtomk", ImRhoAtomk, My_Max_NumGridB);
    for (Port_spin = 0; Port_spin < Port_spins; Port_spin++) {
      for (Port_m = 0; Port_m < List_YOUSO[38]; Port_m++) {
        Port_d("ReRhok", ReRhok[Port_m][Port_spin], My_Max_NumGridB);
        Port_d("ImRhok", ImRhok[Port_m][Port_spin], My_Max_NumGridB);
      }
      Port_d("Residual_ReRhok", Residual_ReRhok[Port_spin], My_NumGridB_CB*List_YOUSO[38]);
      Port_d("Residual_ImRhok", Residual_ImRhok[Port_spin], My_NumGridB_CB*List_YOUSO[38]);
    }
  }
  Port_TRAN_Band_Allocate_Free_GridData(2);
  printf("freed\n");
}

/* ---------------- what the variants call and the reference cannot compile or link ---------------- */

/* The part `supplied` gives the callee. Without it the boundary of the program reports the call and exits. */

double Port_FermiFunc_three_arguments_boundary(double x, int spin, int orb);
double Port_FermiFunc_three_arguments(double x, int spin, int orb)
{
  /* The two arguments that the reference has added are read only for empty states (openmx_common.c:979-993). */
  return Port_part("supplied") ? FermiFunc(x, spin, orb, NULL, NULL) : Port_FermiFunc_three_arguments_boundary(x, spin, orb);
}

/* Shows what the solver has made for the density of states. */
int Port_Save_DOS_Col_unresolved_boundary(double ******Residues, double ****OLP0, double ***EVal, int *Msize);
int Port_Save_DOS_Col_unresolved(double ******Residues, double ****OLP0, double ***EVal, int *Msize)
{
  int spin, Mc_AN, Gc_AN, h_AN, i, j;
  if (!Port_part("supplied")) return Port_Save_DOS_Col_unresolved_boundary(Residues, OLP0, EVal, Msize);
  for (spin = 0; spin <= SpinP_switch; spin++) for (Mc_AN = 1; Mc_AN <= Matomnum; Mc_AN++) {
    Gc_AN = M2G[Mc_AN];
    Port_d("EVal", EVal[spin][Mc_AN], Msize[Mc_AN]);
    for (h_AN = 0; h_AN <= FNAN[Gc_AN]; h_AN++)
      for (i = 0; i < Spe_Total_CNO[WhatSpecies[Gc_AN]]; i++)
        for (j = 0; j < Spe_Total_CNO[WhatSpecies[natn[Gc_AN][h_AN]]]; j++)
          Port_d("Residues", Residues[spin][Mc_AN][h_AN][i][j], Msize[Mc_AN]);
  }
  return 0;
}

/* Get_OneD_HS_Col of the reference has no fourth parameter; it only counts here (set_flag 0). */
#define PORT_COUNT_PARAMETERS int set_flag, double ****RH, double *H1, double *Port_dropped, int *MP, int *order_GA, \
    int *My_NZeros, int *is1, int *is2
int Port_Get_OneD_HS_Col_TRAN_Band_arguments_boundary(PORT_COUNT_PARAMETERS);
int Port_Get_OneD_HS_Col_TRAN_Band_arguments(PORT_COUNT_PARAMETERS)
{
  return Port_part("supplied") ? Get_OneD_HS_Col(set_flag, RH, H1, MP, order_GA, My_NZeros, is1, is2)
    : Port_Get_OneD_HS_Col_TRAN_Band_arguments_boundary(set_flag, RH, H1, Port_dropped, MP, order_GA, My_NZeros, is1, is2);
}

/* The two band solvers of TRAN_Band have parameters of another version. They show what Allocate_Free_Band_Col and
 * Allocate_Free_Band_NonCol have made for them, as far as it is set, and calculate nothing. */
static void Port_band_arrays(int Port_spins, int Port_states, int *MP, int *order_GA, double ***EIGEN, PORT_BAND_WORLDS)
{
  int i, j, T_knum = Port_kpoints(k_op, Kspace_grid1, Kspace_grid2, Kspace_grid3);
  int numprocs0, numprocs1, numprocs2, myid1, myid2;
  MPI_Comm_size(mpi_comm_level1, &numprocs0);
  MPI_Comm_size(MPI_CommWD1[myworld1], &numprocs1);
  MPI_Comm_rank(MPI_CommWD1[myworld1], &myid1);
  MPI_Comm_size(MPI_CommWD2[myworld2], &numprocs2);
  MPI_Comm_rank(MPI_CommWD2[myworld2], &myid2);
  Port_i("MP", MP + 1, atomnum);
  Port_i("order_GA", order_GA + 1, atomnum);
  for (i = 0; i < Kspace_grid1; i++) for (j = 0; j < Kspace_grid2; j++)
    Port_i("k_op", k_op[i][j], Kspace_grid3);
  for (i = 0; i < Port_spins; i++) for (j = 0; j < T_knum; j++) Port_d("EIGEN_Band", EIGEN[i][j], Port_states + 1);
  printf("worlds %d %d ranks %d of %d, %d of %d\n", myworld1, myworld2, myid1, numprocs1, myid2, numprocs2);
  { /* of both levels: the world and the place of every rank, and the size and the first rank of every world */
    const int *Port_tables[2][4] = {{Comm_World1, NPROCS_ID1, NPROCS_WD1, Comm_World_StartID1},
                                    {Comm_World2, NPROCS_ID2, NPROCS_WD2, Comm_World_StartID2}};
    int Port_ranks[2] = {numprocs0, numprocs1}, Port_worlds[2] = {Port_spins, T_knum < numprocs1 ? T_knum : numprocs1};
    for (i = 0; i < 2; i++) for (j = 0; j < 4; j++)
      Port_i("world table", Port_tables[i][j], j < 2 ? Port_ranks[i] : Port_worlds[i]);
  }
  printf("nblk %d grid %d %d at %d %d part %d %d of %d %d\n", nblk, np_rows, np_cols, my_prow, my_pcol, na_rows, na_cols,
         na_rows_max, na_cols_max);
  Port_i("descS", descS, 9);
  Port_i("descH", descH, 9);
  Port_i("descC", descC, 9);
}

double Port_Band_DFT_Col_TRAN_Band_arguments(PORT_BAND_GRID, PORT_BAND_STATE, double *CDM1, double *EDM1, dcomplex **EVec1,
    dcomplex *Ss, dcomplex *Cs, dcomplex *Hs, PORT_BAND_WORLDS)
{
  printf("Band_DFT_Col %d %d %d spin %d\n", knum_i, knum_j, knum_k, SpinP_switch);
  Port_band_arrays(SpinP_switch + 1, Port_orbitals(), MP, order_GA, EIGEN, PORT_WORLD_ARGUMENTS);
  return 0.0;
}

double Port_Band_DFT_NonCol_TRAN_Band_arguments(PORT_BAND_GRID, PORT_BAND_STATE, dcomplex *rHs11, dcomplex *rHs22,
    dcomplex *rHs12, dcomplex *iHs11, dcomplex *iHs22, dcomplex *iHs12, dcomplex **EVec1, dcomplex *Ss, dcomplex *Cs,
    dcomplex *Hs, dcomplex *Ss2, dcomplex *Cs2, dcomplex *Hs2, PORT_BAND_WORLDS)
{
  printf("Band_DFT_NonCol %d %d %d spin %d\n", knum_i, knum_j, knum_k, SpinP_switch);
  Port_band_arrays(1, Port_orbitals(), MP, order_GA, EIGEN, PORT_WORLD_ARGUMENTS);
  printf("nblk2 %d grid %d %d at %d %d part %d %d of %d %d\n", nblk2, np_rows2, np_cols2, my_prow2, my_pcol2, na_rows2, na_cols2,
         na_rows_max2, na_cols_max2);
  Port_i("descS2", descS2, 9);
  Port_i("descH2", descH2, 9);
  Port_i("descC2", descC2, 9);
  return 0.0;
}

double __real_DFT(int MD_iter, int Cnt_Now);
double __wrap_DFT(int MD_iter, int Cnt_Now)
{
  int Port_k;
  if (Port_enters("TRAN_Band")) {
    for (Port_k = 0; Port_k < 2; Port_k++) {
      double Port_time;
      Port_grid_data();
      Port_time = Port_TRAN_Band_TRAN_Band();
      Port_d("time", &Port_time, 1);
    }
    Port_end();
  }
  if (Port_part("chains") && Port_enters("TRAN_Calc_SurfGreen_Sanvito")) { Port_small_chains(); Port_end(); }
  return __real_DFT(MD_iter, Cnt_Now);
}
