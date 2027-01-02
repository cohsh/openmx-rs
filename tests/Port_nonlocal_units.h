/* Include beside the cluster cases in Port_unit_harness.c. The driver links
 * the real kernels on both sides. No SCF, grid construction or Fourier
 * transform precedes these calls. Use one OpenMP worker per MPI rank. */
#ifndef PORT_NONLOCAL_UNITS_H
#define PORT_NONLOCAL_UNITS_H
#include <omp.h>

extern void Port_SetPara_DFT_Set_Comp2Real(void);
extern double NLRF_BesselF(int, int, int, double);
extern void Multiply_DS_NL(int, int, int, int, int, int, int, dcomplex ***);

enum { PORT_NL_K = 8, PORT_NL_L = 4, PORT_NL_PROJ = 16 };

/* One extra element follows each row of s,p,d,f projectors. Slot
 * Matomnum+1 receives the current remote atom's zeroth derivative. */
static void Port_nl_storage(void)
{
  static struct {
    double values[PORT_ATOMS][PORT_ATOMS][PORT_ORBITALS][PORT_NL_PROJ+1];
    double *rows[PORT_ATOMS][PORT_ATOMS][PORT_ORBITALS];
    double **blocks[PORT_ATOMS][PORT_ATOMS];
    double ***atoms[PORT_ATOMS];
  } data[2][4];
  static double ****derivatives[2][4], *****channels[2];
  DS_NL = channels;
  for (int so=0; so<2; so++) {
    channels[so] = derivatives[so];
    for (int d=0; d<4; d++) {
      derivatives[so][d] = data[so][d].atoms;
      for (int m=1; m<=Matomnum+1; m++) {
        DS_NL[so][d][m] = data[so][d].blocks[m];
        for (int h=0; h<PORT_ATOMS; h++) {
          DS_NL[so][d][m][h] = data[so][d].rows[m][h];
          for (int i=0; i<PORT_ORBITALS; i++) {
            DS_NL[so][d][m][h][i] = data[so][d].values[m][h][i];
            Port_fill(DS_NL[so][d][m][h][i], PORT_NL_PROJ+1);
          }
        }
      }
    }
  }
}

/* The basis and projector transforms have the same last two dimensions
 * in this fixture. The basis uses slots 0 and 1, projectors use 1..4. */
static void Port_nl_tables(void)
{
  static double mesh[PORT_NL_K], cut[PORT_ATOMS], energies[2][PORT_ATOMS][PORT_NL_L];
  static double *energy_rows[2][PORT_ATOMS], **energy_channels[2];
  static int counts[PORT_ATOMS], totals[PORT_ATOMS], dependency[PORT_ATOMS];
  static int basis[PORT_ATOMS][2], *basis_rows[PORT_ATOMS], highest[PORT_ATOMS];
  /* Keep the s projector first. In the scalar case the p projector
   * follows d, so the running maximum must also survive a lower order. */
  static int angular[][5] = {{0, 0, 2, 1, 3}, {0, 0, 1, 2, 3}}, *lists[PORT_ATOMS];
  static struct {
    double values[PORT_ATOMS][PORT_NL_L+1][PORT_NL_K];
    double *rows[PORT_ATOMS][PORT_NL_L+1];
    double **blocks[PORT_ATOMS];
  } radial[PORT_ATOMS+2];
  static double ***tables[PORT_ATOMS+2];
  SpeciesNum = atomnum+1;
  Spe_Total_NO = Port_sys.widths;
  Spe_MaxL_Basis = highest;
  Spe_Num_Basis = basis_rows;
  Spe_Atom_Cut1 = cut;
  Spe_Num_RVPS = counts;
  Spe_Total_VPS_Pro = totals;
  Spe_VPS_List = lists;
  VPS_j_dependency = dependency;
  Spe_VNLE = energy_channels;
  NormK = mesh;
  Ngrid_NormK = PORT_NL_K;
  OneD_Grid = 12;
  PAO_Nkmax = 2.0;
  for (int i=0; i<Ngrid_NormK; i++) mesh[i] = i*PAO_Nkmax/Ngrid_NormK;
  for (int so=0; so<2; so++) energy_channels[so] = energy_rows[so];
  for (int s=1; s<SpeciesNum; s++) {
    highest[s] = Spe_Total_NO[s]==4;
    basis_rows[s] = basis[s];
    basis[s][0] = Spe_Total_NO[s] - 3*highest[s];
    basis[s][1] = highest[s];
    cut[s] = 3.0;
    lists[s] = angular[SO_switch!=0];
    counts[s] = s==2 ? 1 : PORT_NL_L;
    totals[s] = s==2 ? 1 : PORT_NL_PROJ;
    dependency[s] = SO_switch && s%2;
    for (int so=0; so<2; so++) {
      energy_rows[so][s] = energies[so][s];
      Port_radial(energies[so][s], PORT_NL_L, 40*s+10*so, 0.125);
    }
  }
  Spe_NLRF_Bessel = tables;
  Spe_RF_Bessel = tables+2;
  for (int t=0; t<SpeciesNum+2; t++) {
    tables[t] = radial[t].blocks;
    for (int s=0; s<(t<2 ? SpeciesNum : 2); s++) {
      tables[t][s] = radial[t].rows[s];
      for (int j=0; j<=PORT_NL_L; j++) {
        tables[t][s][j] = radial[t].values[s][j];
        Port_radial(tables[t][s][j], PORT_NL_K, 1000*t+50*s+9*j, 0.0625);
      }
    }
  }
}

