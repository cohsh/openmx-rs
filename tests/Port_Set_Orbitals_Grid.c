/* Test-only raw-state fixture for the actual C/Rust orbital-grid entries.
 * It supplies inputs and observes system calls; all orbital formulas and
 * Comp2Real initialization are provided by the corresponding implementation.
 */
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <omp.h>
#include "mpi.h"

/* Exact raw declarations used here from the fixed openmx_common.h. Extern
 * declarations keep the fixture from supplying tentative copies of product
 * globals or requesting GCC's optional overalignment for those copies. */
typedef float Type_Orbs_Grid;
extern int Matomnum, atomnum, List_YOUSO[60], Ngrid1, Ngrid2, Ngrid3;
extern int *WhatSpecies, *GridN_Atom, *G2ID, *FNAN, *F_G2M, *M2G, *F_M2G;
extern int **natn, **ncn, **GridListAtom, **CellListAtom, **NumOLG, ***GListTAtoms1;
extern int *Spe_Total_NO, *Spe_Total_CNO, *Spe_MaxL_Basis, *Spe_Num_Mesh_PAO;
extern int **Spe_Num_Basis, **Spe_Num_CBasis, **Spe_Specified_Num;
extern double gtv[4][4], **Gxyz, **atv, *time_per_atom, **Spe_PAO_RV;
extern double ****Spe_PAO_RWF, ***CntCoes;
extern Type_Orbs_Grid ***Orbs_Grid, ****Orbs_Grid_FNAN;
extern MPI_Comm mpi_comm_level1;
extern double Set_Orbitals_Grid(int Cnt_kind);
#ifdef PORT_DORBITALS
extern double Set_dOrbitals_Grid(int Cnt_kind);
extern double Set_dOrbitals_Grid_xyz(int Cnt_kind, int xyz);
#endif

enum { Port_atoms = 4, Port_local = 2, Port_points = 13, Port_basis = 52,
       Port_l = 5, Port_mesh = 11, Port_workers = 4, Port_live_limit = 64 };
/* 0 preserves the accepted orbital fixture; 1 and 2 select its derivative
 * counterparts. Derivative calls hold 5 outer plus 30 callee allocations. */
static int Port_entry;
static int Port_active, Port_clock, Port_count[Port_workers];
static int Port_grid[Port_workers][128], Port_team[Port_workers][128];
static int Port_allocations[Port_workers], Port_frees[Port_workers];
static void *Port_live[Port_workers][Port_live_limit];

extern void *__real_malloc(size_t);
extern void __real_free(void *);
extern void __real_Get_Grid_XYZ(int, double[4]);
extern void Set_Comp2Real(void);

static void Port_require(int Port_ok) { if (!Port_ok) abort(); }

void *__wrap_malloc(size_t Port_size) {
  void *Port_p = __real_malloc(Port_size);
  Port_require(Port_p != NULL);
  if (Port_active) {
    int OMPID = omp_get_thread_num(), i;
    Port_require(OMPID < Port_workers);
    for (i = 0; i < Port_live_limit && Port_live[OMPID][i]; i++) {}
    Port_require(i < Port_live_limit);
    Port_live[OMPID][i] = Port_p;
    Port_allocations[OMPID]++;
  }
  return Port_p;
}

void __wrap_free(void *Port_p) {
  if (Port_active) {
    int OMPID = omp_get_thread_num(), i;
    Port_require(OMPID < Port_workers);
    for (i = 0; i < Port_live_limit && Port_live[OMPID][i] != Port_p; i++) {}
    Port_require(i < Port_live_limit);
    Port_live[OMPID][i] = NULL;
    Port_frees[OMPID]++;
  }
  __real_free(Port_p);
}

void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_p) { __wrap_free(Port_p); }
void __wrap_dtime(double *Port_t) { *Port_t = (double)Port_clock++ / 8.0; }
void __wrap_port_dtime(double *Port_t) { __wrap_dtime(Port_t); }

void __wrap_Get_Grid_XYZ(int GN, double xyz[4]) {
  int OMPID = omp_get_thread_num(), n = Port_count[OMPID]++;
  Port_require(OMPID < Port_workers && n < 128);
  Port_grid[OMPID][n] = GN;
  Port_team[OMPID][n] = omp_get_num_threads();
  __real_Get_Grid_XYZ(GN, xyz);
}

static void *Port_zero(size_t Port_n, size_t Port_size) {
  void *Port_p = calloc(Port_n, Port_size);
  Port_require(Port_p != NULL);
  return Port_p;
}

