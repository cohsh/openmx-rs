/* Include after Port_lno_units.h in Port_unit_harness.c. These direct calls
 * supply both imaginary density channels without starting a collinear SCF. */
#ifndef PORT_ORBITAL_UNITS_H
#define PORT_ORBITAL_UNITS_H

#include <errno.h>
#include "Port_local_orbitals.h"

/* Orbital_Moment.c declares this external procedure alongside OM_dual. */
void OM_onsite(char *mode);

/* Both selected clusters have complete, reciprocal neighbour lists. Reuse
 * the LNO fixture's owner and ghost maps and the harness's atom blocks. */
static double ****Port_orbital_fields[5];

static void Port_orbital_basis(int kind, int me, int size, int moments)
{
  static Port_atom_blocks blocks[PORT_RUNS(Port_orbital_fields)];
  static int shells[PORT_ATOMS][Supported_MaxL+1], *basis[PORT_ATOMS];
  static char *names[PORT_ATOMS];
  static double *****imaginary;
  SpinP_switch = 1;
  Port_lno_prepare(kind, me, size, 1);
  Spe_Total_NO = Spe_Total_CNO;
  Spe_Num_Basis = Spe_Num_CBasis = basis;
  SpeName = names;
  memset(shells, 0, sizeof(shells));
  for (int s=0; s<SpeciesNum; s++) {
    int width = Spe_Total_NO[s];
    PORT_REQUIRE(width==1 || width==4);
    names[s] = width==1 ? "H" : "C";
    basis[s] = shells[s];
    shells[s][0] = 1;
    shells[s][1] = width==4;
  }
  OLP = &Port_sys.atoms;
  for (int a=0; a<(moments ? 5 : 2); a++)
    Port_orbital_fields[a] = Port_fill_blocks(&blocks[a]);
  imaginary = Port_orbital_fields;
  iDM = &imaginary;
  OLP_L = Port_orbital_fields+2;
  PORT_FOR_LOCAL_ORBITALS(m, ga, width, Spe_Total_CNO) {
    for (int h=0; h<=FNAN[ga]; h++) {
      int gb = natn[ga][h], neighbor_width = Spe_Total_CNO[WhatSpecies[gb]];
      for (int i=0; i<width; i++)
        for (int j=0; j<neighbor_width; j++) {
          /* Positive diagonal onsite overlap. Only the dual projection uses
           * the interatomic overlaps. The imaginary density is antisymmetric. */
          OLP[0][m][h][i][j] = h ? (1+i+j)/128.0 : (i==j ? (i+1)*(i+1) : 0);
          for (int spin=0; spin<2; spin++) {
            double value = moments ? ((gb-ga)*PORT_ORBITALS+j-i)/128.0
                                   : (!h && i==j ? (i+1)/256.0 : 0.0);
            Port_orbital_fields[spin][m][h][i][j] = (spin+1)*value;
            Port_lno.nh[spin][m][h][i][j] = !h && i==j ? (ga+spin+i)/8.0 : 0.0;
          }
          if (moments)
            for (int a=0; a<3; a++) {
              int u = 1+(a+1)%3, v = 1+(a+2)%3;
              OLP_L[a][m][h][i][j] = h ? 0.0 : (i==u && j==v) - (i==v && j==u);
            }
        }
    }
  }
}

/* The receive list for a peer is its contiguous run in F_M2G. An empty
 * rank takes part in the reductions and broadcasts but needs no ghosts. */
