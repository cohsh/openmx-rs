/* Direct CPU comparison through Set_CoreHoleMatrix, including its private
 * Multiply_OLP. Port_nl_orders enforces a single OpenMP worker per rank:
 * workers sharing a central atom can race on time_per_atom at C600. */
#ifndef PORT_COREHOLE_UNITS_H
#define PORT_COREHOLE_UNITS_H

#include "Port_nonlocal_units.h"
#include "Port_lno_units.h"
#include "Port_local_orbitals.h"

/* Four overlap planes on each side and three channels in each result.
 * The selected atom can have more orbitals than Port_atom_blocks holds. */
enum {
  Port_ch_scaled = 4, Port_ch_real = 8, Port_ch_imag = 11,
  Port_ch_accum = 14, Port_ch_planes = 17
};

/* Seed and check the same extents including margins and unused spin
 * channels. Only OLP_CH[0][Matomnum+1] can receive a remote block. A
 * smaller packet can leave values from an earlier one in the unused tail. */
static void Port_corehole_storage(int neighbors, int width, const double *guard, int initialize)
{
  int received = 0;
  if (!initialize)
    for (int id=0; id<Port_nproc; id++) received += F_Rcv_Num_WK[id];
  for (int m=0; m<=Matomnum+1; m++) {
    int ga = m && m<=Matomnum ? M2G[m] : 0;
    for (int h=0; h<neighbors; h++) {
      int gb = ga && h<=FNAN[ga] ? natn[ga][h] : 0;
      int rows = gb ? Spe_Total_NO[WhatSpecies[ga]] : 0;
      int cols = gb ? Spe_Total_NO[WhatSpecies[gb]] : 0;
      /* C112-114 divides by r before C129-130 disables the scaling. */
      if (gb && h) PORT_REQUIRE(Dis[ga][h]>0.0);
      for (int field=0; field<Port_ch_planes; field++) {
        int remote = received && m==Matomnum+1 && field==Port_ch_scaled;
        int inactive = field>=Port_ch_real &&
          ((field-Port_ch_real)%3>=List_YOUSO[5] || (field>=Port_ch_imag && !SO_switch));
        for (int i=0; i<=width; i++) {
          double *row = OLP[field][m][h][i];
          int used = !inactive && i<rows ? cols : 0;
          if (initialize) memcpy(row, guard, (width+1)*sizeof(*row));
          if (field<Port_ch_scaled)
            for (int j=0; j<used; j++) {
              double value = Port_element(ga, gb, i, j);
              if (field) value = -field*value - h/16.0;
              if (initialize) row[j] = value;
              else PORT_REQUIRE(row[j]==value);
            }
          if (initialize) continue;
          if (remote && i<width) {
            used = width;
            Port_d("remote", row, width);
          }
          PORT_REQUIRE(!memcmp(row+used, guard+used, (width+1-used)*sizeof(*row)));
        }
      }
    }
  }
}

static double Port_corehole_observe(const double *guard, int disabled)
{
  double trace = 0.0;
  Port_overlap_blocks(OLP_CH[0], M2G, Matomnum, Port_verify_overlap);
  PORT_FOR_LOCAL_ORBITALS(m, ga, rows, Spe_Total_NO) {
    for (int h=0; h<=FNAN[ga]; h++) {
      int gb = natn[ga][h], cols = Spe_Total_NO[WhatSpecies[gb]];
      printf("core pair=%d,%d,%d local=%d\n", ga, h, gb, F_G2M[gb]<=Matomnum);
      for (int i=0; i<rows; i++) {
        /* The active CPU release fixes fac=1 and fac2=0 at C129-130. */
        for (int d=0; d<Port_ch_scaled; d++) {
          double *row = OLP_CH[d][m][h][i];
          PORT_REQUIRE(!memcmp(row, OLP[d][m][h][i], cols*sizeof(*row)));
          Port_d("OLP_CH", row, cols);
        }
        for (int p=0; p<List_YOUSO[5]; p++) {
          double *re = HCH[p][m][h][i], *im = iHCH[p][m][h][i], *sum = iHNL[p][m][h][i];
          Port_d("HCH", re, cols);
          if (SO_switch) {
            Port_d("iHCH", im, cols);
            Port_d("iHNL", sum, cols);
          }
          for (int j=0; j<cols; j++) {
            PORT_REQUIRE(isfinite(re[j]) && re[j]!=guard[j]);
            if (disabled) PORT_REQUIRE(re[j]==0.0);
            if (p==2 && !VPS_j_dependency[WhatSpecies[Core_Hole_Atom]]) PORT_REQUIRE(re[j]==0.0);
            if (SO_switch) {
              PORT_REQUIRE(isfinite(im[j]) && im[j]!=guard[j]);
              PORT_REQUIRE(sum[j]==guard[j]+im[j]);
              if (disabled) PORT_REQUIRE(im[j]==0.0);
            }
          }
          if (!h && p<2) trace += re[i];
        }
      }
    }
  }
  return trace;
}

/* Two radial functions of the selected order test the mul==0 restriction.
 * For s, a following p shell also takes the l!=0 arm. For p, d and f the
 * leading s functions give the selected shell a nonzero column offset. */