/* Each active peer gets all local atoms in M2G order. The receiver uses
 * the corresponding segment of the harness's rank-ordered atom list. */
static void Port_nl_pairs(int me, int size)
{
  static int sent[PORT_RANKS], received[PORT_RANKS], start[PORT_RANKS];
  static int send_work[PORT_RANKS], recv_work[PORT_RANKS], local[PORT_ATOMS], index[PORT_ATOMS];
  static int *send_global[PORT_RANKS], *send_local[PORT_RANKS], *recv_global[PORT_RANKS];
  static int common[PORT_ATOMS][PORT_ATOMS][PORT_ATOMS], *pairs[PORT_ATOMS][PORT_ATOMS];
  static int **atoms[PORT_ATOMS], cell[PORT_ATOMS], *cells[PORT_ATOMS];
  static double xyz[PORT_ATOMS][4], *coords[PORT_ATOMS], origin[4], *images[] = {origin};
  static double distances[PORT_ATOMS][PORT_ATOMS], *distance_rows[PORT_ATOMS];
  int pos = 1, next = Matomnum+1;
  F_Snd_Num = sent;
  F_Rcv_Num = received;
  F_Snd_Num_WK = send_work;
  F_Rcv_Num_WK = recv_work;
  F_TopMAN = start;
  Snd_MAN = send_local;
  Snd_GAN = send_global;
  Rcv_GAN = recv_global;
  F_G2M = local;
  for (int m=1; m<=Matomnum; m++) {
    local[M2G[m]] = m;
    index[m-1] = m;
  }
  for (int id=0; id<size; id++) {
    int active = id!=me && Matomnum && Port_sys.rank_atoms[id];
    sent[id] = active ? Matomnum : 0;
    received[id] = active ? Port_sys.rank_atoms[id] : 0;
    send_work[id] = recv_work[id] = PORT_UNSET;
    send_global[id] = M2G+1;
    send_local[id] = index;
    recv_global[id] = Port_sys.order+pos;
    start[id] = next;
    for (int i=0; i<received[id]; i++) local[recv_global[id][i]] = next++;
    pos += Port_sys.rank_atoms[id];
  }
  PORT_REQUIRE(pos==atomnum+1 && (!Matomnum || next==atomnum+1));
  Gxyz = coords;
  atv = images;
  ncn = cells;
  Dis = distance_rows;
  RMI1 = atoms;
  for (int g=1; g<=atomnum; g++) {
    coords[g] = xyz[g];
    cells[g] = cell;
    distance_rows[g] = distances[g];
    xyz[g][1] = g<=2 ? 0.0 : g/8.0;
    xyz[g][2] = g<=2 ? 0.0 : (g%3)/4.0;
    xyz[g][3] = g/4.0;
  }
  for (int m=1; m<=Matomnum; m++) {
    int g = M2G[m];
    atoms[m] = pairs[m];
    for (int j=0; j<=FNAN[g]; j++) {
      int other = natn[g][j];
      pairs[m][j] = common[m][j];
      double square = 0.0;
      for (int i=1; i<=3; i++) {
        double delta = xyz[other][i]-xyz[g][i];
        square += delta*delta;
      }
      Dis[g][j] = sqrt(square);
      for (int k=0; k<=FNAN[g]; k++) {
        RMI1[m][j][k] = -1;
        for (int h=0; h<=FNAN[other]; h++)
          if (natn[other][h]==natn[g][k]) RMI1[m][j][k] = h;
      }
    }
  }
}

