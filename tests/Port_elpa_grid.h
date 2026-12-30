/* The block-cyclic grid of the two ELPA observers. Include after Port_observer.h. */
static int Port_index(int Port_l, int nblk, int Port_me, int Port_np)
{
  /* The negative block-size fixtures use a single process. */
  if (Port_np==1) return Port_l;
  return (Port_l/nblk*Port_np + Port_me)*nblk + Port_l%nblk;
}

static int Port_owned(int na, int nblk, int Port_me, int Port_np)
{
  int Port_n = 0;
  while (Port_index(Port_n, nblk, Port_me, Port_np)<na) Port_n++;
  return Port_n;
}

#define PORT_FOR_LOCAL(g, l, count, block, me, np) \
  for ((l)=0; ((g)=Port_index((l), (block), (me), (np)))<(count); (l)++)

static void Port_split_grid(MPI_Comm *Port_column, MPI_Comm *Port_row, int *Port_rows, int *Port_cols)
{
  MPI_Comm_split(MPI_COMM_WORLD, my_pcol, my_prow, Port_column);
  MPI_Comm_split(MPI_COMM_WORLD, my_prow, my_pcol, Port_row);
  *Port_rows = MPI_Comm_c2f(*Port_column);
  *Port_cols = MPI_Comm_c2f(*Port_row);
}

/* Public function of the ELPA module elpa_utilities (GNU Fortran ABI,
 * LOGICAL(4) result). */
int __elpa_utilities_MOD_map_global_array_index_to_local_index(
  int *iGLobal, int *jGlobal, int *iLocal, int *jLocal, int *nblk,
  int *np_rows, int *np_cols, int *my_prow, int *my_pcol);

#define PORT_RUNS(Port_list) ((int)(sizeof(Port_list)/sizeof(Port_list[0])))

/* ---- map_global_to_local.F90 (elpa_utilities) ---------------------------------- */

static void Port_case_map_global(void)
{
  static const int Port_nblk[] = {1, 2, 3, 16};
  static int Port_cells[43*14*3];     /* the result, iLocal and jLocal of each call */
  int Port_b, np_rows, np_cols, my_prow, my_pcol, iGlobal, jGlobal, nblk, *Port_cell;
  for (Port_b=0; Port_b<PORT_RUNS(Port_nblk); Port_b++)
    for (np_rows=1; np_rows<=3; np_rows++)
      for (np_cols=1; np_cols<=2; np_cols++)
        for (my_prow=0; my_prow<=np_rows; my_prow++)        /* my_prow==np_rows owns nothing */
          for (my_pcol=0; my_pcol<np_cols; my_pcol++) {
            nblk = Port_nblk[Port_b];
            Port_cell = Port_cells;
            for (iGlobal=-2; iGlobal<=40; iGlobal++)
              for (jGlobal=-1; jGlobal<=40; jGlobal+=3, Port_cell+=3) {
                Port_cell[1] = Port_cell[2] = -77;
                Port_cell[0] = __elpa_utilities_MOD_map_global_array_index_to_local_index(
                  &iGlobal, &jGlobal, &Port_cell[1], &Port_cell[2], &nblk, &np_rows, &np_cols, &my_prow, &my_pcol);
              }
            printf("map nblk=%d np=%dx%d me=%d,%d", nblk, np_rows, np_cols, my_prow, my_pcol);
            Port_i("", Port_cells, Port_cell - Port_cells);
          }
}
