/* C-side entry to the private Gauss_Legendre1 of the unchanged original
 * Gauss_Legendre.c, whose only call is commented out (so the reference
 * object does not even contain it). The original file is included verbatim
 * and this translation unit is compiled with the reference flags in place of
 * Gauss_Legendre.o; it also supplies Gauss_Legendre and Gauss_Legendre2.
 * The Rust side exports the same entry from
 * runtime/source/src/Gauss_Legendre/port_test_probe.rs (feature
 * port-test-probes). Used by tests/Port_unit_harness.c. */
#include "Gauss_Legendre.c"

void Port_Gauss_Legendre1(int n, double x[], double w[], int *ncof, int *flag)
{
  Gauss_Legendre1(n, x, w, ncof, flag);
}
