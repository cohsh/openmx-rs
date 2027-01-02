/* Direct checks of the transport grid, current and central overlap
 * routines. The caller supplies both communicator orders. */
#ifndef PORT_TRANSPORT_UNITS_H
#define PORT_TRANSPORT_UNITS_H

/* Declared locally by TRAN_Main_Analysis.c and TRAN_Main_Analysis_NC.c. */
void TRAN_Calc_Sinv(int, dcomplex *, dcomplex *);
void TRAN_Calc_CurrentDensity(int, dcomplex *, dcomplex *, dcomplex *, dcomplex *, dcomplex *,
                              double *, double, double, double, double ***, double **, double **, double ***);
void TRAN_Calc_CurrentDensity_NC(int, dcomplex *, dcomplex *, dcomplex *, dcomplex *, dcomplex *,
                                 double *, double, double, double, double ****, double ***, double ***, double ****);

/* The first lattice vector follows a Cartesian axis. Reversing the third
 * vector exchanges the two extrema along the normal to the transverse plane. */
static void Port_transport_cell(int axis, int sign)
{
  Ngrid1 = 24;
  memset(tv, 0, sizeof(tv));
  memset(gtv, 0, sizeof(gtv));
  memset(rgtv, 0, sizeof(rgtv));
  for (int i=1; i<=3; i++) {
    int j = (axis+i-2)%3+1;
    Grid_Origin[i] = 0.0;
    length_gtv[i] = 1.0;
    gtv[i][j] = i==3 ? sign : 1;
    rgtv[i][j] = 2.0*PI*gtv[i][j];
    tv[i][j] = (i==1 ? Ngrid1 : 12)*gtv[i][j];
  }
  for (int side=0; side<2; side++) {
    memcpy(tv_e[side], tv, sizeof(tv));
    tv_e[side][1][axis] = 6.0;
  }
}

/* Two left and three right atoms surround the centre. The short cutoffs
 * connect only atoms 2 and 4 to the outer leads. The longer ones also
 * overlap each atom's own image. Atom 1000 ends the three print ranges. */
static void Port_transport_grid(int me, int n, int large)
{
  const double ends[][5] = {{5.5, 0.5, 23.5, 18.5, 21.0}, {0.5, 5.5, 18.5, 21.0, 23.5}};
  double cut[] = {large ? 3.25 : 1.25};
  int *species = Port_new_i(n+1);
  Port_transport_cell(1, large ? -1 : 1);
  for (int ga=1; ga<=n; ga++) {
    int index = ga<=2 ? ga-1 : ga>n-3 ? ga-n+4 : -1;
    species[ga] = 0;
    TRAN_region[ga] = index<0 ? 1 : index<2 ? 2 : 3;
    Gxyz[ga][1] = index<0 ? 7.5+(ga-3) % 10 : ends[large][index];
    Gxyz[ga][2] = index<0 ? 0.5+((ga-3) / 10) % 10 : 0.0;
    Gxyz[ga][3] = index<0 ? 0.5+(ga-3)/100 : 0.0;
  }
  TRAN_Calc_GridBound(mpi_comm_level1, n, species, cut, Ngrid1, Grid_Origin, Gxyz,
                      tv, gtv, rgtv, tv_e[0], tv_e[1]);
  PORT_REQUIRE(TRAN_grid_bound[0]==(large ? 3 : 1) && TRAN_grid_bound[1]==(large ? 21 : 23));
  for (int ga=1; ga<=n; ga++) {
    int region = ga<=2 ? 2 : ga>n-3 ? 3 : 1;
    if (region!=1 && (large || ga==2 || ga==4)) region += 10;
    PORT_REQUIRE(TRAN_region[ga]==region);
  }
  if (me==Host_ID) {
    Port_i("grid bounds", TRAN_grid_bound, 2);
    Port_i("regions", TRAN_region+1, n);
  }
  free(species);
}

/* The same six additive output planes per spin serve both interfaces.
 * The NC routine takes the full spinor dimension and writes half-size rows. */