static void Port_setup(int myid, int numprocs) {
  Matomnum = Port_local;
  atomnum = Port_local * numprocs;
  List_YOUSO[7] = Port_basis;
  List_YOUSO[24] = 2;
  List_YOUSO[25] = Port_l - 1;
  Ngrid1 = Ngrid2 = Ngrid3 = 8;
  for (int i = 1; i <= 3; i++) gtv[i][i] = .125;
  Gxyz = Port_zero(Port_atoms + 1, sizeof(*Gxyz));
  atv = Port_zero(2, sizeof(*atv));
  for (int i = 0; i < 2; i++) atv[i] = Port_zero(4, sizeof(**atv));
  atv[1][1] = .25;
  atv[1][2] = -.125;
  WhatSpecies = Port_zero(Port_atoms + 1, sizeof(*WhatSpecies));
  GridN_Atom = Port_zero(Port_atoms + 1, sizeof(*GridN_Atom));
  time_per_atom = Port_zero(Port_atoms + 1, sizeof(*time_per_atom));
  G2ID = Port_zero(Port_atoms + 1, sizeof(*G2ID));
  FNAN = Port_zero(Port_atoms + 1, sizeof(*FNAN));
  F_G2M = Port_zero(Port_atoms + 1, sizeof(*F_G2M));
  /* Defined test-input profile for the derivative remote contracted call:
   * the original callee reads M2G[Mh_AN], not F_M2G[Mh_AN]. Supply every
   * referenced index in this fixture only. This does not repair or certify
   * the original production allocation, which has only Matomnum+2 entries. */
  M2G = Port_zero((Port_entry == 1 ? Port_atoms : Port_local) + 1, sizeof(*M2G));
  F_M2G = Port_zero(Port_atoms + 1, sizeof(*F_M2G));
  natn = Port_zero(Port_atoms + 1, sizeof(*natn));
  ncn = Port_zero(Port_atoms + 1, sizeof(*ncn));
  for (int Gc_AN = 1; Gc_AN <= atomnum; Gc_AN++) {
    Gxyz[Gc_AN] = Port_zero(4, sizeof(**Gxyz));
    Gxyz[Gc_AN][1] = (Gc_AN - 1) * .125;
    G2ID[Gc_AN] = (Gc_AN - 1) / Port_local;
    F_G2M[Gc_AN] = (Gc_AN - 1 - myid * Port_local + atomnum) % atomnum + 1;
    F_M2G[F_G2M[Gc_AN]] = Gc_AN;
    natn[Gc_AN] = Port_zero(3, sizeof(**natn));
    ncn[Gc_AN] = Port_zero(3, sizeof(**ncn));
    FNAN[Gc_AN] = 2;
    natn[Gc_AN][0] = Gc_AN;
    natn[Gc_AN][1] = (Gc_AN - 1) / 2 * 2 + (Gc_AN % 2) + 1;
    natn[Gc_AN][2] = (Gc_AN - 1 + Port_local) % atomnum + 1;
    ncn[Gc_AN][2] = 1;
  }
  for (int Mc_AN = 1; Mc_AN <= (Port_entry == 1 ? atomnum : Matomnum); Mc_AN++)
    M2G[Mc_AN] = F_M2G[Mc_AN];
  Spe_Total_NO = Port_zero(1, sizeof(*Spe_Total_NO));
  Spe_Total_CNO = Port_zero(1, sizeof(*Spe_Total_CNO));
  Spe_MaxL_Basis = Port_zero(1, sizeof(*Spe_MaxL_Basis));
  Spe_Num_Mesh_PAO = Port_zero(1, sizeof(*Spe_Num_Mesh_PAO));
  Spe_Num_Basis = Port_zero(1, sizeof(*Spe_Num_Basis));
  Spe_Num_CBasis = Port_zero(1, sizeof(*Spe_Num_CBasis));
  Spe_Specified_Num = Port_zero(1, sizeof(*Spe_Specified_Num));
  Spe_PAO_RV = Port_zero(1, sizeof(*Spe_PAO_RV));
  Spe_PAO_RWF = Port_zero(1, sizeof(*Spe_PAO_RWF));
  Spe_Total_NO[0] = 50;
  Spe_Total_CNO[0] = 25;
  Spe_MaxL_Basis[0] = Port_l - 1;
  Spe_Num_Mesh_PAO[0] = Port_mesh;
  Spe_Num_Basis[0] = Port_zero(Port_l, sizeof(**Spe_Num_Basis));
  Spe_Num_CBasis[0] = Port_zero(Port_l, sizeof(**Spe_Num_CBasis));
  Spe_Specified_Num[0] = Port_zero(Port_basis, sizeof(**Spe_Specified_Num));
  Spe_PAO_RV[0] = Port_zero(Port_mesh, sizeof(**Spe_PAO_RV));
  Spe_PAO_RWF[0] = Port_zero(Port_l, sizeof(**Spe_PAO_RWF));
  const double Port_radii[Port_mesh] = {.03125, .0625, .125, .25, .5, 1., 2., 4., 8., 16., 32.};
  memcpy(Spe_PAO_RV[0], Port_radii, sizeof(Port_radii));
  for (int L0 = 0; L0 < Port_l; L0++) {
    Spe_Num_Basis[0][L0] = 2;
    Spe_Num_CBasis[0][L0] = 1;
    Spe_PAO_RWF[0][L0] = Port_zero(2, sizeof(***Spe_PAO_RWF));
    for (int Mul0 = 0; Mul0 < 2; Mul0++) {
      Spe_PAO_RWF[0][L0][Mul0] = Port_zero(Port_mesh, sizeof(****Spe_PAO_RWF));
      for (int m = 0; m < Port_mesh; m++)
        Spe_PAO_RWF[0][L0][Mul0][m] = .125 * (L0 + 1) + .03125 * Mul0 + .00390625 * m * m;
    }
  }
  CntCoes = Port_zero(Port_atoms + 1, sizeof(*CntCoes));
  for (int i = 0; i < Port_basis; i++) Spe_Specified_Num[0][i] = 2;
  for (int Mc_AN = 0; Mc_AN <= Port_atoms; Mc_AN++) {
    CntCoes[Mc_AN] = Port_zero(Port_basis, sizeof(**CntCoes));
    for (int i = 0; i < Port_basis; i++) {
      CntCoes[Mc_AN][i] = Port_zero(2, sizeof(***CntCoes));
      CntCoes[Mc_AN][i][0] = .5 + .03125 * Mc_AN;
      CntCoes[Mc_AN][i][1] = -.125 + .00390625 * i;
    }
  }
  GridListAtom = Port_zero(Port_local + 1, sizeof(*GridListAtom));
  CellListAtom = Port_zero(Port_local + 1, sizeof(*CellListAtom));
  NumOLG = Port_zero(Port_local + 1, sizeof(*NumOLG));
  GListTAtoms1 = Port_zero(Port_local + 1, sizeof(*GListTAtoms1));
  Orbs_Grid = Port_zero(Port_local + 1, sizeof(*Orbs_Grid));
  Orbs_Grid_FNAN = Port_zero(Port_local + 1, sizeof(*Orbs_Grid_FNAN));
  for (int Mc_AN = 0; Mc_AN <= Port_local; Mc_AN++) {
    GridListAtom[Mc_AN] = Port_zero(Port_points, sizeof(**GridListAtom));
    CellListAtom[Mc_AN] = Port_zero(Port_points, sizeof(**CellListAtom));
    NumOLG[Mc_AN] = Port_zero(3, sizeof(**NumOLG));
    GListTAtoms1[Mc_AN] = Port_zero(3, sizeof(**GListTAtoms1));
    Orbs_Grid[Mc_AN] = Port_zero(Port_points, sizeof(**Orbs_Grid));
    Orbs_Grid_FNAN[Mc_AN] = Port_zero(3, sizeof(**Orbs_Grid_FNAN));
    for (int Nc = 0; Nc < Port_points; Nc++) {
      GridListAtom[Mc_AN][Nc] = (Mc_AN - 1) * 32 + Nc;
      CellListAtom[Mc_AN][Nc] = Nc % 2;
      Orbs_Grid[Mc_AN][Nc] = Port_zero(Port_basis, sizeof(***Orbs_Grid));
    }
    for (int h_AN = 0; h_AN < 3; h_AN++) {
      GListTAtoms1[Mc_AN][h_AN] = Port_zero(Port_points, sizeof(***GListTAtoms1));
      Orbs_Grid_FNAN[Mc_AN][h_AN] = Port_zero(Port_points, sizeof(***Orbs_Grid_FNAN));
      for (int Nog = 0; Nog < Port_points; Nog++)
        Orbs_Grid_FNAN[Mc_AN][h_AN][Nog] = Port_zero(Port_basis, sizeof(****Orbs_Grid_FNAN));
    }
  }
  Set_Comp2Real();
}

