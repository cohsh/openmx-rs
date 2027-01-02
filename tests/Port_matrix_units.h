/* Include after Port_distributed in Port_unit_harness.c. The two dense
 * noncollinear builders take the same atom blocks without an SCF caller. */
#ifndef PORT_MATRIX_UNITS_H
#define PORT_MATRIX_UNITS_H

static dcomplex Port_matrix_guard(int i, int j)
{
  return (dcomplex){PORT_UNSET_VALUE-i, -PORT_UNSET_VALUE+j};
}

static void Port_matrix_order(int Port_me, int Port_size)
{
  /* Exercise each short-circuit operand separately. The orbital-only row
   * tests the last predicate directly, outside the input reader's SO rule.
   * Kind 4 repeats neighbours in different cells. Kind 2 leaves the first
   * rank without atoms in a world of more than one rank. */
  static const struct {
    int kind, so, hub, constraint, spin_field, orbital_field;
  } cases[] = {
    {.kind=1},
    {.kind=0},
    {.kind=4},
    {.kind=2, .so=1},
    {.kind=3, .hub=1},
    {.kind=0, .constraint=1},
    {.kind=4, .constraint=2},
    {.kind=3, .spin_field=1},
    {.kind=0, .orbital_field=1},
    {.kind=4, .so=1, .orbital_field=1}
  };
  static int shifts[][4] = {
    {0, 0, 0, 0}, {1, 1, 0, 0}, {2, 0, -1, 1}, {3, -1, 1, 0}, {4, 1, 0, -1}
  };
  static int *translations[PORT_RUNS(shifts)], image[PORT_RUNS(shifts)], *cells[PORT_ATOMS];
  static int owners[PORT_ATOMS];
  static Port_atom_blocks extra[6];
  SpinP_switch = 3;
  List_YOUSO[7] = PORT_ORBITALS;
  for (int h=0; h<PORT_RUNS(shifts); h++) {
    translations[h] = shifts[h];
    image[h] = h;
  }
  atv_ijk = translations;
  ncn = cells;
  G2ID = owners;

  for (int run=0; run<PORT_RUNS(cases); run++) {
    int first[PORT_CELLS], sorted[PORT_ATOMS] = {0};
    Port_unset(first);
    int orbitals = Port_distributed(cases[run].kind, Port_me, Port_size, first);
    int side = 2*orbitals + 2;
    dcomplex cluster[side][side], band[side][side], *rows[side];
    double ****channels[7], ****ordered[7], ***view[7][PORT_ATOMS] = {0};
    SO_switch = cases[run].so;
    Hub_U_switch = cases[run].hub;
    Constraint_NCS_switch = cases[run].constraint;
    Zeeman_NCS_switch = cases[run].spin_field;
    Zeeman_NCO_switch = cases[run].orbital_field;
    printf("matrix kind=%d flags=%d,%d,%d,%d,%d local=%d orbitals=%d\n", cases[run].kind,
           SO_switch, Hub_U_switch, Constraint_NCS_switch, Zeeman_NCS_switch, Zeeman_NCO_switch,
           Matomnum, orbitals);

    /* Recover ownership from the existing fixture's rank groups. */
    int pos = 1;
    for (int rank=0; rank<Port_size; rank++)
      for (int a=0; a<Port_sys.rank_atoms[rank]; a++)
        owners[Port_sys.order[pos++]] = rank;
    PORT_REQUIRE(pos==atomnum+1);
    for (int ga=1; ga<=atomnum; ga++) {
      PORT_REQUIRE(FNAN[ga]<PORT_RUNS(shifts));
      cells[ga] = image;
    }

    /* RH[0..3] and IH[0..2] all have defined, distinct storage. The
     * existing block filler supplies the atom and orbital dependence. */
    channels[0] = Port_sys.atoms;
    for (int b=1; b<PORT_RUNS(channels); b++) {
      channels[b] = Port_fill_blocks(&extra[b-1]);
      for (int m=1; m<=Matomnum; m++) {
        int ga = M2G[m];
        for (int h=0; h<=FNAN[ga]; h++)
          for (int i=0; i<Port_sys.widths[ga]; i++)
            for (int j=0; j<Port_sys.widths[natn[ga][h]]; j++)
              channels[b][m][h][i][j] = (b%2 ? -1 : 1)*(b+1)*(channels[b][m][h][i][j] + h/1024.0);
      }
    }

    /* The band host receives by ascending global atom with a common tag.
     * Reverse each rank's descending list and its block pointers together.
     * The cluster call keeps the original order for its broadcasts. */
    for (int b=0; b<PORT_RUNS(channels); b++) ordered[b] = view[b];
    for (int m=1; m<=Matomnum; m++) {
      int local = Matomnum + 1 - m;
      sorted[m] = M2G[local];
      PORT_REQUIRE(sorted[m-1]<sorted[m] && G2ID[sorted[m]]==Port_me);
      for (int b=0; b<PORT_RUNS(channels); b++) view[b][m] = channels[b][local];
    }
    Port_i(" G2ID", G2ID+1, atomnum);

    enum { Port_cluster_call, Port_gamma_call, Port_phase_call };
    for (int call=Port_cluster_call; call<=Port_phase_call; call++) {
      int offsets[PORT_CELLS], host = call==Port_phase_call ? Port_size-1 : 0;
      double step = call==Port_phase_call ? 0.0625 : 0.0;
      Port_unset(offsets);
      M2G = call==Port_cluster_call ? Port_sys.mine : sorted;
      Port_i(" M2G", M2G+1, Matomnum);
      /* The band sender packs column zero, including its imaginary part.
       * Keep the same row-specific marker at the receiver on every rank. */
      for (int i=0; i<side; i++) {
        rows[i] = call==Port_cluster_call ? cluster[i] : band[i];
        for (int j=0; j<side; j++) rows[i][j] = Port_matrix_guard(i, j);
      }

      Port_record_start();
      if (call==Port_cluster_call) {
        Hamiltonian_Cluster_NC(channels, channels+4, rows, offsets);
      } else {
        Hamiltonian_Band_NC(host, ordered, ordered+4, rows, offsets, 2*step, -3*step, step);
      }
      Port_record_stop();

      printf("%s host=%d k=%a,%a,%a\n", call==Port_cluster_call ? "Hamiltonian_Cluster_NC" : "Hamiltonian_Band_NC",
             call==Port_cluster_call ? -1 : host, 2*step, -3*step, step);
      Port_i(" MP", offsets, PORT_CELLS);
      PORT_REQUIRE(memcmp(offsets, first, sizeof(first))==0);
      PORT_REQUIRE(rows[0][0].r==(call==Port_cluster_call ? orbitals : 2*orbitals));
      for (int i=0; i<side; i++) {
        Port_z(" H", rows[i], side);
        for (int j=0; j<side; j++) {
          dcomplex value = rows[i][j], guard = Port_matrix_guard(i, j);
          if (i==0 || j==0 || i==side-1 || j==side-1) {
            if (i || j) PORT_REQUIRE(value.r==guard.r);
            PORT_REQUIRE(value.i==guard.i);
          } else {
            PORT_REQUIRE(isfinite(value.r) && isfinite(value.i));
            PORT_REQUIRE(value.r!=guard.r && value.i!=guard.i);
            if (i<=orbitals && j>orbitals)
              PORT_REQUIRE(value.r==rows[j][i].r && value.i==-rows[j][i].i);
            if (call==Port_gamma_call && Port_me==host)
              PORT_REQUIRE(value.r==cluster[i][j].r && value.i==cluster[i][j].i);
          }
        }
      }
      if (orbitals && call==Port_cluster_call)
        PORT_REQUIRE(rows[1][1+orbitals].r!=0 && rows[1][1+orbitals].i!=0);
      if (orbitals && call==Port_phase_call && Port_me==host) {
        /* The first neighbour of atom one has a nonzero lattice shift. */
        int j = first[natn[1][1]];
        PORT_REQUIRE(rows[1][j].r!=cluster[1][j].r || rows[1][j].i!=cluster[1][j].i);
      }
    }
    M2G = Port_sys.mine;
  }
}

static void Port_matrix_units(void)
{
  Port_in_both_orders(Port_matrix_order);
}

#endif
