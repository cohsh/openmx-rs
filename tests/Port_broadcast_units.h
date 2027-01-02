/* Include after Port_in_both_orders in Port_unit_harness.c. The ordinary
 * unit driver calls Port_broadcast_units() once per MPI process. */
#ifndef PORT_BROADCAST_UNITS_H
#define PORT_BROADCAST_UNITS_H

/* The caller supplies one-based, disjoint row intervals. An empty interval
 * has no matrix access, even when its nominal packed offset is negative. */
static void Port_broadcast_rows(int Port_me, int Port_size)
{
  PORT_REQUIRE(Port_size >= 1 && Port_size <= PORT_RANKS);
  const int orders[] = {2*Port_size+1, 1, Port_size+2};
  for (int run=0; run<PORT_RUNS(orders); run++) {
    const int dim = orders[run], side = dim+2;
    /* The last case distributes just the first eigenvector. */
    const int active = run==2 ? 1 : dim;
    int first[PORT_RANKS], last[PORT_RANKS], owner[side], next = 1;
    double real[side][side], expected[side][side], *rows[side];
    dcomplex z[side][side], target[side][side], *complex_rows[side];
    MPI_Request send[PORT_RANKS], recv[PORT_RANKS];
    MPI_Status status[PORT_RANKS];

    for (int i=0; i<side; i++) owner[i] = -1;
    for (int p=0; p<Port_size; p++) {
      const int rank = run==2 ? Port_size-1-p : p;
      const int count = Port_owned(active, 1, p, Port_size);
      first[rank] = next;
      last[rank] = next + count - 1;
      if (!count) {
        /* (1,-2) is used by Cluster_DFT_Optical. (0,-2) also takes
         * both offset clamps. (1,0) gives exactly zero elements. */
        first[rank] = run==1 ? 0 : 1;
        last[rank] = run==2 && p%2==0 ? 0 : -2;
      }
      for (int j=0; j<count; j++) owner[next++] = rank;
      send[rank] = recv[rank] = MPI_REQUEST_NULL;
    }
    PORT_REQUIRE(next==active+1);
    printf("broadcast rank=%d size=%d dim=%d active=%d\n", Port_me, Port_size, dim, active);
    Port_i("first", first, Port_size);
    Port_i("last", last, Port_size);

    /* Independent expected matrices, including both margins and all
     * unrequested rows. Only the owner starts with the transmitted data. */
    for (int i=0; i<PORT_RUNS(rows); i++) {
      rows[i] = real[i];
      complex_rows[i] = z[i];
      for (int j=0; j<side; j++) {
        const double mark = PORT_UNSET_VALUE - (Port_me*side+i)*side - j;
        real[i][j] = expected[i][j] = mark;
        z[i][j] = target[i][j] = (dcomplex){-mark, mark};
        if (owner[i]<0 || j==0 || j>dim) continue;
        expected[i][j] = Port_matrix_entry(0, dim, i, j, 0);
        target[i][j].r = -expected[i][j];
        target[i][j].i = i==j ? -0.0 : Port_matrix_entry(0, dim, i, j, 1);
        if (owner[i]==Port_me) {
          real[i][j] = expected[i][j];
          z[i][j] = target[i][j];
        }
      }
    }
    int before_first[PORT_RANKS], before_last[PORT_RANKS];
    size_t bytes = Port_size*sizeof(*first);
    memcpy(before_first, first, bytes);
    memcpy(before_last, last, bytes);
    for (int part=0; part<2; part++) {
      Port_record_start();
      if (part==0)
        BroadCast_ReMatrix(mpi_comm_level1, rows, dim, first, last, Port_me, Port_size, status, send, recv);
      else
        BroadCast_ComplexMatrix(mpi_comm_level1, complex_rows, dim, first, last, Port_me, Port_size,
                                status, send, recv);
      Port_record_stop();
      PORT_REQUIRE(!memcmp(first, before_first, bytes) && !memcmp(last, before_last, bytes));
      if (part==1 && Port_size==1) PORT_REQUIRE(Port_taken==0);
      /* The second Waitall leaves send statuses, whose source and tag
       * are unspecified. Only the completed request handles are checked. */
      for (int p=0; p<Port_size; p++)
        PORT_REQUIRE(send[p]==MPI_REQUEST_NULL && recv[p]==MPI_REQUEST_NULL);
    }
    for (int i=0; i<side; i++) {
      PORT_REQUIRE(rows[i]==real[i] && complex_rows[i]==z[i]);
      PORT_REQUIRE(memcmp(real[i], expected[i], sizeof(real[i]))==0);
      Port_d("BroadCast_ReMatrix", real[i], side);
      for (int j=0; j<side; j++) {
        PORT_REQUIRE(memcmp(&z[i][j].r, &target[i][j].r, sizeof(double))==0);
        PORT_REQUIRE(memcmp(&z[i][j].i, &target[i][j].i, sizeof(double))==0);
      }
      Port_z("BroadCast_ComplexMatrix", z[i], side);
    }
  }
}

/* The four block broadcasts in SCF2File.c include a scalar dummy block
 * on every process. In the S broadcast the false arms at 2645, 2656,
 * 2718, 2728, 2759 and 2769 contradict the enclosing Gc_AN<=atomnum loop.
 * Distinct dyadic channel and neighbour tags separate repeated neighbours. */
static double Port_broadcast_tag(int field, int h)
{
  return 1024.0*field + h/1024.0;
}

