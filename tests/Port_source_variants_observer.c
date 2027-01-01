/* openmx with the alternative source units in it.
 * The same object is linked into the original, with these units compiled from the original sources and their functions
 * renamed Port_<module>_<function>, and into the port, whose feature port-test-probes exports the same names.
 * PORT_SOURCE_VARIANT is <unit>[:<part>[,<part>]], the unit that a run uses:
 * - in place of its built counterpart: the wrapper of the built function calls the unit with the same arguments, or with
 *   those that its former caller passed;
 * - beside it: the built function runs as always, and the unit runs on the same arguments into storage of its own;
 * - at the entry of DFT, for TRAN_Band, which ends the run.
 * The makefile also builds units that nothing calls any more. A run selects them in the same way, under their own names.
 * A part gives the unit a state that no input can give. Each is explained where it is made.
 * Other built units hold functions that nothing calls. PORT_SOURCE_VARIANT is <unit>:<function>[,<function>] then, and
 * the test build exports the function as Port_<module>_<function>, too. A run calls it in place of the built function
 * where a comment of the unit still holds such a call, and behind a built function of the unit otherwise. The wrapper of
 * each says which, and what the function gets there.
 * What a unit or a function returns or leaves in its arguments goes to the standard output of its rank, printed exactly.
 * Some of the uncalled functions keep nothing and print rounded numbers themselves; their wrappers say so. Without
 * PORT_SOURCE_VARIANT every wrapper only calls the built function. No numerical routine of OpenMX is written here. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include "openmx_common.h"
#include "tran_variables.h"
#include "mpi.h"
#include "exx_file_eri.h"
#include "exx_vector.h"
#include "Port_observer.h"

/* The objects that TRAN_Band.c uses and no header of the reference declares; only the
 * runs of TRAN_Band read them. */
dcomplex **H_Band_Col, **S_Band, **SU_Band, **SL_Band;
double *koSU, *koSL, *ReVk, *ImVk, *ReRhoAtomk, *ImRhoAtomk;
double ***ReRhok, ***ImRhok, **Residual_ReRhok, **Residual_ImRhok;

void Port_Hamiltonian_NC_Hs2_Hamiltonian_NC_Hs2(double *rHs11, double *rHs22, double *rHs12,
    double *iHs11, double *iHs22, double *iHs12, dcomplex *Hs2);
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