static void Port_orbital_neighbors(int me, int size)
{
  static int global[PORT_ATOMS], local[PORT_ATOMS];
  static int send[PORT_RANKS], recv[PORT_RANKS], top[PORT_RANKS];
  static int *send_local[PORT_RANKS], *send_global[PORT_RANKS], *recv_global[PORT_RANKS];
  static int reverse[PORT_ATOMS][PORT_ATOMS], *pairs[PORT_ATOMS][PORT_ATOMS], **table[PORT_ATOMS];
  F_G2M = S_G2M;
  F_M2G = global;
  F_Snd_Num = send;
  F_Rcv_Num = recv;
  F_TopMAN = top;
  Snd_MAN = send_local;
  Snd_GAN = send_global;
  Rcv_GAN = recv_global;
  RMI1 = table;
  MatomnumF = Matomnum ? atomnum-Matomnum : 0;
  for (int ga=1; ga<=atomnum; ga++) global[F_G2M[ga]] = ga;
  int next = Matomnum+1;
  for (int r=0; r<size; r++) {
    send[r] = r!=me && Port_sys.rank_atoms[r] ? Matomnum : 0;
    recv[r] = r!=me && Matomnum ? Port_sys.rank_atoms[r] : 0;
    send_local[r] = local;
    send_global[r] = M2G+1;
    top[r] = next;
    recv_global[r] = global+next;
    for (int k=0; k<recv[r]; k++) PORT_REQUIRE(G2ID[recv_global[r][k]]==r);
    next += recv[r];
  }
  PORT_REQUIRE(next==Matomnum+MatomnumF+1);
  for (int m=1; m<=Matomnum; m++) {
    int ga = M2G[m];
    PORT_REQUIRE(global[m]==ga);
    local[m-1] = m;
    table[m] = pairs[m];
    for (int h=0; h<=FNAN[ga]; h++) {
      int gb = natn[ga][h], k = 0;
      while (k<=FNAN[gb] && natn[gb][k]!=ga) k++;
      PORT_REQUIRE(k<=FNAN[gb]);
      reverse[m][h] = k;
      pairs[m][h] = &reverse[m][h];
    }
  }
}

/* Keep each output for the file comparator, including the empty collinear
 * files. A different name on each call prevents stale files from passing. */
static void Port_orbital_path(const char *label, int missing)
{
  static int serial;
  strcpy(filepath, missing ? "./missing/" : "./");
  snprintf(filename, sizeof(filename), "%s-%d", label, ++serial);
  printf("output %s%s\n", filepath, filename);
}

static void Port_orbital_file(int me, const char *suffix, int expected)
{
  if (me!=Host_ID) return;
  char path[YOUSO10];
  int length = snprintf(path, sizeof(path), "%s%s%s", filepath, filename, suffix);
  PORT_REQUIRE(length>0 && length<(int)sizeof(path));
  FILE *fp = fopen(path, "rb");
  if (expected<0) {
    PORT_REQUIRE(!fp && errno==ENOENT);
    return;
  }
  PORT_REQUIRE(fp && (fgetc(fp)!=EOF)==expected && !ferror(fp));
  PORT_REQUIRE(!fclose(fp));
}

