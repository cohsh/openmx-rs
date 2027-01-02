/* Include in Port_unit_harness.c after the cluster helpers. The unit case
 * Port_hubbard_units() compares the two public procedures without an SCF run. */
#ifndef PORT_HUBBARD_UNITS_H
#define PORT_HUBBARD_UNITS_H

#include "Port_lno_units.h"

/* Distinct backing blocks for the five real test planes, the three sets
 * of imaginary planes, and the real and imaginary density components. */
enum {
  Port_hub_real = 5, Port_hub_imag = 3,
  Port_hub_base = Port_hub_real + Port_hub_imag,
  Port_hub_hole = Port_hub_base + Port_hub_imag,
  Port_hub_dm = Port_hub_hole + Port_hub_imag,
  Port_hub_idm = Port_hub_dm + 4, Port_hub_fields = Port_hub_idm + 2
};

static double ****Port_hub_overlap(int kind, int me, int size)
{
  static int global[PORT_ATOMS], local[PORT_ATOMS], zero[PORT_RANKS];
  static int send[PORT_RANKS], receive[PORT_RANKS], top[PORT_RANKS];
  static int *send_local[PORT_RANKS], *send_global[PORT_RANKS], *receive_global[PORT_RANKS];
  static int self[2] = {0, 1}, next[2], *pair[2] = {self, next}, **pairs[PORT_ATOMS];
  static Port_atom_blocks overlap;

  /* Reuse the identity basis, ownership and local-then-remote ordering.
   * The potential acts on the primitive orbitals. */
  SpinP_switch = 0;
  Port_lno_prepare(kind, me, size, 1);
  LNO_flag = LNOs_Num_predefined_flag = Cnt_switch = 0;
  Spe_Total_NO = Spe_Total_CNO;
  F_G2M = S_G2M;
  F_M2G = S_M2G = global;
  MatomnumF = Matomnum ? atomnum - Matomnum : 0;
  MatomnumS = 0;
  for (int ga=1; ga<=atomnum; ga++) global[F_G2M[ga]] = ga;

  /* Each atom has itself and the next atom. In the two-atom case the
   * next atom also lists the centre. The seven-atom ring has no reverse
   * edge, exercising the missing overlap in both versions of H_U_full. */
  PORT_REQUIRE(kind==2 || kind==3);
  next[0] = kind==2 ? 1 : -1;
  next[1] = 0;
  RMI1 = pairs;
  for (int m=1; m<=Matomnum; m++) {
    PORT_REQUIRE(FNAN[M2G[m]]==1 && global[m]==M2G[m]);
    pairs[m] = pair;
    local[m-1] = m;
  }
  F_Snd_Num = send;
  F_Rcv_Num = receive;
  S_Snd_Num = S_Rcv_Num = zero;
  F_TopMAN = S_TopMAN = top;
  Snd_MAN = send_local;
  Snd_GAN = send_global;
  Rcv_GAN = receive_global;
  int pos = 1;
  for (int r=0; r<size; r++) {
    int count = Port_sys.rank_atoms[r];
    int exchange = r!=me && Matomnum && count;
    send[r] = exchange ? Matomnum : 0;
    receive[r] = exchange ? count : 0;
    send_local[r] = local;
    send_global[r] = M2G+1;
    receive_global[r] = Port_sys.order+pos;
    top[r] = exchange ? S_G2M[receive_global[r][0]] : 0;
    for (int i=0; i<receive[r]; i++)
      PORT_REQUIRE(top[r]+i==S_G2M[receive_global[r][i]]);
    pos += count;
  }
  Port_i("send", send, size);
  Port_i("receive", receive, size);
  Port_i("top", top, size);

  /* Give the block filler the full view just for the overlap storage. */
  int owned = Matomnum;
  Matomnum += MatomnumF;
  M2G = S_M2G;
  double ****result = Port_fill_blocks(&overlap);
  M2G = Port_sys.mine;
  Matomnum = owned;
  return result;
}

