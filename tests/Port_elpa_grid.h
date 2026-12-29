/* The block-cyclic grid of the two ELPA observers. Include after openmx_common.h. */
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