/* Log each entry into the selected variant and return whether the name matches. */
static int Port_enters(const char *Port_name)
{
  static int Port_count;
  const char *Port_variant = getenv("PORT_SOURCE_VARIANT");
  size_t Port_length = strlen(Port_name);
  if (!Port_variant || strncmp(Port_variant, Port_name, Port_length) || strcspn(Port_variant, ":") != Port_length) return 0;
  printf("ENTER %s %d\n", Port_variant, ++Port_count);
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

/* The arguments of the former caller for the matrices [size][size] of a unit. */
static double **Port_matrix(int Port_size)
{
  int Port_k;
  double **Port_rows = (double**)malloc(sizeof(double*)*Port_size);
  for (Port_k = 0; Port_k < Port_size; Port_k++) Port_rows[Port_k] = (double*)malloc(sizeof(double)*Port_size);
  return Port_rows;
}

static int Port_kpoints(int ***k_op, int knum_i, int knum_j, int knum_k)
{
  int i, j, k, T_knum = 0;
  for (i = 0; i < knum_i; i++) for (j = 0; j < knum_j; j++)
    for (k = 0; k < knum_k; k++) T_knum += 0 < k_op[i][j][k];
  return T_knum;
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

void Port_clear_stack(void);  /* in Port_repeatable.c */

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

void Port_Occupation_Number_LDA_U_mixing_occupation(int SCF_iter);
void Port_Occupation_Number_LDA_U_Calc_dSxyz(PORT_DERIVATIVE_PARAMETERS);

/* Calc_dSxyz, whose only call is a comment in two of the three units (Occupation_Number_LDA_U-0.c:4384 and
 * Occupation_Number_LDA_U-2.c:4952) and is missing in the built one, with the arguments that stand before that call. */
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

/* Both sets of DM_onsite, each with the primitive orbitals of its atom (truncation.c:1996-2036). */
static void Port_onsite_matrices(void)
{
  int Port_set, Port_s, Port_a, Port_k, Port_n;
  for (Port_set = 0; Port_set < 2; Port_set++) for (Port_s = 0; Port_s <= SpinP_switch; Port_s++)
    for (Port_a = 1; Port_a <= Matomnum; Port_a++) {
      Port_n = Spe_Total_NO[WhatSpecies[M2G[Port_a]]];
      for (Port_k = 0; Port_k < Port_n; Port_k++) Port_d("DM_onsite", DM_onsite[Port_set][Port_s][Port_a][Port_k], Port_n);
    }
}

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
  int Port_mix = Port_part("mixing_occupation");
  if ((Port_mix && SpinP_switch == 3) || !Port_enters("Occupation_Number_LDA_U")) return;
  /* A comment calls mixing_occupation in a collinear step, between the orbital polarization and the potential
   * (Occupation_Number_LDA_U.c:108-111). It copies the matrix of the step into the second set of DM_onsite, which nothing
   * else reads, and nothing after that place changes the first set: behind the built function it gets the same values. */
  if (Port_mix) {
    Port_Occupation_Number_LDA_U_mixing_occupation(SCF_iter);
    Port_onsite_matrices();
  }
  if (Port_part("Calc_dSxyz")) Port_spin_derivatives(Port_Occupation_Number_LDA_U_Calc_dSxyz);
}

void Port_OutData_out_atomxsf(void);
double __real_OutData(char *inputfile);
double __wrap_OutData(char *inputfile)
{
  double Port_time;
  int Port_switch, i, j, k, Port_atom;
  if (!Port_enters("OutData_Binary")) {
    Port_time = __real_OutData(inputfile);
    /* No comment calls out_atomxsf. It writes the structure to a file of its own, beside those of OutData. */
    if (Port_enters("OutData")) Port_OutData_out_atomxsf();
    return Port_time;
  }
  if (Port_part("orbitals")) Port_unusual_orbitals();
  Port_switch = Port_coupling();
  if (Port_part("coupling")) /* the imaginary parts, which a collinear run leaves at zero */
    for (i = 0; i <= SpinP_switch; i++) for (Port_atom = 1; Port_atom <= atomnum; Port_atom++)
      for (k = 0; k < Spe_Total_CNO[WhatSpecies[Port_atom]]; k++) {
        for (j = 0; j < num_HOMOs; j++) HOMOs_Coef[0][i][j][Port_atom][k].i = -0.5*HOMOs_Coef[0][i][j][Port_atom][k].r;
        for (j = 0; j < num_LUMOs; j++) LUMOs_Coef[0][i][j][Port_atom][k].i = 0.25*LUMOs_Coef[0][i][j][Port_atom][k].r;
      }
  Port_time = Port_OutData_Binary_OutData_Binary(inputfile);
  SO_switch = Port_switch;
  return Port_time;
}

/* What a solver has returned. */
static double Port_energies(const char *Port_name, double Port_time, double *Eele0, double *Eele1)
{
  Port_d(Port_name, &Port_time, 1);
  Port_d("Eele0", Eele0, 2);
  Port_d("Eele1", Eele1, 2);
  Port_d("ChemP", &ChemP, 1);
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
  Port_time = Port_tran ? Port_TRAN_Band_Col_TRAN_Band_Col(PORT_BAND_ARGUMENTS)
                        : Port_Band_DFT_Col_NEGF_Band_DFT_Col_NEGF(PORT_BAND_ARGUMENTS, Port_exx, Port_exx_CDM, Port_Uexx);
  if (g_exx_switch) Port_exchange_shown(Port_Uexx);
  way_of_kpoint = Port_way; XC_switch = Port_functional; g_exx_switch = 0;
  return Port_energies("time", Port_time, Eele0, Eele1);
}

double __real_Divide_Conquer(PORT_DIVIDE_PARAMETERS);
double __wrap_Divide_Conquer(PORT_DIVIDE_PARAMETERS)
{
  int Port_switch, Port_dos = !strcasecmp(mode, "dos") && Port_enters("Divide_Conquer_Dosout");
  double Port_time;
  if (!Port_dos && !Port_enters("Embedded_GFM")) return __real_Divide_Conquer(PORT_DIVIDE_ARGUMENTS);
  Port_switch = Port_coupling();
  Port_clear_stack();  /* Embedded_GFM prints variables that it has not set. */
  Port_time = Port_dos ? Divide_Conquer_Dosout(Hks, ImNL, OLP0) : Port_Embedded_GFM_Embedded_GFM(PORT_DIVIDE_ARGUMENTS);
  SO_switch = Port_switch;
  return Port_energies(mode, Port_time, Eele0, Eele1);
}

/* The global full overlap matrix S[Size_Total_Matrix+2][Size_Total_Matrix+2], which
 * openmx_common.h describes and an earlier SetPara_DFT allocated for cluster
 * calculations; the reference allocates only EV_S and IEV_S. */
static void Port_overlap(void)
{
  if (!S) S = Port_matrix(Size_Total_Matrix+2);
}

/* Cluster_ReCoes[spin][n+2][n+2] and Cluster_ko[spin][n+2] of the former caller. */
static double **Port_C[2], *Port_ko[2];

static void Port_states(void)
{
  int Port_k;
  Port_overlap();
  for (Port_k = 0; Port_k < 2; Port_k++) if (!Port_C[Port_k]) {
    Port_C[Port_k] = Port_matrix(Size_Total_Matrix+2);
    Port_ko[Port_k] = (double*)malloc(sizeof(double)*(Size_Total_Matrix+2));
  }
}

/* Cluster_DFT_Dosout was the solver of the density of states. */
static double Port_cluster_dos(int SpinP_switch, double *****nh, double *****ImNL, double ****CntOLP)
{
  int Port_switch = Port_coupling();
  double Port_time;
  Port_overlap();
  Port_clear_stack();  /* Cluster_DFT_Dosout.c reads the pointer fp_opt (line 250) and never sets it. */
  Port_time = Cluster_DFT_Dosout(SpinP_switch, nh, ImNL, CntOLP);
  SO_switch = Port_switch;
  return Port_time;
}

/* Hamiltonian_Cluster_SO makes the matrix of one spin with the imaginary part of the spin-orbit coupling. */
static void Port_coupled_matrix(double ****RH, double ****IH)
{
  int Port_k, Port_n = Port_orbitals(), *Port_MP = (int*)malloc(sizeof(int)*(atomnum+1));
  dcomplex **Port_H = (dcomplex**)malloc(sizeof(dcomplex*)*(Port_n+2));
  for (Port_k = 0; Port_k < Port_n+2; Port_k++) Port_H[Port_k] = (dcomplex*)malloc(sizeof(dcomplex)*(Port_n+2));
  Hamiltonian_Cluster_SO(RH, IH, Port_H, Port_MP);
  Port_d("size", &Port_H[0][0].r, 1);
  Port_i("MP", Port_MP + 1, atomnum);
  for (Port_k = 1; Port_k <= Port_n; Port_k++) Port_d("H", &Port_H[Port_k][1].r, 2*Port_n);
  for (Port_k = 0; Port_k < Port_n+2; Port_k++) free(Port_H[Port_k]);
  free(Port_H);
  free(Port_MP);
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
  if (!strcasecmp(mode, "dos") && Port_enters("Cluster_DFT_Dosout")) return Port_cluster_dos(SpinP_switch, nh, ImNL, CntOLP);
  if (Port_enters("Hamiltonian_Cluster_SO")) Port_coupled_matrix(nh[0], ImNL[0]);
  if (!Port_enters("Cluster_DFT_OptOrb")) return __real_Cluster_DFT_NonCol(PORT_CLUSTER_NC_ARGUMENTS);
  Port_overlap();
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
/* The two functions for the exact exchange on the grid, which comments call after the last energies of a step
 * (Cluster_DFT_Col.c:1239-1249). Another comment allocates their matrices (lines 287-293). */
#define PORT_ORBITAL_PARAMETERS int myid0, int numprocs0, int myid1, int numprocs1, int myworld1, int size_H1, int *is2, \
    int *ie2, int *MP, int n, MPI_Comm *MPI_CommWD1, int *Comm_World_StartID1, double *****CDM, double *****EDM, double **ko, \
    double *DM1, double *EDM1, double *PDM1, double *Work1, double **EVec1, int *SP_NZeros, int *SP_Atoms
double Port_Cluster_DFT_Col_Calc_KS_orbitals_on_grid_single(PORT_ORBITAL_PARAMETERS);
double Port_Cluster_DFT_Col_Calc_HF_Vx_single(PORT_ORBITAL_PARAMETERS);
void Port_Cluster_DFT_Col_Patch2Full_Cluster(double ****RH, double *H, int *MP);
extern double *Hex0, *Hex;

static void Port_cluster_functions(PORT_CLUSTER_COL_PARAMETERS)
{
  int n, myid0, numprocs0, myid1, numprocs1;
  int Port_ks = Port_part("Calc_KS_orbitals_on_grid_single"), Port_hf = Port_part("Calc_HF_Vx_single");
  int Port_patch = Port_part("Patch2Full_Cluster");
  if (!Port_ks && !Port_hf && !Port_patch) return;
  MPI_Comm_size(mpi_comm_level1, &numprocs0);
  /* Both grid routines read all occupied states from the local slice of EVec1.
   * For a distributed slice the first index can be negative (lines 3722 and 4327). */
  if (((Port_ks || Port_hf) && numprocs0 != 1) || !Port_enters("Cluster_DFT_Col")) return;
  n = Port_orbitals();
  MPI_Comm_rank(mpi_comm_level1, &myid0);
  MPI_Comm_rank(MPI_CommWD1[myworld1], &myid1);
  MPI_Comm_size(MPI_CommWD1[myworld1], &numprocs1);
  if (!Hex) {
    Hex0 = (double*)calloc(n*n, sizeof(double));
    Hex = (double*)calloc(n*n, sizeof(double));
  }
#define PORT_ORBITAL_ARGUMENTS myid0, numprocs0, myid1, numprocs1, myworld1, size_H1, is2, ie2, MP, n, MPI_CommWD1, \
    Comm_World_StartID1, CDM, EDM, ko, CDM1, EDM1, PDM1, Work1, EVec1, SP_NZeros, SP_Atoms
  if (Port_ks) {
    /* It keeps the coefficients of the last occupied state in Work1 and nothing else: the statements that set Hex are
     * comments (lines 3880-3936). It prints the eigenvalues of its matrix itself, with twelve decimals (line 3857). */
    Port_Cluster_DFT_Col_Calc_KS_orbitals_on_grid_single(PORT_ORBITAL_ARGUMENTS);
    Port_d("Work1", Work1, n);
  }
  if (Port_hf) {
    Port_Cluster_DFT_Col_Calc_HF_Vx_single(PORT_ORBITAL_ARGUMENTS);
    Port_d("Work1", Work1, n);
    Port_d("Hex", Hex, n*n);
    Port_d("Hex0", Hex0, n*n);
  }
  if (Port_patch) {
    /* No comment calls it. It makes the matrix of all atoms from that of the first spin: it clears n*n elements of H and
     * then adds at n*(Bnum+j)+Anum+i, with Anum and Bnum from 1 (lines 4654-4677). These places start at n+1 and end at
     * n*n+n, so that the last n+1 of them lie behind what it has cleared. The block holds (n+1)*(n+1) elements: other
     * values where the function clears them, and zeros behind. */
    int Port_k, Port_size = (n+1)*(n+1), *Port_MP = (int*)malloc(sizeof(int)*(atomnum+1));
    double *Port_H = (double*)malloc(sizeof(double)*Port_size);
    for (Port_k = 0; Port_k < Port_size; Port_k++) Port_H[Port_k] = Port_k < n*n ? 7777.0 : 0.0;
    Port_Cluster_DFT_Col_Patch2Full_Cluster(nh[0], Port_H, Port_MP);
    Port_i("MP", Port_MP + 1, atomnum);
    Port_d("H", Port_H, Port_size);
    free(Port_MP);
    free(Port_H);
  }
}

double __real_Cluster_DFT_Col(PORT_CLUSTER_COL_PARAMETERS);
double __wrap_Cluster_DFT_Col(PORT_CLUSTER_COL_PARAMETERS)
{
  int Port_switch;
  double Port_time;
  if (!strcasecmp(mode, "dos") && Port_enters("Cluster_DFT_Dosout")) return Port_cluster_dos(SpinP_switch, nh, iHNL, CntOLP);
  if (!Port_enters("Cluster_DFT_OptOrb")) {
    Port_time = __real_Cluster_DFT_Col(PORT_CLUSTER_COL_ARGUMENTS);
    if (!strcasecmp(mode, "scf")) Port_cluster_functions(PORT_CLUSTER_COL_ARGUMENTS);
    return Port_time;
  }
  Port_states();
  if (Port_part("exchange")) Port_exchange(EXX_SYSTEM_CLUSTER, 0.0);
  Port_switch = Port_coupling();
  Port_time = Port_Cluster_DFT_OptOrb_Cluster_DFT(mode, SCF_iter, SpinP_switch, Port_C, Port_ko, nh, NULL, CntOLP, CDM, EDM,
                                                  Port_exx, Port_exx_CDM, NULL, Eele0, Eele1);
  if (g_exx_switch) Port_exchange_shown(NULL);
  SO_switch = Port_switch; g_exx_switch = 0;
  return Port_energies(mode, Port_time, Eele0, Eele1);
}

#define PORT_OPTICAL_PARAMETERS char *mode, int SCF_iter, int SpinP_switch, double **Cluster_ko, double *****nh, \
    double *****ImNL, double ****OLP0, double *****CDM, double *****EDM, EXX_t *exx, dcomplex ****exx_CDM, double *Uexx, \
    double Eele0[2], double Eele1[2], int myworld1, int *NPROCS_ID1, int *Comm_World1, int *NPROCS_WD1, \
    int *Comm_World_StartID1, MPI_Comm *MPI_CommWD1, int *is2, int *ie2, double *Ss, double *Cs, double *Hs, double *CDM1, \
    int size_H1, int *SP_NZeros, int *SP_Atoms, double **EVec1, double *Work1
#define PORT_OPTICAL_ARGUMENTS mode, SCF_iter, SpinP_switch, Cluster_ko, nh, ImNL, OLP0, CDM, EDM, exx, exx_CDM, Uexx, \
    Eele0, Eele1, myworld1, NPROCS_ID1, Comm_World1, NPROCS_WD1, Comm_World_StartID1, MPI_CommWD1, is2, ie2, Ss, Cs, Hs, \
    CDM1, size_H1, SP_NZeros, SP_Atoms, EVec1, Work1
double __real_Cluster_DFT_Optical_ScaLAPACK(PORT_OPTICAL_PARAMETERS);
double __wrap_Cluster_DFT_Optical_ScaLAPACK(PORT_OPTICAL_PARAMETERS)
{
  int Port_switch;
  double Port_time;
  if (!Port_enters("Cluster_DFT_Optical")) return __real_Cluster_DFT_Optical_ScaLAPACK(PORT_OPTICAL_ARGUMENTS);
  Port_states();
  Port_switch = Port_coupling();
  Port_time = Cluster_DFT_Optical(mode, SCF_iter, SpinP_switch, Port_C, Port_ko, nh, ImNL, OLP0, CDM, EDM, exx, exx_CDM,
                                  Uexx, Eele0, Eele1);
  SO_switch = Port_switch;
  return Port_energies(mode, Port_time, Eele0, Eele1);
}

#define PORT_LOCALIZED_PARAMETERS char *mode, int SCF_iter, int SpinP_switch, int n, int TNum_LNOs, double **ko, \
    double *****nh, double ****CntOLP, double *****CDM, double *****EDM, double Eele0[2], double Eele1[2], int myworld1, \
    int *NPROCS_ID1, int *Comm_World1, int *NPROCS_WD1, int *Comm_World_StartID1, MPI_Comm *MPI_CommWD1, int *MP, int *is2, \
    int *ie2, double **Ss_LNO, double *Cs, double *Hs, double *CDM1, double *EDM1, double *PDM1, int size_H1, \
    int *SP_NZeros, int *SP_Atoms, double **EVec1, double *Work1
#define PORT_LOCALIZED_ARGUMENTS mode, SCF_iter, SpinP_switch, n, TNum_LNOs, ko, nh, CntOLP, CDM, EDM, Eele0, Eele1, \
    myworld1, NPROCS_ID1, Comm_World1, NPROCS_WD1, Comm_World_StartID1, MPI_CommWD1, MP, is2, ie2, Ss_LNO, Cs, Hs, CDM1, \
    EDM1, PDM1, size_H1, SP_NZeros, SP_Atoms, EVec1, Work1
double __real_Cluster_DFT_Col_LNO(PORT_LOCALIZED_PARAMETERS);
double __wrap_Cluster_DFT_Col_LNO(PORT_LOCALIZED_PARAMETERS)
{
  if (Port_enters("Set_ContMat_Cluster_LNO")) {
    /* The matrices in the basis of the localized orbitals, which the solver makes in distributed form. */
    int Port_s, Port_k, Port_n = Port_orbitals() + 1, *Port_MP = (int*)malloc(sizeof(int)*(atomnum+1));
    double **Port_S[2], **Port_H[2];
    for (Port_s = 0; Port_s < 2; Port_s++) { Port_S[Port_s] = Port_matrix(Port_n); Port_H[Port_s] = Port_matrix(Port_n); }
    Set_ContMat_Cluster_LNO(CntOLP, nh, Port_S, Port_H, Port_MP);
    Port_i("MP", Port_MP + 1, atomnum);
    for (Port_s = 0; Port_s <= SpinP_switch; Port_s++) for (Port_k = 0; Port_k <= (int)Port_S[Port_s][0][0]; Port_k++) {
      Port_d("S", Port_S[Port_s][Port_k] + !!Port_k, Port_k ? (int)Port_S[Port_s][0][0] : 1);
      Port_d("H", Port_H[Port_s][Port_k] + !!Port_k, Port_k ? (int)Port_S[Port_s][0][0] : 1);
    }
    for (Port_s = 0; Port_s < 2; Port_s++) {
      for (Port_k = 0; Port_k < Port_n; Port_k++) { free(Port_S[Port_s][Port_k]); free(Port_H[Port_s][Port_k]); }
      free(Port_S[Port_s]); free(Port_H[Port_s]);
    }
    free(Port_MP);
  }
  return __real_Cluster_DFT_Col_LNO(PORT_LOCALIZED_ARGUMENTS);
}

void __real_Initial_CntCoes2(double *****nh, double *****OLP);
void __wrap_Initial_CntCoes2(double *****nh, double *****OLP)
{
  (Port_enters("Initial_CntCoes") ? Initial_CntCoes : __real_Initial_CntCoes2)(nh, OLP);
}

void __real_Population_Analysis_Wannier2(char *argv[]);
void __wrap_Population_Analysis_Wannier2(char *argv[])
{
  (Port_enters("Population_Analysis_Wannier") ? Population_Analysis_Wannier : __real_Population_Analysis_Wannier2)(argv);
}

void __real_Unfolding_Bands(int SpinP_switch, double *****nh, double *****ImNL, double ****CntOLP);
void __wrap_Unfolding_Bands(int SpinP_switch, double *****nh, double *****ImNL, double ****CntOLP)
{
  if (!Port_enters("Unfolding_Bands.c")) { __real_Unfolding_Bands(SpinP_switch, nh, ImNL, CntOLP); return; }
  /* The former caller passed the points of Unfolding.kpoint, which Input_std reads. */
  Port_Unfolding_Bands_c_Unfolding_Bands(unfold_Nkpoint, unfold_kpoint, SpinP_switch, nh, ImNL, CntOLP);
}

/* ---------------- functions that nothing calls ---------------- */

/* Comments call two further schemes of Mixing_H.c in place of the one that the unit uses (lines 47-55). */
void Port_Mixing_H_Pulay_Mixing_H_MultiSecant(int MD_iter, int SCF_iter, int SCF_iter0);
void Port_Mixing_H_Pulay_Mixing_H_with_One_Shot_Hessian(int MD_iter, int SCF_iter, int SCF_iter0);
double __real_Mixing_H(int MD_iter, int SCF_iter, int SCF_iter0);
double __wrap_Mixing_H(int MD_iter, int SCF_iter, int SCF_iter0)
{
  if (SCF_iter < Pulay_SCF || !Port_enters("Mixing_H")) return __real_Mixing_H(MD_iter, SCF_iter, SCF_iter0);
  if (Port_part("Pulay_Mixing_H_MultiSecant")) Port_Mixing_H_Pulay_Mixing_H_MultiSecant(MD_iter, SCF_iter, SCF_iter0);
  if (Port_part("Pulay_Mixing_H_with_One_Shot_Hessian"))
    Port_Mixing_H_Pulay_Mixing_H_with_One_Shot_Hessian(MD_iter, SCF_iter, SCF_iter0);
  if (SCF_iter0 == 1) NormRD[0] = 1.0;
  return 0.0;
}

/* The same for the localized orbitals of a collinear run (LNO.c:55-65). Both functions take the orbitals from the density
 * matrix in every mode. The built one has a mode of its own for the first step of the cluster solver, which has no
 * density matrix yet (lines 1336-1347, DFT.c:552): that call stays with it. */
#define PORT_LNO_PARAMETERS char *mode, int SCF_iter, double ****OLP0, double *****Hks, double *****CDM
double Port_LNO_LNO_Col_Schur(PORT_LNO_PARAMETERS);
double Port_LNO_LNO_Col_Projection(PORT_LNO_PARAMETERS);
double __real_LNO(PORT_LNO_PARAMETERS);
double __wrap_LNO(PORT_LNO_PARAMETERS)
{
  if (SpinP_switch == 3 || !strcmp(mode, "guess") || !Port_enters("LNO")) return __real_LNO(mode, SCF_iter, OLP0, Hks, CDM);
  return (Port_part("LNO_Col_Schur") ? Port_LNO_LNO_Col_Schur : Port_LNO_LNO_Col_Projection)(mode, SCF_iter, OLP0, Hks, CDM);
}

/* The same for the optimization of one set of orbitals for each species (Opt_Contraction.c:104-138). */
#define PORT_CONTRACTION_PARAMETERS int orbitalOpt_iter, double TotalE, double *****H, double *****OLP, double *****CDM, \
    double *****EDM, double ****His_CntCoes, double ****His_D_CntCoes, double ****His_CntCoes_Species, \
    double ****His_D_CntCoes_Species, double *His_OrbOpt_Etot, double **OrbOpt_Hessian
double Port_Opt_Contraction_Species_Opt_Contraction_EDIIS(PORT_CONTRACTION_PARAMETERS);
double __real_Opt_Contraction(PORT_CONTRACTION_PARAMETERS);
double __wrap_Opt_Contraction(PORT_CONTRACTION_PARAMETERS)
{
  return (ACnt_switch == 1 && Port_enters("Opt_Contraction") ? Port_Opt_Contraction_Species_Opt_Contraction_EDIIS
                                                             : __real_Opt_Contraction)(
      orbitalOpt_iter, TotalE, H, OLP, CDM, EDM, His_CntCoes, His_D_CntCoes, His_CntCoes_Species, His_D_CntCoes_Species,
      His_OrbOpt_Etot, OrbOpt_Hessian);
}

/* The same for the orbital moments (Orbital_Moment.c:35-39). */
void Port_Orbital_Moment_OM_onsite(char *mode);
void __real_Orbital_Moment(char *mode);
void __wrap_Orbital_Moment(char *mode)
{
  (Port_enters("Orbital_Moment") ? Port_Orbital_Moment_OM_onsite : __real_Orbital_Moment)(mode);
}

/* Three tests of the poles of the recursion method. No comment calls them. init makes these poles for that solver alone
 * (init.c:121-129), and Input_std ends every run that asks for it (Input_std.c:756-762), so that a run leaves the arrays
 * of Allocate_Arrays.c:367-369 unset. Here they get the values that init would give them. The tests keep nothing and print
 * their sums themselves, with fifteen decimals. */
void Port_init_MM(void);
void Port_init_Matsubara(void);
void Port_init_HGF(void);
void __real_init(void);
void __wrap_init(void)
{
  int Port_k;
  __real_init();
  /* zero_cfrac passes a leading dimension of 2*POLES to LAPACK. */
  if (POLES <= 0 || !Port_enters("init")) return;
  zero_cfrac(POLES, zp, Rp);
  for (Port_k = 0; Port_k < POLES; Port_k++) { Ep[Port_k].r = 0.0; Ep[Port_k].i = zp[Port_k].i/Beta; }
  if (Port_part("MM")) Port_init_MM();
  if (Port_part("Matsubara")) Port_init_Matsubara();
  if (Port_part("HGF")) Port_init_HGF();
}

/* The spin directions of the Wannier functions, which a comment calls in a noncollinear run that plots them, before
 * Generate_Wannier.c frees the coefficients (lines 3964-3966). Here the call stands behind Generate_Wannier, in every
 * noncollinear run, and the coefficients have plain values, in three cells of which the last one lies outside the range
 * of the function. It keeps nothing and prints its sums itself, with twelve decimals. */
void Port_Generate_Wannier_Calc_SpinDirection_WF(int rnum, int **rvect);
extern dcomplex *****Wannier_Coef;

static void Port_spin_direction(void)
{
  int Port_cells[3][3] = {{0, 1, 4}, {0, 0, 0}, {0, -1, 0}}, *Port_rows[3] = {Port_cells[0], Port_cells[1], Port_cells[2]};
  int r, spin, orbit, Gc_AN, i, Port_seed = 0;
  Wannier_Coef = (dcomplex*****)malloc(sizeof(dcomplex****)*3);
  for (r = 0; r < 3; r++) {
    Wannier_Coef[r] = (dcomplex****)malloc(sizeof(dcomplex***)*2);
    for (spin = 0; spin < 2; spin++) {
      Wannier_Coef[r][spin] = (dcomplex***)malloc(sizeof(dcomplex**)*Wannier_Func_Num);
      for (orbit = 0; orbit < Wannier_Func_Num; orbit++) {
        Wannier_Coef[r][spin][orbit] = (dcomplex**)malloc(sizeof(dcomplex*)*(atomnum+1));
        for (Gc_AN = 1; Gc_AN <= atomnum; Gc_AN++) {
          int Port_n = Spe_Total_CNO[WhatSpecies[Gc_AN]];
          Wannier_Coef[r][spin][orbit][Gc_AN] = (dcomplex*)malloc(sizeof(dcomplex)*Port_n);
          for (i = 0; i < Port_n; i++, Port_seed++)
            Wannier_Coef[r][spin][orbit][Gc_AN][i] = Complex(Port_value(Port_seed), Port_value(3*Port_seed + 1));
        }
      }
    }
  }
  Port_Generate_Wannier_Calc_SpinDirection_WF(3, Port_rows);
}

void __real_Generate_Wannier(char *inputfile);
void __wrap_Generate_Wannier(char *inputfile)
{
  __real_Generate_Wannier(inputfile);
  if (SpinP_switch == 3 && Port_enters("Generate_Wannier")) Port_spin_direction();
}

/* Port_repeatable.c calls this behind DFT. Its last lines hold the call in a comment (DFT.c:2523). */
void Port_DFT_Output_Energies_Forces(FILE *fp);
void Port_leaves_DFT(void)
{
  if (Port_enters("DFT")) Port_DFT_Output_Energies_Forces(stdout);
}

/* ---------------- a driver of its own ---------------- */

/* TRAN_Band.c runs at the entry of DFT. */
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

/* These stand for the callees in both programs. Without this file the Rust library reports such a call and exits. */

double Port_FermiFunc_three_arguments(double x, int spin, int orb)
{
  /* The two arguments that the reference has added are read only for empty states (openmx_common.c:979-993). */
  return FermiFunc(x, spin, orb, NULL, NULL);
}

/* Shows what the solver has made for the density of states. */
int Port_Save_DOS_Col_unresolved(double ******Residues, double ****OLP0, double ***EVal, int *Msize)
{
  int spin, Mc_AN, Gc_AN, h_AN, i, j;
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
int Port_Get_OneD_HS_Col_TRAN_Band_arguments(int set_flag, double ****RH, double *H1, double *Port_dropped, int *MP,
    int *order_GA, int *My_NZeros, int *is1, int *is2)
{
  return Get_OneD_HS_Col(set_flag, RH, H1, MP, order_GA, My_NZeros, is1, is2);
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

/* Port_repeatable.c calls this at the entry of DFT. */
void Port_enters_DFT(void)
{
  int Port_k;
  if (!Port_enters("TRAN_Band")) return;
  for (Port_k = 0; Port_k < 2; Port_k++) {
    double Port_time;
    Port_grid_data();
    Port_time = Port_TRAN_Band_TRAN_Band();
    Port_d("time", &Port_time, 1);
  }
  Port_end();
}
