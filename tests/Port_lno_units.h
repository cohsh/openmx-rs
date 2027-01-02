/* Include after the cluster helpers in Port_unit_harness.c.
 * Run Port_in_both_orders(Port_cluster_lno) with the same driver on both links.
 * The dense and distributed routines must agree on every owned S and H entry.
 * At Overlap_Cluster_LNO_Ss.c:227-239 the owner test at line 222 already
 * implies all four inner conditions. At Set_ContMat_Cluster_LNO.c:244
 * the only remaining collinear spin after spin 0 is spin 1. */
#ifndef PORT_LNO_UNITS_H
#define PORT_LNO_UNITS_H

static void Port_on_grids(void (*Port_elpa1_case)(void));

typedef struct {
  int owner[PORT_ATOMS], slot[PORT_ATOMS], count[PORT_ATOMS];
  int width[PORT_ATOMS], predefined[PORT_ATOMS];
  double coefficients[2][PORT_ATOMS][PORT_ORBITALS*PORT_ORBITALS];
  double *by_atom[2][PORT_ATOMS], **channels[2];
  Port_atom_blocks blocks[2];
  double ****nh[2];
} Port_lno_inputs;

/* Index 0 selects overlap, 1 selects Hamiltonian. Keep the dense outputs
 * across the calls of the harness's grid iterator. */
static Port_lno_inputs Port_lno;
static double Port_lno_dense[2][2][PORT_CELLS][PORT_CELLS];
static int Port_lno_first[PORT_CELLS], Port_lno_dim, Port_lno_identity;

static void Port_lno_prepare(int kind, int me, int size, int identity)
{
  Port_set_cluster(kind, me, size);
  memset(&Port_lno, 0, sizeof(Port_lno));
  Port_lno_identity = identity;
  List_YOUSO[7] = PORT_ORBITALS;
  List_YOUSO[23] = SpinP_switch+1;
  LNO_flag = LNOs_Num_predefined_flag = 1;
  SpeciesNum = atomnum;
  Spe_Total_CNO = Port_lno.width;
  LNOs_Num_predefined = Port_lno.predefined;
  LNO_Num = Port_lno.count;
  LNO_coes = Port_lno.channels;
  G2ID = Port_lno.owner;
  S_G2M = Port_lno.slot;
  /* The harness already selected the atom partition. The first coefficient
   * slots must match M2G, followed by the remote atoms, including neighbours. */
  int p = 0, remote = Matomnum;
  for (int r=0; r<size; r++)
    for (int m=1; m<=Port_sys.rank_atoms[r]; m++) {
      int ga = Port_sys.order[++p];
      G2ID[ga] = r;
      S_G2M[ga] = r==me ? m : ++remote;
      if (r==me) PORT_REQUIRE(M2G[m]==ga);
    }
  PORT_REQUIRE(p==atomnum && remote==atomnum);
  Port_unset(Port_lno_first);
  Port_lno_dim = 0;
  for (int ga=1; ga<=atomnum; ga++) {
    /* Species numbers are zero based and independent of global atom numbers. */
    int species = atomnum-ga, width = Port_sys.widths[ga];
    WhatSpecies[ga] = species;
    Spe_Total_CNO[species] = width;
    LNO_Num[ga] = LNOs_Num_predefined[species] = identity ? width : (width+1)/2;
    Port_lno_first[ga] = Port_lno_dim+1;
    Port_lno_dim += LNO_Num[ga];
  }
  PORT_REQUIRE(Port_lno_dim+1<PORT_CELLS);
  for (int spin=0; spin<=SpinP_switch; spin++) {
    LNO_coes[spin] = Port_lno.by_atom[spin];
    for (int ga=1; ga<=atomnum; ga++) {
      int m = S_G2M[ga], width = Spe_Total_CNO[WhatSpecies[ga]];
      double *v = Port_lno.coefficients[spin][m];
      LNO_coes[spin][m] = v;
      /* Dyadic data keep both contraction orders exact. */
      for (int i=0; i<LNO_Num[ga]; i++)
        for (int k=0; k<width; k++)
          v[i*width+k] = identity ? (i==k) : (i==k) + (spin ? -1 : 1)*(ga+3*i+k+1)/32.0;
    }
    Port_lno.nh[spin] = Port_fill_blocks(&Port_lno.blocks[spin]);
  }
}

enum Port_overlap_action { Port_verify_overlap, Port_init_lno, Port_mark_remote };

/* LNO uses the owned slots. Hubbard appends receive slots to the same
 * ordering and marks them before an exchange to detect missing writes. */