static void Port_corehole_series(int me, int size, int kind, int spin, int dependency,
                                 int l, int enabled, int zero_penalty)
{
  static const char *orbitals[] = {"s", "p", "d", "f"};
  static int basis[Supported_MaxL+1];
  Port_nl_prepare(me, size, kind, spin);
  Core_Hole_Atom = 1;
  core_hole_state_flag = 1;
  F_CH_flag = enabled;
  strcpy(Core_Hole_Orbital, orbitals[l]);
  int target = WhatSpecies[Core_Hole_Atom];
  VPS_j_dependency[target] = dependency;
  memset(basis, 0, sizeof(basis));
  if (kind==3) {
    /* A single copy of each shell puts f at the very end of each row. */
    for (int k=0; k<=3; k++) basis[k] = 1;
    Spe_MaxL_Basis[target] = 3;
  } else {
    basis[0] = 2;
    basis[l ? l : 1] = l ? 2 : 1;
    Spe_MaxL_Basis[target] = l ? l : 1;
  }
  Spe_Num_Basis[target] = basis;
  int width = 0;
  for (int k=0; k<=Spe_MaxL_Basis[target]; k++) width += basis[k]*(2*k+1);
  PORT_REQUIRE(width<=PORT_NL_PROJ);
  Spe_Total_NO[target] = List_YOUSO[7] = width;
  /* The cluster fixture has one species per atom. Include every remote
   * neighbour row even when this rank owns only narrow basis functions. */
  int neighbors = 1;
  for (int g=1; g<=atomnum; g++) {
    PORT_REQUIRE(Spe_Total_NO[WhatSpecies[g]]==Port_sys.widths[g] && Port_sys.widths[g]<=width);
    if (FNAN[g]+1>neighbors) neighbors = FNAN[g]+1;
  }
  double guard[PORT_NL_PROJ+1];
  Port_fill(guard, width+1);
  int dims[] = {Port_ch_planes, Matomnum+2, neighbors, width+1, width+1};
  OLP = malloc_multidimarray("double", PORT_RUNS(dims), dims);
  OLP_CH = OLP + Port_ch_scaled;
  HCH = OLP + Port_ch_real;
  iHCH = OLP + Port_ch_imag;
  iHNL = OLP + Port_ch_accum;

  /* A penalty divisible by 3, 5 and 7 and dyadic overlaps make the real
   * onsite trace additive exactly. Use the original J=0 result as the
   * independent check on the sum over individual selectors. */
  core_hole_state_ev = -0.5;
  base_core_hole_penalty_value = zero_penalty ? core_hole_state_ev : 104.5;
  int disabled = !enabled || zero_penalty || dependency==2;
  int last = disabled ? 0 : 2*(2*l+1);
  double all = 0.0, selected = 0.0;
  for (int channel=0; channel<=last; channel++) {
    Core_Hole_J = channel;
    Port_corehole_storage(neighbors, width, guard, 1);
    memset(time_per_atom, 0, (atomnum+1)*sizeof(*time_per_atom));
    printf("core kind=%d spin=%d so=%d dependency=%d orbital=%s J=%d flag=%d penalty=%a state=%a\n",
           kind, spin, SO_switch, dependency, Core_Hole_Orbital, channel, F_CH_flag,
           base_core_hole_penalty_value, core_hole_state_ev);
    Port_ticks = 1;
    Port_nl_return(Set_CoreHoleMatrix(HCH), size);
    Port_corehole_storage(neighbors, width, guard, 0);
    double trace = Port_corehole_observe(guard, disabled);
    if (Matomnum && !disabled && F_G2M[Core_Hole_Atom]<=Matomnum) PORT_REQUIRE(trace>0.0);
    if (!channel) all = trace;
    else selected += trace;
  }
  PORT_REQUIRE(all==selected);
  free_multidimarray((void **)OLP, PORT_RUNS(dims), dims);
  OLP = OLP_CH = HCH = iHCH = iHNL = NULL;
}

static void Port_corehole_order(int me, int size)
{
  for (int l=0; l<=3; l++) {
    Port_corehole_series(me, size, 0, 1, 0, l, 1, 0);
    Port_corehole_series(me, size, 0, 3, 1, l, 1, 0);
  }
  /* Sparse ring with missing common neighbours, then a single owner. */
  Port_corehole_series(me, size, 3, 3, 1, 3, 1, 0);
  Port_corehole_series(me, size, 3, 3, 0, 0, 1, 0);
  Port_corehole_series(me, size, 3, 3, 1, 1, 0, 0);
  Port_corehole_series(me, size, 2, 3, 1, 2, 1, 1);
}

static void Port_corehole_units(void)
{
  Port_nl_orders(Port_corehole_order);
}

/* Direct controls only. The reader accepts logical VPS_j_dependency and
 * SetPara_DFT.c:626-636 clears it without spin-orbit coupling. Here the
 * selector is only tested, never used as an array index. C784 can reject
 * 2 after the caller has zeroed all three NLH channels. C955 can skip the
 * spin-flip terms while the diagonal channels still use a defined J.
 * At C909 and C1310 apply_flag already implies L2 in {0,2,4,6}. No defined
 * path through the preceding alternatives leaves a value other than 6.
 * Do not use an invalid J, a missing shell, or a zero offsite distance. */
static void Port_corehole_control_order(int me, int size)
{
  Port_corehole_series(me, size, 2, 3, 2, 0, 1, 0);
  Port_corehole_series(me, size, 2, 1, 1, 1, 1, 0);
}

static void Port_corehole_controls(void)
{
  Port_nl_orders(Port_corehole_control_order);
}

#endif