static void Port_nl_prepare(int me, int size, int kind, int spin)
{
  static double clocks[PORT_ATOMS];
  Port_set_atoms(kind, me, size);
  SpinP_switch = spin;
  SO_switch = spin==3;
  List_YOUSO[5] = SO_switch ? 3 : spin+1;
  List_YOUSO[7] = PORT_ORBITALS;
  List_YOUSO[19] = PORT_NL_L+1;
  List_YOUSO[24] = 2;
  List_YOUSO[25] = 1;
  List_YOUSO[30] = 3;
  F_NL_flag = 1;
  memoryusage_fileout = 0;
  PORT_REQUIRE(Matomnum+1<PORT_ATOMS);
  time_per_atom = clocks;
  memset(clocks, 0, sizeof(clocks));
  Port_nl_tables();
  Port_nl_pairs(me, size);
}

static void Port_nl_return(double elapsed, int size)
{
  PORT_REQUIRE(Port_ticks>1 && isfinite(elapsed));
  printf("time=%a ticks=%d\n", elapsed, Port_ticks);
  Port_ticks = 0;
  Port_d("time_per_atom", time_per_atom+1, atomnum);
  Port_i("sent", F_Snd_Num_WK, size);
  Port_i("received", F_Rcv_Num_WK, size);
  for (int id=0; id<size; id++)
    PORT_REQUIRE(F_Snd_Num_WK[id]==F_Snd_Num[id] && F_Rcv_Num_WK[id]==F_Rcv_Num[id]);
}

/* Observe every local overlap and derivative, and every real and imaginary
 * output row. A scalar run must leave both imaginary matrices intact. */
static void Port_nl_run(int me, int size, int kind, int spin)
{
  static Port_atom_blocks blocks[3][3];
  static double ****planes[3][3];
  double unset[PORT_NL_PROJ+1];
  Port_fill(unset, PORT_RUNS(unset));
  Port_nl_prepare(me, size, kind, spin);
  Port_nl_storage();
  HNL = planes[0];
  iHNL = planes[1];
  iHNL0 = planes[2];
  for (int a=0; a<3; a++)
    for (int p=0; p<3; p++) planes[a][p] = Port_fill_blocks(&blocks[a][p]);

  printf("Set_Nonlocal kind=%d spin=%d rank=%d/%d owned=%d\n", kind, spin, me, size, Matomnum);
  Port_ticks = 1;
  Port_nl_return(Set_Nonlocal(HNL, DS_NL), size);
  for (int m=1; m<=Matomnum; m++) {
    int g = M2G[m];
    for (int h=0; h<=FNAN[g]; h++) {
      int other = natn[g][h], s = WhatSpecies[other], count = Spe_Total_VPS_Pro[s];
      printf("pair %d %d %d\n", g, h, other);
      for (int i=0; i<Spe_Total_NO[WhatSpecies[g]]; i++) {
        for (int so=0; so<=VPS_j_dependency[s]; so++)
          for (int d=0; d<4; d++) {
            const double *row = DS_NL[so][d][m][h][i];
            Port_d("DS_NL", row, count);
            for (int j=0; j<count; j++) {
              PORT_REQUIRE(isfinite(row[j]) && row[j]!=unset[j]);
              if (h==0 && d>0) PORT_REQUIRE(row[j]==0.0);
            }
            PORT_REQUIRE(row[count]==unset[count]);
          }
        for (int p=0; p<List_YOUSO[5]; p++) {
          Port_d("HNL", HNL[p][m][h][i], Spe_Total_NO[s]);
          Port_d("iHNL", iHNL[p][m][h][i], Spe_Total_NO[s]);
          Port_d("iHNL0", iHNL0[p][m][h][i], Spe_Total_NO[s]);
          for (int j=0; j<Spe_Total_NO[s]; j++) {
            PORT_REQUIRE(isfinite(HNL[p][m][h][i][j]) && isfinite(iHNL[p][m][h][i][j]));
            PORT_REQUIRE(iHNL[p][m][h][i][j]==iHNL0[p][m][h][i][j]);
            if (!SO_switch) PORT_REQUIRE(iHNL[p][m][h][i][j]==Port_element(g, other, i, j));
          }
        }
      }
    }
  }
}

/* Direct helper inputs outside the SCF input domain. Keep invalid selector
 * values out of Nonlocal0, where they would also select the number of rows.
 * All three complex accumulators start with nonzero values. */