static uint32_t Port_mark(int Mc_AN, int h_AN, int Nc, int i) {
  return UINT32_C(0x4ac00000) + (uint32_t)((((Mc_AN * 4 + h_AN) * Port_points) + Nc) * Port_basis + i);
}

static void Port_case(int Port_case_id, int Cnt_kind, int Port_shape, int myid, int numprocs, int Nthrds, int xyz) {
  int Port_sizes[3][2] = {{11, 3}, {1, 0}, {0, 0}};
  int Port_overlap[7] = {10, 1, 4, 7, 0, 3, 8};
  memset(Port_count, 0, sizeof(Port_count));
  memset(Port_allocations, 0, sizeof(Port_allocations));
  memset(Port_frees, 0, sizeof(Port_frees));
  memset(Port_live, 0, sizeof(Port_live));
  Port_clock = 0;
  for (int Gc_AN = 0; Gc_AN <= atomnum; Gc_AN++) time_per_atom[Gc_AN] = 10.0 + Gc_AN;
  for (int Mc_AN = 0; Mc_AN <= Port_local; Mc_AN++) {
    if (Mc_AN) GridN_Atom[M2G[Mc_AN]] = Port_sizes[Port_shape][Mc_AN - 1];
    for (int h_AN = 0; h_AN < 3; h_AN++) {
      NumOLG[Mc_AN][h_AN] = Mc_AN && h_AN == 2 ? (Port_shape == 0 ? (Mc_AN == 1 ? 7 : 2) : (Port_shape == 1 && Mc_AN == 1)) : 0;
      for (int Nog = 0; Nog < NumOLG[Mc_AN][h_AN]; Nog++)
        GListTAtoms1[Mc_AN][h_AN][Nog] = Port_shape == 0 && Mc_AN == 1 ? Port_overlap[Nog] : Nog;
    }
    for (int Nc = 0; Nc < Port_points; Nc++) for (int i = 0; i < Port_basis; i++) {
      uint32_t Port_bits = Port_mark(Mc_AN, 0, Nc, i);
      memcpy(&Orbs_Grid[Mc_AN][Nc][i], &Port_bits, sizeof(Port_bits));
      for (int h_AN = 0; h_AN < 3; h_AN++) {
        Port_bits = Port_mark(Mc_AN, h_AN + 1, Nc, i);
        memcpy(&Orbs_Grid_FNAN[Mc_AN][h_AN][Nc][i], &Port_bits, sizeof(Port_bits));
      }
    }
  }
  Port_active = 1;
  double time0;
#ifdef PORT_DORBITALS
  if (Port_entry == 1) time0 = Set_dOrbitals_Grid(Cnt_kind);
  else if (Port_entry == 2) time0 = Set_dOrbitals_Grid_xyz(Cnt_kind, xyz);
  else
#endif
  time0 = Set_Orbitals_Grid(Cnt_kind);
  Port_active = 0;
  Port_require(time0 == .625 && Port_clock == 6);
  for (int Gc_AN = 0; Gc_AN <= atomnum; Gc_AN++)
    Port_require(time_per_atom[Gc_AN] == 10.0 + Gc_AN + (Gc_AN && G2ID[Gc_AN] == myid ? .125 : 0.));
  for (int OMPID = 0; OMPID < Nthrds; OMPID++) {
    int n = 0;
    for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++) {
      int Port_size = GridN_Atom[M2G[Mc_AN]];
      for (int Nc = OMPID * Port_size / Nthrds; Nc < (OMPID + 1) * Port_size / Nthrds; Nc++) {
        Port_require(Port_grid[OMPID][n] == GridListAtom[Mc_AN][Nc] && Port_team[OMPID][n] == Nthrds);
        n++;
      }
    }
    if (Port_entry != 2 && numprocs == 2) for (int Mc_AN = 1; Mc_AN <= Port_local; Mc_AN++) {
      int Port_size = NumOLG[Mc_AN][2];
      for (int Nog = OMPID * Port_size / Nthrds; Nog < (OMPID + 1) * Port_size / Nthrds; Nog++) {
        int Nc = GListTAtoms1[Mc_AN][2][Nog];
        Port_require(Port_grid[OMPID][n] == GridListAtom[Mc_AN][Nc] && Port_team[OMPID][n] == Nthrds);
        n++;
      }
    }
    Port_require(Port_count[OMPID] == n);
    if (Port_entry == 0)
      Port_require(Port_allocations[OMPID] == 13 * (numprocs == 2 ? 4 : 2) + (Cnt_kind ? 12 * n : 0));
    else
      Port_require(Port_allocations[OMPID] == 5 * (Port_entry != 2 && numprocs == 2 ? 4 : 2) + 5 * (Port_l + 1) * n);
    Port_require(Port_allocations[OMPID] == Port_frees[OMPID]);
    for (int i = 0; i < Port_live_limit; i++) Port_require(Port_live[OMPID][i] == NULL);
  }
  for (int OMPID = Nthrds; OMPID < Port_workers; OMPID++)
    Port_require(Port_count[OMPID] == 0 && Port_allocations[OMPID] == 0 && Port_frees[OMPID] == 0);
  if (Port_entry) printf("ENTRY %d %d\n", Port_entry, xyz);
  printf("CASE %d %d %d %d %d %d\n", Port_case_id, Cnt_kind, Port_shape, myid, numprocs, Nthrds);
  for (int OMPID = 0; OMPID < Nthrds; OMPID++)
    printf("WORKER %d %d %d %d\n", OMPID, Port_count[OMPID], Port_allocations[OMPID], Port_frees[OMPID]);
  int NO0 = Cnt_kind ? 25 : 50, Port_written = 0, Port_untouched = 0;
  for (int Mc_AN = 0; Mc_AN <= Port_local; Mc_AN++)
    for (int h_AN = 0; h_AN < 4; h_AN++)
      for (int Nc = 0; Nc < Port_points; Nc++) {
        printf("ROW %d %d %d", Mc_AN, h_AN, Nc);
        for (int i = 0; i < Port_basis; i++) {
          float Port_value = h_AN ? Orbs_Grid_FNAN[Mc_AN][h_AN - 1][Nc][i] : Orbs_Grid[Mc_AN][Nc][i];
          uint32_t Port_bits;
          memcpy(&Port_bits, &Port_value, sizeof(Port_bits));
          int Port_changed = Mc_AN && i < NO0 && (h_AN == 0 ? Nc < GridN_Atom[M2G[Mc_AN]] : Port_entry != 2 && h_AN == 3 && numprocs == 2 && Nc < NumOLG[Mc_AN][2]);
          if (Port_changed) { Port_require(isfinite(Port_value) && Port_bits != Port_mark(Mc_AN, h_AN, Nc, i)); Port_written++; }
          else { Port_require(Port_bits == Port_mark(Mc_AN, h_AN, Nc, i)); Port_untouched++; }
          printf(" %08" PRIx32, Port_bits);
        }
        putchar('\n');
      }
  printf("END %d %d\n", Port_written, Port_untouched);
}