static void Port_orbital_order(int me, int size)
{
  static double xyz[PORT_ATOMS][3], *rows[PORT_ATOMS];
  static double magnitude[PORT_ATOMS], theta[PORT_ATOMS], phi[PORT_ATOMS];
  double guard[3];
  Port_fill(guard, PORT_RUNS(guard));
  Orbital_Moment_XYZ = rows;
  OrbitalMoment = magnitude;
  Angle0_Orbital = theta;
  Angle1_Orbital = phi;
  for (int ga=0; ga<PORT_ATOMS; ga++) rows[ga] = xyz[ga];
  /* Kind 0 exchanges remote density blocks. Kind 2 puts all atoms on
   * the last rank so that the host receives results without local work. */
  const int kinds[] = {0, 2};
  for (int k=0; k<PORT_RUNS(kinds); k++) {
    Port_orbital_basis(kinds[k], me, size, 1);
    Port_orbital_neighbors(me, size);
    /* Both procedures pack three components into a scratch area of
     * List_YOUSO[7]*(SpinP_switch+1) doubles even for collinear input. */
    List_YOUSO[7] = 3*PORT_ORBITALS;
    for (int onsite=0; onsite<2; onsite++) {
      double first[6];
      for (int pass=0; pass<4; pass++) {
        SpinP_switch = pass==0 ? 1 : 3;
        List_YOUSO[23] = SpinP_switch+1;
        char *mode = pass==2 ? "non" : "WrItE";
        Port_orbital_path(onsite ? "onsite" : "dual", pass==3);
        Total_OrbitalMomentx = Total_OrbitalMomenty = Total_OrbitalMomentz = PORT_UNSET_VALUE;
        Total_OrbitalMoment = Total_OrbitalMomentAngle0 = Total_OrbitalMomentAngle1 = PORT_UNSET_VALUE;
        for (int ga=0; ga<=atomnum; ga++) {
          magnitude[ga] = theta[ga] = phi[ga] = PORT_UNSET_VALUE;
          Port_fill(rows[ga], 3);
        }
        Port_record_start();
        if (onsite) OM_onsite(mode);
        else Orbital_Moment(mode);
        Port_record_stop();
        Port_orbital_file(me, ".OM", pass>=2 ? -1 : pass);
        const double total[] = {Total_OrbitalMomentx, Total_OrbitalMomenty, Total_OrbitalMomentz,
                                Total_OrbitalMoment, Total_OrbitalMomentAngle0, Total_OrbitalMomentAngle1};
        Port_d("total", total, PORT_RUNS(total));
        PORT_REQUIRE(Total_OrbitalMoment>0.0);
        for (int i=0; i<PORT_RUNS(total); i++)
          PORT_REQUIRE(isfinite(total[i]) && total[i]!=PORT_UNSET_VALUE);
        if (!pass) memcpy(first, total, sizeof(first));
        else PORT_REQUIRE(!memcmp(first, total, sizeof(first)));
        for (int ga=1; ga<=atomnum; ga++) {
          double site[] = {magnitude[ga], theta[ga], phi[ga]};
          for (int i=0; i<3; i++) {
            PORT_REQUIRE(isfinite(site[i]) && site[i]!=PORT_UNSET_VALUE);
            PORT_REQUIRE(isfinite(xyz[ga][i]) && xyz[ga][i]!=guard[i]);
          }
          Port_d("moment", xyz[ga], 3);
          Port_d("polar", site, 3);
        }
        PORT_REQUIRE(magnitude[0]==PORT_UNSET_VALUE && theta[0]==PORT_UNSET_VALUE && phi[0]==PORT_UNSET_VALUE);
        PORT_REQUIRE(!memcmp(xyz[0], guard, sizeof(guard)));
      }
    }
  }
}

static void Port_orbital_units(void)
{
  Port_in_both_orders(Port_orbital_order);
}

/* The optional --wrap=dgeev_ link observes the warning at Calc_LNAO.c:267.
 * After a genuine failure the routine would consume unspecified eigenpairs.
 * Set INFO only after the real solver has supplied a complete eigensystem.
 * An ordinary link without the wrapper can still run the normal cases. */
extern __typeof__(dgeev_) __real_dgeev_ __attribute__((weak));
static int Port_lnao_diagnostic, Port_lnao_calls, Port_lnao_active, Port_lnao_warn;
#define PORT_LNAO_DGEEV(ARG) \
  ARG(char, jobvl), ARG(char, jobvr), ARG(INTEGER, dim), ARG(double, a), ARG(INTEGER, lda), \
  ARG(double, wr), ARG(double, wi), ARG(double, vl), ARG(INTEGER, ldvl), ARG(double, vr), \
  ARG(INTEGER, ldvr), ARG(double, work), ARG(INTEGER, lwork), ARG(INTEGER, info)

int __wrap_dgeev_(PORT_LNAO_DGEEV(PORT_DECLARED))
{
  PORT_REQUIRE(__real_dgeev_!=NULL);
  __real_dgeev_(PORT_LNAO_DGEEV(PORT_PASSED));
  if (Port_lnao_active) {
    PORT_REQUIRE(*info==0);
    if (Port_lnao_warn && Port_lnao_calls==0) *info = 1;
    Port_lnao_calls++;
  }
  return *info;
}
#undef PORT_LNAO_DGEEV