static void Port_nl_helpers(void)
{
  static const struct { int dependency, spin, second; } cases[] = {
    {2, 3, 1}, {1, 1, 1}, {1, 3, 1}, {1, 3, 0}, {1, 3, 4}
  };
  static int list[] = {0, 0, 0};
  const dcomplex seed[] = {{1, 2}, {3, 4}, {5, 6}};
  dcomplex values[3], *rows[3], **nlh[3];
  for (int p=0; p<3; p++) {
    rows[p] = &values[p];
    nlh[p] = &rows[p];
  }
  /* A shifted mesh exercises the first interval from below. Linear data
   * have an exact extrapolation and exact values at both endpoints. */
  for (int i=0; i<Ngrid_NormK; i++) {
    NormK[i] = 1+i;
    Spe_NLRF_Bessel[1][1][1][i] = 2+i;
  }
  for (int k=0; k<=2*Ngrid_NormK+1; k++) {
    double r = 0.5*k;
    double value = NLRF_BesselF(1, 1, 1, r);
    printf("NLRF_BesselF(%a)=%a\n", r, value);
    PORT_REQUIRE(value==(r>Ngrid_NormK ? 0.0 : 1.0+r));
  }
  /* Species 2 has a single orbital. Use two initialized neighbour rows
   * of a single slot even on a rank with no atoms. */
  PORT_REQUIRE(Spe_Total_NO[2]==1);
  Spe_Num_RVPS[1] = 2;
  Spe_VPS_List[1] = list;
  for (int so=0; so<2; so++) {
    for (int l=0; l<2; l++) Spe_VNLE[so][1][l] = 1+2*so+l;
    for (int h=0; h<2; h++)
      for (int j=0; j<PORT_NL_PROJ; j++)
        DS_NL[so][0][1][h][0][j] = (1+so+3*h+j)/8.0;
  }
  for (int k=0; k<PORT_RUNS(cases); k++) {
    VPS_j_dependency[1] = cases[k].dependency;
    SpinP_switch = cases[k].spin;
    list[2] = cases[k].second;
    memcpy(values, seed, sizeof(values));
    Multiply_DS_NL(1, 1, 0, 1, 2, 2, 1, nlh);
    printf("Multiply_DS_NL dependency=%d spin=%d second=%d\n",
           VPS_j_dependency[1], SpinP_switch, list[2]);
    Port_z("NLH", values, 3);
    for (int p=0; p<3; p++) {
      PORT_REQUIRE(isfinite(values[p].r) && isfinite(values[p].i));
      if (VPS_j_dependency[1]==2 || (SpinP_switch!=3 && p==2))
        PORT_REQUIRE(values[p].r==seed[p].r && values[p].i==seed[p].i);
      /* A leading s projector sets L2, PFp and PFm. The unmatched second
       * projector reuses these values in the original at C1330–1606. */
      if (list[2]==0 || list[2]==4) {
        /* 1*(1/8)*(4/8) + 2*(2/8)*(5/8) in the two diagonal channels. */
        PORT_REQUIRE(values[p].r==seed[p].r + (p==2 ? 0.0 : 0.375));
        PORT_REQUIRE(values[p].i==seed[p].i);
      }
    }
  }
}

static void Port_nl_order(int me, int size)
{
  Port_nl_run(me, size, 0, 3);
  Port_nl_helpers();
  Port_nl_run(me, size, 3, 1);
}

static void Port_nl_orders(void (*run)(int, int))
{
  MPI_Comm saved = mpi_comm_level1;
  /* Pairs sharing a central atom can race on the original per-atom clock. */
  PORT_REQUIRE(omp_get_max_threads()==1);
  Port_SetPara_DFT_Set_Comp2Real();
  Port_in_both_orders(run);
  mpi_comm_level1 = saved;
}

static void Port_nonlocal_units(void)
{
  Port_nl_orders(Port_nl_order);
}

/* A single s orbital and a single s projector give equal angular bounds
 * (Set_ProExpn C471–474). All atoms are neighbours, so k=0 initializes
 * NLH before any +=, including on the MPI receive path. */
