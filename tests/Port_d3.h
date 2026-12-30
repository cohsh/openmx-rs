/* Shared limit_c6 observer. Include after Port_observer.h. */
int limit_c6(int *iat);

static void Port_case_limit_c6(void)
{
  static const int Port_iat[] = {-250, 0, 1, 94, 100, 101, 200, 201, 406, 1000};
  int Port_k, iat;
  for (Port_k=0; Port_k<PORT_RUNS(Port_iat); Port_k++) {
    iat = Port_iat[Port_k];
    printf("limit_c6(%d) =", iat);
    printf(" %d,", limit_c6(&iat));
    printf(" iat %d\n", iat);
  }
}