static void Port_overlap_blocks(double ****overlap, const int *global, int count,
                                enum Port_overlap_action action)
{
  for (int m=1; m<=count; m++) {
    int ga = global[m];
    for (int h=0; h<=FNAN[ga]; h++) {
      int gb = natn[ga][h];
      for (int i=0; i<Port_sys.widths[ga]; i++)
        for (int j=0; j<Port_sys.widths[gb]; j++) {
          double value = Port_element(ga, gb, i, j);
          PORT_REQUIRE(overlap[m][h][i][j]==value);
          if (action==Port_mark_remote && m>Matomnum)
            overlap[m][h][i][j] = PORT_UNSET_VALUE;
          if (action==Port_init_lno)
            for (int spin=0; spin<=SpinP_switch; spin++)
              Port_lno.nh[spin][m][h][i][j] = (spin ? -2.0 : 3.0)*value + (h+1)/16.0;
        }
    }
  }
}

/* Port_set_cluster owns the overlap outside the snapshot of Port_lno. */
static void Port_lno_blocks(int initialize)
{
  Port_overlap_blocks(Port_sys.atoms, M2G, Matomnum, initialize ? Port_init_lno : Port_verify_overlap);
}

static void Port_lno_map(const int *map)
{
  PORT_REQUIRE(!memcmp(map, Port_lno_first, sizeof(Port_lno_first)));
  Port_i("MP", map, PORT_CELLS);
}

static int Port_lno_cell(int i, int j)
{
  return i>0 && i<=Port_lno_dim && j>0 && j<=Port_lno_dim;
}

static void Port_lno_contract(void)
{
  double *rows[2][2][PORT_CELLS];
  double **out[2][2] = {{rows[0][0], rows[0][1]}, {rows[1][0], rows[1][1]}};
  static double previous[2][2][PORT_CELLS][PORT_CELLS];
  int map[PORT_CELLS];
  for (int op=0; op<PORT_RUNS(out); op++)
    for (int spin=0; spin<PORT_RUNS(out[op]); spin++) {
      for (int i=0; i<PORT_CELLS; i++) {
        rows[op][spin][i] = Port_lno_dense[op][spin][i];
        Port_fill(rows[op][spin][i], PORT_CELLS);
      }
    }
  double guard[PORT_CELLS];
  Port_fill(guard, PORT_CELLS);
  for (int pass=0; pass<2; pass++) {
    Port_unset(map);
    Port_record_start();
    Set_ContMat_Cluster_LNO(Port_sys.atoms, Port_lno.nh, out[0], out[1], map);
    Port_record_stop();
    Port_lno_map(map);
    if (pass) {
      PORT_REQUIRE(!memcmp(previous, Port_lno_dense, sizeof(previous)));
      continue;
    }
    memcpy(previous, Port_lno_dense, sizeof(previous));
    for (int op=0; op<2; op++)
      for (int spin=0; spin<2; spin++)
        for (int i=0; i<PORT_CELLS; i++) {
          double *row = Port_lno_dense[op][spin][i];
          for (int j=0; j<PORT_CELLS; j++) {
            if (spin<=SpinP_switch && i==0 && j==0) PORT_REQUIRE(row[j]==Port_lno_dim);
            else if (spin<=SpinP_switch && Port_lno_cell(i, j))
              PORT_REQUIRE(isfinite(row[j]) && row[j]!=guard[j]);
            else PORT_REQUIRE(row[j]==guard[j]);
          }
          if (spin<=SpinP_switch && i<=Port_lno_dim) {
            printf("dense spin=%d row=%d ", spin, i);
            Port_d(op ? "H" : "S", row, Port_lno_dim+1);
          }
        }
  }
}

/* Check local column-major storage against the independently assembled
 * dense matrices. Guard both ends, even on ranks with no local entries. */
