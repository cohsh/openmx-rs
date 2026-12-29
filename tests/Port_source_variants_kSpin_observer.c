/* kSpin with Band_Dispersion.c in it, the earlier body that kSpin.c dispatched as
 * Band_Dispersion() for Calc.Type 3. The
 * same object is linked into the original kSpin, with Band_Dispersion.o whose function is
 * renamed Port_Band_Dispersion_Band_Dispersion, and into the kSpin of the port (feature
 * port-test-probes). With PORT_SOURCE_VARIANT=Band_Dispersion the dispatch runs it in
 * place of BandDispersion; without it the wrapper only calls BandDispersion.
 *
 * Band_Dispersion reads TNO_MAX, ClaOrb, ClaOrb_MAX, OrbSym, OrbName and An2Spe, which its
 * former caller, the main function of that version of kSpin.c, set up after read_scfout
 * and freed after the dispatch (Port_kSpin_former_main.h); BandDispersion.c:205-248 does the
 * same itself. Without them the variant allocates rows of Data_MulP with TNO_MAX+1 = 1
 * element, and EigenValue_Problem writes past them. */
#include <string.h>
#include "Port_kSpin_former_main.h"

int __real_BandDispersion(void);
int Port_Band_Dispersion_Band_Dispersion(void);

int __wrap_BandDispersion(void)
{
  const char *Port_variant = getenv("PORT_SOURCE_VARIANT");
  int Port_rank, Port_result;
  if (!Port_variant || strcmp(Port_variant, "Band_Dispersion")) return __real_BandDispersion();
  MPI_Comm_rank(MPI_COMM_WORLD, &Port_rank);
  Port_former_main_setup(Port_rank);
  printf("ENTER Band_Dispersion TNO_MAX %d ClaOrb_MAX %d %d\n", TNO_MAX, ClaOrb_MAX[0], ClaOrb_MAX[1]);
  Port_result = Port_Band_Dispersion_Band_Dispersion();
  Port_former_main_free();
  printf("RETURN %d\n", Port_result);
  return Port_result;
}
