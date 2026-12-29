/* The helper executable wraps only the startup call to main. Its four
 * callbacks come from the same untouched object as the original CLI.
 * Port_coordinate_observe only prepares inputs and prints observations. */
extern void ATV(double *, double *, double *, double *, double *, double *);
extern void fnjoint(char *, char *, char *);
extern void chcp(char *, char *);
extern double sgn(double);
extern int Port_coordinate_observe(__typeof__(ATV) *, __typeof__(fnjoint) *,
                                   __typeof__(chcp) *, __typeof__(sgn) *);

int __wrap_main(void) {
  return Port_coordinate_observe(ATV, fnjoint, chcp, sgn);
}