static void Port_hub_blocks(void)
{
  static Port_atom_blocks blocks[Port_hub_fields];
  static double ****planes[Port_hub_fields], *****density[1], *****imaginary[1];
  for (int f=0; f<Port_hub_fields; f++) {
    planes[f] = Port_fill_blocks(&blocks[f]);
    /* The backing squares include the unused columns of narrow neighbours. */
    for (int m=1; m<=Matomnum; m++)
      for (int h=0; h<=FNAN[M2G[m]]; h++)
        for (int i=0; i<PORT_ORBITALS; i++)
          for (int j=0; j<PORT_ORBITALS; j++) {
            double *cell = &blocks[f].data[m][h][i][j];
            *cell = f<Port_hub_base ? PORT_UNSET_VALUE : (f+1)*(*cell + h/16.0)/16384.0;
          }
  }
  H_Hub = planes;
  iHNL = planes + Port_hub_real;
  iHNL0 = planes + Port_hub_base;
  iHCH = planes + Port_hub_hole;
  density[0] = planes + Port_hub_dm;
  imaginary[0] = planes + Port_hub_idm;
  DM = density;
  iDM = imaginary;
}

/* The first two planes are occupation histories. The separate last plane
 * holds the potential, including receive slots for atoms on other ranks. */
static void Port_hub_seed(int potentials)
{
  for (int set=0; set<3; set++)
    for (int m=0; m<PORT_ATOMS; m++)
      for (int i=0; i<PORT_ORBITALS; i++)
        for (int j=0; j<PORT_ORBITALS; j++) {
          double x = (1 + 32*m + 4*i + j)/1024.0;
          for (int s=0; s<Port_hub_real; s++)
            DM_onsite[set][s][m][i][j] = set==2 && potentials ? x+s : PORT_UNSET_VALUE;
          for (int s=0; s<4; s++)
            NC_OcpN[set][s/2][s%2][m][i][j] = set==2 && potentials ?
                (dcomplex){x+s, x-s-0.5} : (dcomplex){PORT_UNSET_VALUE, PORT_UNSET_VALUE};
        }
}

static void Port_hub_result(int corrected)
{
  for (int m=1; m<=Matomnum; m++) {
    int ga = M2G[m];
    for (int h=0; h<=FNAN[ga]; h++) {
      int width = Port_sys.widths[natn[ga][h]];
      for (int i=0; i<Port_sys.widths[ga]; i++) {
        for (int f=0; f<Port_hub_base; f++) {
          int imaginary = f>=Port_hub_real;
          int spin = imaginary ? f-Port_hub_real : f;
          double *row = (imaginary ? iHNL : H_Hub)[spin][m][h][i];
          int active = imaginary ?
              SpinP_switch==3 && (corrected ? (Hub_U_occupation!=0 || h==0) : SO_switch) :
              corrected && spin<=(SpinP_switch==3 ? 2 : SpinP_switch);
          Port_d(imaginary ? "iHNL" : "H_Hub", row, PORT_ORBITALS);
          for (int j=0; j<PORT_ORBITALS; j++) {
            if (!active || j>=width) {
              PORT_REQUIRE(row[j]==PORT_UNSET_VALUE);
              continue;
            }
            PORT_REQUIRE(isfinite(row[j]) && row[j]!=PORT_UNSET_VALUE);
            if (imaginary) {
              if (!F_U_flag && !core_hole_state_flag) PORT_REQUIRE(row[j]==iHNL0[spin][m][h][i][j]);
            } else if (spin>=3 || (Hub_U_occupation==0 && h)) {
              PORT_REQUIRE(row[j]==0.0);
            }
            row[j] = PORT_UNSET_VALUE;
          }
        }
      }
    }
  }
}

typedef struct {
  int spin, occupation, iter, hub, constraint, zs, zo, so, hole, force;
} Port_hub_case;