static void Port_lnao_results(void)
{
  for (int p=0; p<LNAO_num; p++) {
    int ga = LNAO_Atoms[p], width = Spe_Total_CNO[WhatSpecies[ga]];
    for (int spin=0; spin<=SpinP_switch; spin++) {
      double *coes = LNAO_coes[p][spin], *pops = LNAO_pops[p][spin], *energies = LNAO_H[p][spin];
      /* The diagonal test problem has distinct eigenvalues. Only the
       * leading width entries of each result and width squared coefficients
       * are defined, even when List_YOUSO[7] is larger. */
      printf("LNAO atom=%d spin=%d\n", ga, spin);
      Port_d("populations", pops, width);
      Port_d("energies", energies, width);
      Port_d("coefficients", coes, width*width);
      for (int j=0; j<width; j++) {
        int k = width-j;
        PORT_REQUIRE(pops[j]==(spin+1)*k*k*k/256.0);
        PORT_REQUIRE(isfinite(energies[j]) && energies[j]>0.0);
        for (int i=0; i<width; i++)
          PORT_REQUIRE(fabs(coes[width*j+i])==(i==k-1 ? 1.0/k : 0.0));
      }
    }
  }
}

static void Port_lnao_order(int me, int size)
{
  static int selected[] = {1, 5};
  Port_orbital_basis(0, me, size, 0);
  LNAO_calc_flag = 1;
  LNAO_Atoms = selected;
  LNAO_num = PORT_RUNS(selected);
  PORT_REQUIRE(atomnum==selected[1]);
  for (int polarized=0; polarized<=1; polarized++) {
    SpinP_switch = polarized;
    List_YOUSO[23] = polarized+1;
    alloc_first[38] = 1;
    double ****outputs[] = {&LNAO_coes, &LNAO_pops, &LNAO_H};
    Port_record_start();
    for (int pass=0; pass<2; pass++) {
      /* Ordinary calls allocate, then release and reallocate. The diagnostic
       * run additionally tests supplied live storage: the CPU driver only
       * sets 0 or 1, so line 144 cannot be false in that driver. */
      int supplied = Port_lnao_diagnostic && pass;
      if (supplied) {
        alloc_first[38] = 2;
        for (int field=0; field<PORT_RUNS(outputs); field++)
          for (int p=0; p<LNAO_num; p++)
            for (int spin=0; spin<=SpinP_switch; spin++)
              Port_fill((*outputs[field])[p][spin], field ? List_YOUSO[7] : List_YOUSO[7]*List_YOUSO[7]);
      }
      Port_orbital_path(Port_lnao_diagnostic ? "lnao-diagnostic" : "lnao", pass);
      Port_start_clocks(0, 2);
      Port_lnao_calls = 0;
      Port_lnao_warn = Port_lnao_diagnostic && !pass;
      Port_lnao_active = 1;
      double elapsed = Calc_LNAO(Port_sys.atoms, Port_lno.nh, Port_orbital_fields);
      Port_lnao_active = 0;
      Port_stop_clocks();
      if (Port_lnao_diagnostic) PORT_REQUIRE(Port_lnao_calls==LNAO_num*(polarized+1));
      PORT_REQUIRE(alloc_first[38]==(supplied ? 2 : 0) && SpinP_switch==polarized);
      PORT_REQUIRE(isfinite(elapsed) && elapsed>0.0);
      printf("Calc_LNAO elapsed=%a alloc_first=%d\n", elapsed, alloc_first[38]);
      Port_orbital_file(me, ".LNAO", pass ? -1 : 1);
      Port_lnao_results();
    }
    for (int field=0; field<PORT_RUNS(outputs); field++) {
      double ***result = *outputs[field];
      for (int p=0; p<LNAO_num; p++) {
        for (int spin=0; spin<=SpinP_switch; spin++) free(result[p][spin]);
        free(result[p]);
      }
      free(result);
      *outputs[field] = NULL;
    }
    alloc_first[38] = 1;
    Port_record_stop();
  }
}

static void Port_lnao_units(int warning)
{
  Port_lnao_diagnostic = warning;
  if (warning) PORT_REQUIRE(__real_dgeev_!=NULL);
  Port_in_both_orders(Port_lnao_order);
}

/* Separate process. The false branch of the spin-3 test would instead
 * return an uninitialized time0 for a spin value outside {0,1,3}. */
static void Port_lnao_invalid(void)
{
  SpinP_switch = 3;
  Port_ends = 1;
  Calc_LNAO(NULL, NULL, NULL);
  Port_stop("Calc_LNAO returned for noncollinear spin");
}

#endif