int main(int argc, char **argv) {
  Port_require((argc == 2 || argc == 3) && sizeof(Type_Orbs_Grid) == sizeof(uint32_t));
  Port_entry = argc == 3 ? atoi(argv[2]) : 0;
#ifdef PORT_DORBITALS
  Port_require(0 <= Port_entry && Port_entry <= 2);
#else
  Port_require(Port_entry == 0);
#endif
  MPI_Init(&argc, &argv);
  mpi_comm_level1 = MPI_COMM_WORLD;
  int myid, numprocs, Nthrds = atoi(argv[1]);
  MPI_Comm_rank(mpi_comm_level1, &myid);
  MPI_Comm_size(mpi_comm_level1, &numprocs);
  Port_require((numprocs == 1 || numprocs == 2) && (Nthrds == 1 || Nthrds == 2 || Nthrds == 4));
  omp_set_dynamic(0);
  omp_set_num_threads(Nthrds);
  Port_setup(myid, numprocs);
  /* Emit each rank as one ordered block without assuming mpirun's stdout merge. */
  char Port_path[64];
  snprintf(Port_path, sizeof(Port_path), "rank-%d.txt", myid);
  Port_require(freopen(Port_path, "wx", stdout) != NULL);
  int Port_kinds[3] = {0, 1, -2};
  for (int xyz = 0; xyz < (Port_entry == 2 ? 4 : 1); xyz++)
    for (int k = 0; k < 3; k++) for (int Port_shape = 0; Port_shape < 3; Port_shape++)
      Port_case(xyz * 9 + k * 3 + Port_shape, Port_kinds[k], Port_shape, myid, numprocs, Nthrds,
                Port_entry == 2 ? xyz : -1);
  Port_require(fclose(stdout) == 0);
  MPI_Finalize();
  return 0;
}