/* Apply the same complete set of switches before either public call. */
static int Port_hub_select(Port_hub_case input)
{
  SpinP_switch = input.spin;
  SO_switch = input.so;
  core_hole_state_flag = input.hole;
  F_U_flag = input.force;
  List_YOUSO[23] = SpinP_switch+1;
  Hub_U_occupation = input.occupation;
  Hub_U_switch = input.hub;
  Constraint_NCS_switch = input.constraint;
  Zeeman_NCS_switch = input.zs;
  Zeeman_NCO_switch = input.zo;
  return input.iter ? input.iter : 1;
}

static void Port_hub_effective(double ****overlap, int size)
{
  /* The last two are defined direct-call probes only. Input_std.c accepts
   * occupations 0/1/2 and spins 0/1/3. An unmatched occupation leaves both
   * outputs alone (line 56). Five allocated channels let the collinear
   * loop reach the explicit spin>=3 reset at lines 468-469. */
  static const Port_hub_case cases[] = {
    {.spin=0},
    {.spin=3},
    {.spin=3, .so=1},
    {.spin=3, .so=1, .hole=1},
    {.spin=1, .hub=1},
    {.spin=3, .hub=1, .force=1},
    {.spin=1, .occupation=1, .iter=2, .hub=1},
    {.spin=3, .occupation=1, .iter=1, .hub=1, .force=1},
    {.spin=3, .occupation=1, .iter=3, .hub=1},
    {.spin=0, .occupation=2, .hub=1},
    {.spin=3, .occupation=2, .constraint=2, .force=1},
    {.spin=3, .occupation=2, .zs=1},
    {.spin=3, .occupation=2, .zo=1, .so=1, .force=1},
    {.spin=1, .occupation=3, .hub=1},
    {.spin=4, .occupation=1, .iter=3, .hub=1}
  };
  int slots = Matomnum + MatomnumF, peers = 0;
  for (int r=0; r<size; r++) peers += F_Snd_Num[r]!=0;
  for (int k=0; k<PORT_RUNS(cases); k++) {
    const Port_hub_case input = cases[k];
    int iter = Port_hub_select(input);
    int exchange = Hub_U_occupation==1 && iter<=2;
    printf("Eff_Hub_Pot case=%d spin=%d projector=%d step=%d\n", k, SpinP_switch, Hub_U_occupation, iter);
    Port_overlap_blocks(overlap, S_M2G, slots, exchange ? Port_mark_remote : Port_verify_overlap);
    Port_sizes_sent = Port_sizes_received = 0;
    Port_spinor_comm = &mpi_comm_level1;
    Port_record_start();
    Eff_Hub_Pot(iter, overlap);
    Port_record_stop();
    Port_spinor_comm = NULL;
    PORT_REQUIRE(Port_sizes_sent==peers*exchange && Port_sizes_received==peers*exchange);
    Port_overlap_blocks(overlap, S_M2G, slots, Port_verify_overlap);
    Port_hub_result((input.hub || input.constraint || input.zs || input.zo) && input.occupation!=3);
  }
}

/* A direct input for the second radial s function (Occupation_Number_LDA_U.c
 * 3105 and 3611). Supply the one-element interaction explicitly. The
 * upstream Coulomb_Matrix constructor has no Slater table for l=0.
 * Step nine skips orbital polarization and its external eigensolvers. */