static void Port_transport_current(void)
{
  enum { n=4, planes=6 };
  double k[][2] = {{0,0}, {1.e-6,0.25}, {-0.25,-1.e-6}, {0.25,-0.125}};
  const double eigenvalues[] = {5.e-7, 1.e-6, 1.0, 4.0};
  dcomplex *s = Port_matrix(n, n, 0.0, 0.0, 1), *inv = Port_new_z(n*n+PORT_GUARD, 10);
  dcomplex margin[PORT_GUARD];
  double guard[PORT_GUARD];
  memcpy(margin, inv+n*n, sizeof(margin));
  Port_fill(guard, PORT_GUARD);
  dcomplex *gc = Port_matrix(n, n, 0.5, 0.25, 20);
  dcomplex *left = Port_hermitian(n, 0.125, 1.0, 30), *right = Port_hermitian(n, 0.25, 1.5, 40);
  dcomplex *v = Port_hermitian(n, 0.5, -0.25, 50);
  for (int i=0; i<n; i++) s[i*(n+1)].r = eigenvalues[i];
  TRAN_Calc_Sinv(n, s, inv);
  PORT_REQUIRE(!memcmp(margin, inv+n*n, sizeof(margin)));
  PORT_REQUIRE(inv[0].r==0.0 && inv[n+1].r>0.0 && inv[2*(n+1)].r==1.0 && inv[3*(n+1)].r==0.25);
  Port_z("Sinv", inv, n*n+PORT_GUARD);
  for (int nc=0; nc<=1; nc++) {
    const int channels = nc ? 4 : 1, width = nc ? n/2 : n;
    double **out[4][planes], ***sym[4], **asym[4], **rho[4], ***current[4];
    for (int spin=0; spin<channels; spin++) {
      for (int field=0; field<planes; field++) {
        out[spin][field] = Port_new_rows(width, width+PORT_GUARD, 1000*spin+150*field);
        for (int i=0; i<width; i++) memcpy(out[spin][field][i]+width, guard, sizeof(guard));
      }
      sym[spin] = out[spin];
      asym[spin] = out[spin][2];
      rho[spin] = out[spin][3];
      current[spin] = out[spin]+4;
    }
    for (int p=0; p<PORT_RUNS(k); p++) {
      printf("current nc=%d k=%a,%a\n", nc, k[p][0], k[p][1]);
      if (nc)
        TRAN_Calc_CurrentDensity_NC(n, gc, left, right, v, inv, k[p], 0.75, 0.25, 0.125,
                                    sym, asym, rho, current);
      else
        TRAN_Calc_CurrentDensity(n, gc, left, right, v, inv, k[p], 0.75, 0.25, 0.125,
                                 sym[0], asym[0], rho[0], current[0]);
      for (int spin=0; spin<channels; spin++)
        for (int field=0; field<planes; field++)
          for (int i=0; i<width; i++) {
            double *row = out[spin][field][i];
            PORT_REQUIRE(!memcmp(row+width, guard, sizeof(guard)));
            for (int j=0; j<width; j++) PORT_REQUIRE(isfinite(row[j]));
            Port_d("current row", row, width+PORT_GUARD);
          }
    }
  }
}

/* The output dimensions come from the real lead and central allocators.
 * In particular initialize even the rows of CL and CR which no lead owns. */
static void Port_transport_outputs(int spin)
{
  int nc = spin==3;
  dcomplex *overlap[] = {nc ? SCC_nc : SCC, nc ? SCL_nc : SCL, nc ? SCR_nc : SCR};
  dcomplex **hamiltonian[] = {nc ? &HCC_nc : HCC, nc ? &HCL_nc : HCL, nc ? &HCR_nc : HCR};
  Port_holds = 0;
  for (int b=0; b<PORT_RUNS(overlap); b++) {
    int length = NUM_c*(b ? NUM_e[b-1] : NUM_c);
    Port_hold("S", b, 0, overlap[b], length);
    for (int k=0; k<=(nc ? 0 : spin); k++)
      Port_hold("H", b, k, hamiltonian[b][k], length);
  }
}