static void Port_vna_order(int me, int size)
{
  /* One radial function per basis order. The second case has two
   * projectors per order through d, hence 2*(1+3+5) projected columns. */
  enum { basis_l = 2, proj_l = 3, radial = 2, orders = 2*basis_l-1 };
  static Port_atom_blocks matrices[9];
  static double ****fields[4], ****reverse[4];
  static double crude[GL_Mesh], *crude1 = crude;
  int v_dims[] = {1, proj_l, radial, GL_Mesh};
  int energy_dims[] = {1, proj_l, radial};
  int product_dims[] = {1, basis_l, 1, basis_l, 1, orders, GL_Mesh};
  Spe_VNA_Bessel = malloc_multidimarray("double", PORT_RUNS(v_dims), v_dims);
  Spe_CrudeVNA_Bessel = &crude1;
  Spe_ProductRF_Bessel = malloc_multidimarray("double", PORT_RUNS(product_dims), product_dims);
  VNA_proj_ene = malloc_multidimarray("double", PORT_RUNS(energy_dims), energy_dims);
  for (int l=0; l<proj_l; l++)
    for (int mul=0; mul<radial; mul++) {
      int channel = l*radial+mul;
      VNA_proj_ene[0][l][mul] = 0.75 + channel/8.0;
      Port_radial(Spe_VNA_Bessel[0][l][mul], GL_Mesh, 100 + channel*GL_Mesh, 0.01);
    }
  for (int l0=0; l0<basis_l; l0++)
    for (int l1=0; l1<basis_l; l1++)
      for (int ll=0; ll<orders; ll++)
        Port_radial(Spe_ProductRF_Bessel[0][l0][0][l1][0][ll], GL_Mesh,
                    900 + (orders*(l0+l1)+ll)*GL_Mesh, 0.01);
  Port_radial(crude, GL_Mesh, 500, 0.01);
  for (int i=0; i<GL_Mesh; i++) {
    GL_Weight[i] = 2.0/GL_Mesh;
    GL_NormK[i] = (i+0.5)/GL_Mesh;
  }
  for (int sp=0; sp<=1; sp++) {
    Port_nl_prepare(me, size, 0, 0);
    int sample = sp ? 1 : 2;
    int width = Spe_Total_NO[sample];
    PORT_REQUIRE(width==(sp ? 4 : 1) && width<=PORT_ORBITALS);
    SpeciesNum = 1;
    Spe_Total_NO[0] = width;
    Spe_MaxL_Basis[0] = Spe_MaxL_Basis[sample];
    Spe_Num_Basis[0] = Spe_Num_Basis[sample];
    Spe_Atom_Cut1[0] = Spe_Atom_Cut1[sample];
    for (int g=1; g<=atomnum; g++) {
      WhatSpecies[g] = 0;
      Port_sys.widths[g] = width;
    }
    List_YOUSO[34] = sp ? radial : 1;
    List_YOUSO[35] = sp ? proj_l-1 : 0;
    int count = List_YOUSO[34]*(List_YOUSO[35]+1)*(List_YOUSO[35]+1);
    int ds_dims[] = {4, Matomnum+2, atomnum, width, count+1};
    if (sp) {
      /* Remove a reciprocal pair so a third atom sees a missing common
       * neighbour on the local and MPI paths. Rebuild the original map. */
      for (int g=1; g<=2; g++) {
        int h = 1;
        while (h<=FNAN[g] && natn[g][h]!=3-g) h++;
        PORT_REQUIRE(h<=FNAN[g]);
        natn[g][h] = natn[g][FNAN[g]];
        FNAN[g]--;
      }
      Port_nl_pairs(me, size);
    }
    for (int m=1; m<=Matomnum; m++)
      for (int h=0; h<=FNAN[M2G[m]]; h++) PORT_REQUIRE(RMI1[m][h][0]>=0);
    HVNA = Port_fill_blocks(&matrices[0]);
    HVNA2 = fields;
    HVNA3 = reverse;
    DS_VNA = malloc_multidimarray("float", PORT_RUNS(ds_dims), ds_dims);
    for (int d=0; d<4; d++) {
      fields[d] = Port_fill_blocks(&matrices[1+d]);
      reverse[d] = Port_fill_blocks(&matrices[5+d]);
      for (int m=0; m<ds_dims[1]; m++)
        for (int h=0; h<atomnum; h++)
          for (int i=0; i<width; i++)
            for (int j=0; j<=count; j++) DS_VNA[d][m][h][i][j] = PORT_UNSET_VALUE;
    }
    printf("Set_ProExpn_VNA rank=%d/%d owned=%d basis=%d columns=%d\n", me, size, Matomnum, width, count);
    Port_ticks = 1;
    Port_nl_return(Set_ProExpn_VNA(HVNA, HVNA2, DS_VNA), size);
    for (int m=1; m<=Matomnum; m++) {
      double onsite[PORT_ORBITALS][PORT_ORBITALS] = {{0}};
      for (int h=0; h<=FNAN[M2G[m]]; h++) {
        printf("pair %d %d\n", M2G[m], h);
        for (int i=0; i<width; i++) {
          Port_d("HVNA", HVNA[m][h][i], width);
          for (int j=0; j<width; j++) {
            PORT_REQUIRE(isfinite(HVNA[m][h][i][j]));
            onsite[i][j] += HVNA2[0][m][h][i][j];
          }
          for (int d=0; d<4; d++) {
            const Type_DS_VNA *ds = DS_VNA[d][m][h][i];
            const double *a = HVNA2[d][m][h][i], *b = HVNA3[d][m][h][i];
            printf("DS_VNA %d %d", d, i);
            for (int j=0; j<count; j++) {
              PORT_REQUIRE(isfinite(ds[j]) && ds[j]!=PORT_UNSET_VALUE);
              if (!h && d) PORT_REQUIRE(ds[j]==0);
              printf(" %a", (double)ds[j]);
            }
            putchar('\n');
            PORT_REQUIRE(ds[count]==PORT_UNSET_VALUE);
            for (int j=0; j<width; j++) {
              PORT_REQUIRE(isfinite(a[j]) && isfinite(b[j]));
              if (!h && d) PORT_REQUIRE(a[j]==0 && b[j]==0);
            }
            Port_d("HVNA2", a, width);
            Port_d("HVNA3", b, width);
          }
        }
      }
      for (int i=0; i<width; i++)
        for (int j=0; j<width; j++) PORT_REQUIRE(HVNA[m][0][i][j]==onsite[i][j]);
    }
    free_multidimarray((void **)DS_VNA, PORT_RUNS(ds_dims), ds_dims);
    DS_VNA = NULL;
  }
  free_multidimarray((void **)VNA_proj_ene, PORT_RUNS(energy_dims), energy_dims);
  free_multidimarray((void **)Spe_ProductRF_Bessel, PORT_RUNS(product_dims), product_dims);
  free_multidimarray((void **)Spe_VNA_Bessel, PORT_RUNS(v_dims), v_dims);
  VNA_proj_ene = NULL;
  Spe_ProductRF_Bessel = NULL;
  Spe_VNA_Bessel = NULL;
}

