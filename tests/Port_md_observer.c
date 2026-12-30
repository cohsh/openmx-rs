/* Observe the changes made by MD_pac in a fresh, single-rank MD.Type Opt
 * run. The SCF observer already records the input cell, positions and
 * energy gradients for each step. Keep Gxyz's sign convention here. */
#include <limits.h>
#include <stdint.h>
#include "methane_observer.h"
#include "openmx_common.h"
#include "mpi.h"

double __real_MD_pac(int iter, char *fname_input);

double __wrap_MD_pac(int iter, char *fname_input)
{
  const char *path = getenv("OPENMX_MD_SNAPSHOT");
  if (!path) return __real_MD_pac(iter, fname_input);

  int rank, size;
  MPI_Comm_rank(mpi_comm_level1, &rank);
  MPI_Comm_size(mpi_comm_level1, &size);
  if (size!=1 || rank!=0 || openmp_threads_num!=1 || MD_switch!=3 ||
      MD_Current_Iter!=0 || GeoOpt_RestartFromFile || Matomnum!=atomnum ||
      atomnum<1 || atomnum>INT_MAX/3) exit(95);
  if (!port_stream) {
    port_stream = port_open_stream(path, rank, size);
    if (!port_stream) exit(96);
    fprintf(port_stream, "OPT %d %d %d %d %d %d %d\n", size, openmp_threads_num, MD_switch,
            atomnum, MD_Current_Iter, MD_IterNumber, GeoOpt_RestartFromFile);
    port_double("MD_Opt_criterion", 0, MD_Opt_criterion);
    for (int i=1; i<=atomnum; i++)
      fprintf(port_stream, "FIXED %d %d %d %d\n", i, atom_Fixed_XYZ[i][1],
              atom_Fixed_XYZ[i][2], atom_Fixed_XYZ[i][3]);
  }

  size_t start = port_values;
  int atoms = atomnum;
  double (*before)[6] = malloc((size_t)atoms * sizeof(*before));
  if (!before) exit(97);
  fprintf(port_stream, "BEFORE %d %d\n", iter, MD_Opt_OK);
  for (int i=1; i<=atomnum; i++)
    for (int j=1; j<=3; j++) {
      before[i-1][j-1] = Gxyz[i][j];
      before[i-1][j+2] = Gxyz[i][16+j];
    }
  if (fflush(port_stream)) exit(98);
  double elapsed = __real_MD_pac(iter, fname_input);
  if (atoms!=atomnum) exit(95);
  fprintf(port_stream, "AFTER %d %d\n", iter, MD_Opt_OK);
  port_double("Max_Force", 0, Max_Force);
  port_double("SD_scaling", 0, SD_scaling);
  port_double("SD_scaling_user", 0, SD_scaling_user);
  /* The steepest-descent update shifts slots 1 through 5. */
  for (int k=1; k<=5; k++) port_double("Past_Utot", k, Past_Utot[k]);
  for (int i=1; i<=atomnum; i++)
    for (int j=1; j<=3; j++) {
      int axis = 3*(i-1) + j-1;
      port_double("displacement", axis, Gxyz[i][j] - before[i-1][j-1]);
      port_double("force_change", axis, Gxyz[i][16+j] - before[i-1][j+2]);
    }
  free(before);
  fprintf(port_stream, "END %d %zu\n", iter, port_values - start);
  if (fflush(port_stream) || ferror(port_stream)) exit(98);
  return elapsed;
}