static void Port_transport_overlap(int spin, int me, int size)
{
  enum { atoms=6 };
  const int nc = spin==3;
  const double mix[] = {-1.0, 0.0, 0.375, 0.375, 1.0};
  int order[] = {0,2,1,3,6,4,5}, species[atoms+1], last[atoms+1];
  int neighbors[atoms+1][atoms], *rows[atoms+1], *images[atoms+1];
  int shifts[] = {0,3,1,2,0,0};
  Port_input(2, 3);
  PORT_REQUIRE(Latomnum+Catomnum+Ratomnum==atoms);
  for (int side=0; side<2; side++) Port_lead_tables(side, spin);
  int *widths = Spe_Total_CNO_e[0];
  for (int ga=1; ga<=atoms; ga++) {
    int side = TRAN_region[ga] % 10 - 2;
    species[ga] = side<0 ? 1 : WhatSpecies_e[side][TRAN_Original_Id[ga]];
    if (side>=0) PORT_REQUIRE(widths[species[ga]]==Spe_Total_CNO_e[side][species[ga]]);
    last[ga] = atoms-1;
    rows[ga] = neighbors[ga];
    images[ga] = shifts;
    for (int h=0; h<atoms; h++) rows[ga][h] = 1+(ga-1+h)%atoms;
  }
  if (nc) TRAN_Allocate_Lead_Region_NC(mpi_comm_level1);
  else TRAN_Allocate_Lead_Region(MPI_COMM_WORLD);
  if (nc) TRAN_Allocate_Cregion_NC(mpi_comm_level1, spin, atoms, species, widths);
  else TRAN_Allocate_Cregion(MPI_COMM_WORLD, spin, atoms, species, widths);
  PORT_REQUIRE(NUM_c==(nc ? 18 : 9) && NUM_e[0]==(nc ? 6 : 3) && NUM_e[1]==(nc ? 10 : 5));

  /* Every central row visits each atom once, including skipped images. */
  double **h = nc ? NULL : Port_new_rows(spin+1, NUM_c*NUM_c, 79);
  double *s = nc ? NULL : Port_new_d(NUM_c*NUM_c, 937);
  tran_biasvoltage_e[0] = -0.125;
  tran_biasvoltage_e[1] = 0.25;
  for (int trial=0; trial<(nc ? PORT_RUNS(mix) : 3); trial++) {
    /* Full boundary blocks include pairs of distinct atoms with unequal
     * orbital counts. Keep the phase and axis fixed across the transition. */
    if (trial==3) Port_transport_grid(me, atoms, 1);
    int axis = trial<3 ? trial+1 : 3;
    double k2 = axis==1 ? 0 : 0.125, k3 = axis==1 ? 0 : -0.25;
    Port_transport_cell(axis, 1);
    for (int ga=1; ga<=atoms; ga++) Gxyz[ga][axis] = Gxyz[ga][1];
    TRAN_mixweight_H_at_boundary = mix[trial];
    tran_NonSCF_bias = axis!=1;
    for (int side=0; side<2; side++) {
      if (nc) TRAN_Set_SurfOverlap_NC(mpi_comm_level1, Port_sides[side], k2, k3);
      else TRAN_Set_SurfOverlap(MPI_COMM_WORLD, Port_sides[side], k2, k3);
    }
    dcomplex *saved[PORT_RUNS(Port_held)];
    /* At unit weight a second NC boundary update must be idempotent.
     * In the collinear case compare split and combined assembly as before. */
    int first = nc && (size>1 || trial>=3) ? 2 : 1;
    int final = nc && mix[trial]!=1.0 ? 2 : 3;
    for (int pass=first; pass<=final; pass++) {
      int job = nc && pass==3 ? 2 : pass;
      if (pass==first || job==3) Port_transport_outputs(spin);
      if (me==Host_ID)
        printf("overlap spin=%d trial=%d axis=%d job=%d mix=%a\n", spin, trial, axis, job, mix[trial]);
      /* NC C203 reads xa before either assignment (311,401), even with
       * bias disabled. FNAN=0 still includes the self pair at C194.
       * Keep job 1 empty and never run job 3 with nonempty NC input. */
      if (nc)
        TRAN_Set_CentOverlap_NC(mpi_comm_level1, job, spin, k2, k3, order, NULL, NULL, NULL, NULL, NULL,
                                job==1 ? 0 : atoms, 0, NULL, NULL, species, widths, last, rows, images, atv_ijk_e[0]);
      else
        TRAN_Set_CentOverlap(MPI_COMM_WORLD, job, spin, k2, k3, order, h, s, NULL, NULL,
                             atoms, atoms, order, NULL, species, widths, last, rows, images, atv_ijk_e[0]);
      if (pass<3 && me==Host_ID) Port_show();
      if (pass>=2) {
        for (int k=0; k<Port_holds; k++) {
          size_t bytes = sizeof(dcomplex)*Port_held[k].Port_n;
          if (pass==2) {
            saved[k] = malloc(bytes);
            PORT_REQUIRE(saved[k]!=NULL);
            memcpy(saved[k], Port_held[k].Port_v, bytes);
            /* Only the host dumps the matrices. Every rank observes its
             * own assembly, including rows outside the updated blocks. */
            if (size>1)
              PORT_REQUIRE(MPI_Bcast(saved[k], (int)bytes, MPI_BYTE, Host_ID, mpi_comm_level1)==MPI_SUCCESS);
          }
          PORT_REQUIRE(!memcmp(saved[k], Port_held[k].Port_v, bytes));
          if (pass==final) free(saved[k]);
        }
      }
    }
  }
  if (nc) {
    TRAN_Deallocate_Cregion_NC(spin);
    TRAN_Deallocate_Lead_Region_NC();
  } else {
    TRAN_Deallocate_Cregion(spin);
    TRAN_Deallocate_Lead_Region();
  }
  for (int side=0; side<2; side++) TRAN_Deallocate_RestartFile(Port_sides[side]);
}

void Port_transport_order(int me, int size)
{
  /* Reuse the smaller region map and coordinates for both interfaces. */
  int capacity = size==1 ? 1000 : 6;
  TRAN_region = Port_new_i(capacity+1);
  Gxyz = Port_new_rows(capacity+1, 4, 1);
  if (size==1) Port_transport_grid(me, capacity, 1);
  Port_transport_grid(me, 6, 0);
  if (size==1) {
    Port_transport_current();
    Port_transport_overlap(0, me, size);
    Port_transport_overlap(1, me, size);
  }
  Port_transport_overlap(3, me, size);
  for (int ga=0; ga<=capacity; ga++) free(Gxyz[ga]);
  free(Gxyz);
  Gxyz = NULL;
  free(TRAN_region);
  TRAN_region = NULL;
  PORT_REQUIRE(MPI_Barrier(mpi_comm_level1)==MPI_SUCCESS);
}

#endif
