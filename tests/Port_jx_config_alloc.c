/* Test-only allocation profile for the unchanged original read_jx_config.
 * Original jx_config.c requests two ints for each id_cell row, then stores
 * indices 0, 1 and 2. Keep the caller's request and every numerical statement;
 * only this observer supplies storage for three ints to those three rows.
 * This profile does not make the original allocation contract well-defined.
 */
#include <inttypes.h>
#include <mpi.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

extern int num_ij_total, num_ij_bunch, num_poles, num_Kgrid[3];
extern int flag_periodic_sum, flag_LNO, SpinP_switch, atomnum;
extern int **id_atom, **id_cell;
extern double LNO_Occ_Cutoff;
extern int __real_read_jx_config(char *file, int Solver);
extern void *__real_malloc(size_t Port_size);

static _Thread_local int Port_active;
static _Thread_local FILE *Port_log;
static _Thread_local size_t Port_allocations;
static _Thread_local int Port_cell_count;
static _Thread_local void *Port_cells[3];
static _Thread_local size_t Port_cell_orders[3];

static void Port_require(int Port_condition, const char *Port_message)
{
  if (!Port_condition) {
    fprintf(stderr, "Port_jx_config_alloc: %s\n", Port_message);
    MPI_Abort(MPI_COMM_WORLD, 91);
    abort();
  }
}

void *__wrap_malloc(size_t Port_size)
{
  size_t Port_provided = Port_size;
  int Port_cell = -1;
  void *Port_result;
  if (Port_active && id_cell != NULL && Port_cell_count < 3) {
    Port_require(num_ij_total == 3 && Port_size == 2*sizeof(int),
                 "unexpected id_cell allocation sequence");
    Port_cell = Port_cell_count++;
    Port_provided = 3*sizeof(int);
  }
  Port_result = __real_malloc(Port_provided);
  if (Port_active) {
    Port_require(Port_result != NULL, "allocation failed");
    if (Port_cell >= 0) {
      Port_cells[Port_cell] = Port_result;
      Port_cell_orders[Port_cell] = Port_allocations;
    }
    fprintf(Port_log, "ALLOC %zu %zu %zu %d\n",
            Port_allocations++, Port_size, Port_provided, Port_cell);
  }
  return Port_result;
}

int __wrap_read_jx_config(char *file, int Solver)
{
  int Port_rank, Port_result, Port_i;
  char Port_name[96];
  union { double Port_value; uint64_t Port_bits; } Port_cutoff;
  MPI_Comm_rank(MPI_COMM_WORLD, &Port_rank);
  Port_require(Port_log == NULL && !Port_active && id_cell == NULL,
               "read_jx_config must be called once before id_cell exists");
  snprintf(Port_name, sizeof(Port_name), "Port_jx_config_alloc.rank-%d.txt", Port_rank);
  Port_log = fopen(Port_name, "wx");
  Port_require(Port_log != NULL, "cannot create allocation observation");
  fprintf(Port_log, "ENTER %d %d\n", Port_rank, Solver);
  Port_active = 1;
  Port_result = __real_read_jx_config(file, Solver);
  Port_active = 0;
  Port_require(Port_result == 0 && num_ij_total == 3 && Port_cell_count == 3,
               "original configuration did not return all three rows");
  Port_cutoff.Port_value = LNO_Occ_Cutoff;
  fprintf(Port_log, "CONFIG %d %d %d %d %d %d %d %d %d %016" PRIx64 "\n",
          num_ij_total, num_ij_bunch, num_poles, num_Kgrid[0], num_Kgrid[1],
          num_Kgrid[2], flag_periodic_sum, flag_LNO, SpinP_switch, Port_cutoff.Port_bits);
  for (Port_i = 0; Port_i < 3; Port_i++) {
    Port_require(Port_cells[Port_i] == id_cell[Port_i], "expanded row ownership differs");
    fprintf(Port_log, "CELL %d %zu %d %d %d %d %d\n", Port_i, Port_cell_orders[Port_i],
            id_atom[Port_i][0], id_atom[Port_i][1], id_cell[Port_i][0],
            id_cell[Port_i][1], id_cell[Port_i][2]);
  }
  fprintf(Port_log, "END %d %d %zu %d\n", Port_result, atomnum,
          Port_allocations, Port_cell_count);
  Port_require(fclose(Port_log) == 0, "cannot close allocation observation");
  /* Retain the non-NULL marker to reject a second configuration call. */
  return Port_result;
}