static void Port_lno_grid(void)
{
  double local[PORT_CELLS*PORT_CELLS+2], expected[PORT_RUNS(local)];
  int map[PORT_CELLS], ig, il, jg, jl;
  na_rows = Port_owned(Port_lno_dim, nblk, my_prow, np_rows);
  na_cols = Port_owned(Port_lno_dim, nblk, my_pcol, np_cols);
  int length = na_rows*na_cols;
  printf("LNO block=%d local=%dx%d\n", nblk, na_rows, na_cols);
  for (int spin=0; spin<=SpinP_switch; spin++)
    for (int op=0; op<2; op++) {
      double ****matrix = op ? Port_lno.nh[spin] : Port_sys.atoms;
      Port_fill(expected, PORT_RUNS(expected));
      PORT_FOR_LOCAL(jg, jl, Port_lno_dim, nblk, my_pcol, np_cols)
        PORT_FOR_LOCAL(ig, il, Port_lno_dim, nblk, my_prow, np_rows)
          expected[1+jl*na_rows+il] = Port_lno_dense[op][spin][ig+1][jg+1];
      /* The second call must replace the result in place. A non-owner
       * still participates in broadcasts and rebuilds MP without touching Ss. */
      for (int pass=0; pass<(SpinP_switch ? 4 : 2); pass++) {
        int owner = pass<2 ? spin : 1-spin;
        if (pass==0 || pass==2) Port_fill(local, PORT_RUNS(local));
        if (pass==2) Port_fill(expected, PORT_RUNS(expected));
        Port_unset(map);
        Port_record_start();
        Overlap_Cluster_LNO_Ss(matrix, pass==3 ? NULL : local+1, map, spin, owner);
        Port_record_stop();
        Port_lno_map(map);
        PORT_REQUIRE(!memcmp(local, expected, sizeof(local)));
        if (pass==0) {
          printf("distributed spin=%d ", spin);
          Port_d(op ? "H" : "S", local+1, length);
          if (!op && Port_lno_identity) Port_check_scattered(local+1, map);
        }
      }
      /* The identity transformation must reproduce the ordinary cluster builders. */
      if (Port_lno_identity) {
        Port_fill(local, PORT_RUNS(local));
        Port_unset(map);
        Port_record_start();
        if (op) Hamiltonian_Cluster_Hs(matrix, local+1, map, spin, spin);
        else Overlap_Cluster_Ss(matrix, local+1, map, spin);
        Port_record_stop();
        Port_lno_map(map);
        PORT_REQUIRE(!memcmp(local, expected, sizeof(local)));
      }
    }
}

/* Matrix_Band_LNO at Gamma uses a different summation order. Its sender
 * reads both unwritten padding columns (Matrix_Band_LNO.c:147-155), so
 * restrict this control to a host owning all atoms. */
static void Port_lno_gamma(int me, int host)
{
  int map[PORT_CELLS], zero[PORT_ATOMS] = {0}, *cells[] = {zero}, *images[PORT_ATOMS];
  dcomplex data[PORT_CELLS][PORT_CELLS], *rows[PORT_CELLS];
  for (int ga=0; ga<=atomnum; ga++) images[ga] = zero;
  ncn = images;
  atv_ijk = cells;
  memoryusage_fileout = 0;
  for (int spin=0; spin<=SpinP_switch; spin++)
    for (int op=0; op<2; op++) {
      for (int i=0; i<PORT_CELLS; i++) {
        rows[i] = data[i];
        for (int j=0; j<PORT_CELLS; j++) data[i][j] = (dcomplex){PORT_UNSET_VALUE, PORT_UNSET_VALUE};
      }
      Port_unset(map);
      Port_record_start();
      Matrix_Band_LNO(host, spin, op ? Port_lno.nh[spin] : Port_sys.atoms, rows, map, 0.0, 0.0, 0.0);
      Port_record_stop();
      Port_lno_map(map);
      for (int i=0; i<PORT_CELLS; i++) {
        for (int j=0; j<PORT_CELLS; j++) {
          double real = PORT_UNSET_VALUE, imag = PORT_UNSET_VALUE;
          if (!i && !j) real = Port_lno_dim;
          if (Port_lno_cell(i, j)) {
            real = me==host ? Port_lno_dense[op][spin][i][j] : 0.0;
            imag = 0.0;
          }
          PORT_REQUIRE(data[i][j].r==real && data[i][j].i==imag);
        }
        if (i<=Port_lno_dim) Port_z(op ? "Gamma H" : "Gamma S", data[i], Port_lno_dim+1);
      }
    }
  ncn = atv_ijk = NULL;
}

static void Port_cluster_lno(int Port_me, int Port_size)
{
  static const int blocks[] = {3, 1, 8, 2, 1};
  static Port_lno_inputs before;
  for (int kind=0; kind<PORT_RUNS(blocks); kind++)
    for (int identity=0; identity<=1; identity++) {
      SpinP_switch = identity ? 0 : 1;
      Port_lno_prepare(kind, Port_me, Port_size, identity);
      Port_lno_blocks(1);
      nblk = blocks[kind];
      printf("cluster-lno kind=%d identity=%d spin=%d dim=%d\n", kind, identity, SpinP_switch, Port_lno_dim);
      memcpy(&before, &Port_lno, sizeof(before));
      Port_cluster geometry;
      memcpy(&geometry, &Port_sys, sizeof(geometry));
      Port_lno_contract();
      Port_on_grids(Port_lno_grid);
      if (Port_sys.rank_atoms[Port_size-1]==atomnum) Port_lno_gamma(Port_me, Port_size-1);
      PORT_REQUIRE(!memcmp(&before, &Port_lno, sizeof(before)));
      PORT_REQUIRE(!memcmp(&geometry, &Port_sys, sizeof(geometry)));
      Port_lno_blocks(0);
    }
}
#endif