static void Port_hub_occupation(double ****overlap)
{
  static int max_l[PORT_ATOMS], *multiplicity[PORT_ATOMS];
  static int indices[PORT_ORBITALS] = {0, 1}, *shells[] = {indices}, **index_of[PORT_ATOMS];
  static double u[PORT_ORBITALS] = {0, 0.25}, jval[PORT_ORBITALS] = {0, 0.03125};
  static double *u_shell[] = {u}, *j_shell[] = {jval}, **us[PORT_ATOMS], **js[PORT_ATOMS];
  static double times[PORT_ATOMS], ****overlaps[1];
  int dims[] = {2, 1, 1, 1, 1};
  overlaps[0] = overlap;
  OLP = overlaps;
  Spe_MaxL_Basis = max_l;
  Spe_Num_Basis = multiplicity;
  Nonzero_UJ = index_of;
  Hub_U_Basis = us;
  Hund_J_Basis = js;
  for (int w=0; w<SpeciesNum; w++) {
    multiplicity[w] = &Spe_Total_NO[w];
    index_of[w] = shells;
    us[w] = u_shell;
    js[w] = j_shell;
  }
  Coulomb_Array = malloc_multidimarray("double", PORT_RUNS(dims), dims);
  Coulomb_Array[0][0][0][0][0] = 0.0;
  Coulomb_Array[1][0][0][0][0] = u[1];
  time_per_atom = times;
  List_YOUSO[24] = PORT_ORBITALS;
  List_YOUSO[25] = 0;
  dc_Type = Nmul = 1;
  Hub_Type = 2;
  Yukawa_on = 0;
  for (int spin=1; spin<=3; spin+=2) {
    for (int full=0; full<=1; full++) {
      double energies[12] = {0};
      int iter = Port_hub_select((Port_hub_case){.spin=spin, .occupation=full, .iter=9, .hub=1, .force=1});
      Port_hub_seed(0);
      memset(times, 0, sizeof(times));
      printf("Occupation_Number_LDA_U spin=%d projector=%d\n", spin, full);
      Occupation_Number_LDA_U(iter, 0, 0.0, energies, "stdout");
      Port_d("ECE", energies, PORT_RUNS(energies));
      for (int m=1; m<=Matomnum+MatomnumF; m++) {
        int width = Spe_Total_NO[WhatSpecies[F_M2G[m]]];
        printf("slot=%d atom=%d\n", m, F_M2G[m]);
        for (int s=0; s<=spin; s++)
          for (int i=0; i<width; i++) {
            if (spin==1) {
              if (m<=Matomnum) Port_d("DM_onsite", DM_onsite[0][s][m][i], width);
              double *row = v_eff[s][m][i];
              Port_d("v_eff", row, width);
              for (int j=0; j<width; j++) PORT_REQUIRE(isfinite(row[j]) && row[j]!=PORT_UNSET_VALUE);
            } else {
              if (m<=Matomnum) Port_z("NC_OcpN", NC_OcpN[0][s/2][s%2][m][i], width);
              dcomplex *row = NC_v_eff[s/2][s%2][m][i];
              Port_z("NC_v_eff", row, width);
              for (int j=0; j<width; j++)
                PORT_REQUIRE(isfinite(row[j].r) && isfinite(row[j].i) &&
                             row[j].r!=PORT_UNSET_VALUE && row[j].i!=PORT_UNSET_VALUE);
            }
          }
      }
    }
  }
  free_multidimarray((void **)Coulomb_Array, PORT_RUNS(dims), dims);
  Coulomb_Array = NULL;
}

static void Port_hubbard_order(int me, int size)
{
  int rdims[] = {3, Port_hub_real, PORT_ATOMS, PORT_ORBITALS, PORT_ORBITALS};
  int zdims[] = {3, 2, 2, PORT_ATOMS, PORT_ORBITALS, PORT_ORBITALS};
  DM_onsite = malloc_multidimarray("double", PORT_RUNS(rdims), rdims);
  NC_OcpN = malloc_multidimarray("dcomplex", PORT_RUNS(zdims), zdims);
  v_eff = DM_onsite[2];
  NC_v_eff = NC_OcpN[2];
  for (int kind=2; kind<=3; kind++) {
    double ****overlap = Port_hub_overlap(kind, me, size);
    Port_hub_blocks();
    Port_hub_seed(1);
    Port_hub_effective(overlap, size);
    Port_hub_occupation(overlap);
  }
  free_multidimarray((void **)DM_onsite, PORT_RUNS(rdims), rdims);
  free_multidimarray((void **)NC_OcpN, PORT_RUNS(zdims), zdims);
  DM_onsite = NULL;
  NC_OcpN = NULL;
  v_eff = NULL;
  NC_v_eff = NULL;
}

static void Port_hubbard_units(void)
{
  int ticks = Port_ticks;
  Port_ticks = 1;
  Port_in_both_orders(Port_hubbard_order);
  Port_ticks = ticks;
}

#endif
