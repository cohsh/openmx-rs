/* Link this observer separately against the original DFTD3vdW_init.c and
 * openmx_common.c, and against the Rust source library. Run on one rank.
 * The original leaves element zero undefined, so only test elements 1..94
 * and its explicit errors for negative and excessive atomic numbers. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include "openmx_common.h"
#include "Port_observer.h"
#include "Port_d3.h"

/* Observe both orders of every pair. Slots past maxcn_dftD are not written. */
static int Port_tables(int Port_damp)
{
  int i, j, iadr, jadr, Port_slots = 0;
  printf("D3 TABLE %d %d\n", Port_damp, SpeciesNum);
  Port_i("D3 Z", Spe_WhatAtom, SpeciesNum);
  Port_i("D3 CN", maxcn_dftD, SpeciesNum);
  for (i=0; i<SpeciesNum; i++)
    if (maxcn_dftD[i]<1 || maxcn_dftD[i]>5) return 0;
  for (i=0; i<SpeciesNum; i++)
    for (j=0; j<SpeciesNum; j++) {
      double Port_values[3 + 5*5*3];
      int Port_n = 0;
      Port_values[Port_n++] = r0ab_dftD[i][j];
      Port_values[Port_n++] = r2r4ab_dftD[i][j];
      Port_values[Port_n++] = rcovab_dftD[i][j];
      for (iadr=0; iadr<maxcn_dftD[i]; iadr++)
        for (jadr=0; jadr<maxcn_dftD[j]; jadr++) {
          for (int k=0; k<3; k++) Port_values[Port_n++] = C6ab_dftD[i][j][iadr][jadr][k];
          Port_slots++;
        }
      for (int k=0; k<Port_n; k++) if (!isfinite(Port_values[k])) return 0;
      printf("D3 PAIR %d %d", i, j);
      Port_d("", Port_values, Port_n);
    }
  printf("D3 TOTALS %d %d\n", SpeciesNum*SpeciesNum, Port_slots);
  return 1;
}

static int Port_run(int Port_verbose, int Port_invalid)
{
  static int Port_all[94], Port_repeated[] = {1, 1, 2};
  alloc_first[37] = 1;
  if (Port_invalid) {
    SpeciesNum = 1;
    Spe_WhatAtom = &Port_invalid;
    printf("D3 INVALID %d\n", Port_invalid);
    DFTD3vdW_init(1); /* The original calls MPI_Finalize and exits with status zero. */
    return 0;
  }
  for (int i=0; i<PORT_RUNS(Port_all); i++) {
    Port_all[i] = i+1;
    snprintf(Atom_Symbol[i+1], sizeof(Atom_Symbol[i+1]), "Z%d", i+1);
  }
  if (!Port_verbose) Port_case_limit_c6();
  level_stdout = Port_verbose ? 2 : 1;
  SpeciesNum = Port_verbose ? PORT_RUNS(Port_repeated) : PORT_RUNS(Port_all);
  Spe_WhatAtom = Port_verbose ? Port_repeated : Port_all;
  s6_dftD = 1.0;
  s8_dftD = 0.75;
  sr6_dftD = 1.125;
  a1_dftD = 0.375;
  a2_dftD = 4.25;
  cncut_dftD = 20.0;
  rcut_dftD = 50.0;
  tv[1][1] = 10.0;
  tv[2][2] = 8.0;
  tv[3][3] = 5.0;
  for (int Port_damp=1; Port_damp<=2; Port_damp++) {
    DFTD3_damp_dftD = Port_damp;
    /* Reinitialize with a different order and the same allocated dimensions. */
    if (Port_damp==2)
      for (int i=0; i<SpeciesNum/2; i++) {
        int j = SpeciesNum-1-i, Port_old = Spe_WhatAtom[i];
        Spe_WhatAtom[i] = Spe_WhatAtom[j];
        Spe_WhatAtom[j] = Port_old;
      }
    for (int MD_iter=1; MD_iter<=8; MD_iter++) {
      int Port_mask = 8-MD_iter;
      DFTD_IntDir1 = Port_mask & 1;
      DFTD_IntDir2 = (Port_mask >> 1) & 1;
      DFTD_IntDir3 = (Port_mask >> 2) & 1;
      tv[1][2] = (MD_iter-1)*0.25;
      tv[2][3] = (Port_damp-1)*1.5;
      DFTD3vdW_init(MD_iter);
      double Port_parameters[] = {k1_dftD, k2_dftD, k3_dftD, sr8_dftD, alp6_dftD, alp8_dftD};
      for (int k=0; k<PORT_RUNS(Port_parameters); k++) if (!isfinite(Port_parameters[k])) return 0;
      printf("D3 CELL %d %d %d %d %d %d %d %d %d %d ", Port_damp, MD_iter, Port_mask,
             alloc_first[37], n1_DFT_D, n2_DFT_D, n3_DFT_D, n1_CN_DFT_D, n2_CN_DFT_D, n3_CN_DFT_D);
      Port_d("parameters", Port_parameters, PORT_RUNS(Port_parameters));
    }
    if (!Port_tables(Port_damp)) return 0;
  }
  return 1;
}

int main(int argc, char **argv)
{
  int Port_verbose = 0, Port_invalid = 0;
  if (argc==2 && !strcmp(argv[1], "verbose")) Port_verbose = 1;
  else if (argc==2 && !strcmp(argv[1], "below")) Port_invalid = -1;
  else if (argc==2 && !strcmp(argv[1], "above")) Port_invalid = 95;
  else if (argc!=1) return 2;
  Port_start(&argc, &argv);
  int Port_ok = Port_nproc==1 && Port_run(Port_verbose, Port_invalid);
  if (MPI_Finalize()!=MPI_SUCCESS || !Port_ok) return 1;
  puts("END Port_d3");
  return fflush(stdout) || ferror(stdout);
}