static void Port_vna_units(void)
{
  Port_nl_orders(Port_vna_order);
}

/* The private VNA recurrence has a different nmax from Spherical_Bessel.
 * Supply the last input read at x=0, and isolate each exit in its own case. */
extern void Port_Set_ProExpn_VNA_Spherical_Bessel2(double, int, double *, double *);

static inline void Port_vna_bessel_units(const char *mode)
{
  static const double x[] = {0.0, -0.0, 1e-12, 0.5, 4.5, 50.0};
  static const int orders[] = {0, 1, 4, 12, 29};
  double sb[33], dsb[33], unset[33];
  Port_fill(unset, PORT_RUNS(unset));
  if (mode) {
    int negative = !strcmp(mode, "negative");
    PORT_REQUIRE(negative || !strcmp(mode, "order"));
    memcpy(sb, unset, sizeof(sb));
    memcpy(dsb, unset, sizeof(dsb));
    Port_ends = 1;
    Port_Set_ProExpn_VNA_Spherical_Bessel2(negative ? -1.0 : 1.0, negative ? 3 : 30, sb, dsb);
    Port_ends = 0;
    PORT_REQUIRE(0);
  }
  for (int i=0; i<PORT_RUNS(x); i++)
    for (int j=0; j<PORT_RUNS(orders); j++) {
      int l = orders[j];
      memcpy(sb, unset, sizeof(sb));
      memcpy(dsb, unset, sizeof(dsb));
      Port_Set_ProExpn_VNA_Spherical_Bessel2(x[i], l, sb, dsb);
      printf("Spherical_Bessel2(%a,%d)\n", x[i], l);
      Port_d("sb", sb, PORT_RUNS(sb));
      Port_d("dsb", dsb, PORT_RUNS(dsb));
      for (int k=0; k<PORT_RUNS(sb); k++) {
        PORT_REQUIRE(isfinite(sb[k]) && isfinite(dsb[k]));
        if (k>l+(x[i]>0)) PORT_REQUIRE(sb[k]==unset[k]);
        if (k>l) PORT_REQUIRE(dsb[k]==unset[k]);
      }
      if (x[i]==0) PORT_REQUIRE(sb[0]==1.0 && dsb[0]==0.0);
    }
}

#endif