static void Port_broadcast_check(double ****matrix, int field)
{
  PORT_REQUIRE(matrix[0][0][0][0]==0.0);
  printf("field=%d\n", field);
  for (int ga=1; ga<=atomnum; ga++)
    for (int h=0; h<=FNAN[ga]; h++) {
      int gb = natn[ga][h];
      for (int i=0; i<Port_sys.widths[ga]; i++) {
        double *row = matrix[ga][h][i];
        for (int j=0; j<Port_sys.widths[gb]; j++)
          PORT_REQUIRE(row[j]==Port_element(ga, gb, i, j) + Port_broadcast_tag(field, h));
        Port_d("block", row, Port_sys.widths[gb]);
      }
    }
}

/* The host broadcasts an open failure before Output. A successful open
 * is tested on one rank only: SCF2File.c:182 passes an unset FILE pointer
 * on nonhosts. Empty integration lists give defined zero moments. */
static void Port_broadcast_file(void)
{
  strcpy(filepath, "missing/");
  strcpy(filename, "broadcast");
  SCF2File("write", "");
  if (Port_nproc!=1) return;

  static int zeros[PORT_ATOMS], *indices[PORT_ATOMS], local[PORT_ATOMS];
  static double origin[4], *positions[PORT_ATOMS], times[PORT_ATOMS];
  for (int k=0; k<PORT_ATOMS; k++) {
    indices[k] = zeros;
    positions[k] = origin;
  }
  for (int m=1; m<=Matomnum; m++) local[M2G[m]] = m;
  G2ID = GridN_Atom = zeros;
  F_G2M = local;
  NumOLG = ncn = atv_ijk = indices;
  atv = Gxyz = positions;
  TCpyCell = Cnt_switch = 0;
  GridVol = 1.0;
  time_per_atom = times;
  List_YOUSO[7] = PORT_ORBITALS;
  List_YOUSO[8] = PORT_ATOMS;
  List_YOUSO[11] = 1;
  DM = &H;
  iDM = &iHNL;
  Solver = 2;
  strcpy(filepath, "./");
  PeriodicGamma_flag = 1;
  SCF2File("write", "");
  PeriodicGamma_flag = 0;
  strcpy(filename, "broadcast-missing");
  SCF2File("write", "missing/input.dat");
}

static void Port_broadcast_blocks(int kind, int spin)
{
  /* H[0..3], iHNL[0..2], OLP[0], then the three position matrices.
   * free_OLP_r releases the latter's local storage as well as all results. */
  enum { imaginary=4, overlap=7, position=8, fields=11 };
  static Port_atom_blocks storage[position];
  static double ****input[fields];
  static double dummy, *dummy_row = &dummy, **dummy_block = &dummy_row;
  Port_set_atoms(kind, Port_rank, Port_nproc);
  SpinP_switch = spin;
  S_M2G = M2G;
  Spe_Total_NO = Spe_Total_CNO = Port_sys.widths;
  Port_sys.widths[0] = 1;
  natn[0] = Port_sys.rows[0];
  printf("broadcast spin=%d atoms=%d local=%d\n", spin, atomnum, Matomnum);
  for (int field=0; field<fields; field++) {
    if (field<position) {
      input[field] = Port_fill_blocks(&storage[field]);
      input[field][0] = &dummy_block;
    } else {
      PORT_ROWS(input[field], Matomnum+1, PORT_ATOMS);
    }
    for (int m=field<position ? 1 : 0; m<=Matomnum; m++) {
      int ga = M2G[m];
      for (int h=0; h<=FNAN[ga]; h++) {
        int gb = natn[ga][h];
        if (field>=position)
          PORT_ROWS(input[field][m][h], Port_sys.widths[ga], Port_sys.widths[gb]);
        for (int i=0; i<Port_sys.widths[ga]; i++)
          for (int j=0; j<Port_sys.widths[gb]; j++) {
            double *cell = &input[field][m][h][i][j];
            if (field>=position) *cell = ga ? Port_element(ga, gb, i, j) : 0.0;
            if (ga) *cell += Port_broadcast_tag(field, h);
          }
      }
    }
  }
  H = input;
  iHNL = input + imaginary;
  OLP = input + overlap;
  OLPpox = input[position];
  OLPpoy = input[position+1];
  OLPpoz = input[position+2];
  if (spin==3) broadcast_Hnoncol_matrix_elements_to_all_processes(Port_rank);
  else broadcast_H_matrix_elements_to_all_processes(Port_rank);
  broadcast_S_matrix_elements_to_all_processes(Port_rank);
  broadcast_Position_matrix_elements_to_all_processes(Port_rank);
  for (int k=0; k<=spin; k++) Port_broadcast_check(H_all[k], k);
  if (spin==3)
    for (int k=0; k<spin; k++) Port_broadcast_check(iH_all[k], imaginary+k);
  Port_broadcast_check(OLP_all, overlap);
  Port_broadcast_check(OLPpox_all, position);
  Port_broadcast_check(OLPpoy_all, position+1);
  Port_broadcast_check(OLPpoz_all, position+2);
  if (spin==1) Port_broadcast_file();
  free_OLP_r();
}

static void Port_broadcast_units(void)
{
  MPI_Comm saved = mpi_comm_level1;
  Port_in_both_orders(Port_broadcast_rows);
  mpi_comm_level1 = saved;
  Port_broadcast_blocks(0, 0);
  Port_broadcast_blocks(2, 1);
  Port_broadcast_blocks(4, 3);
}

#endif
