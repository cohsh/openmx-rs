/* Shared driver for the original Timetool.c library unit and its Rust port.
 * Link it to either implementation; define PORT_REFERENCE_TESTS_TIMETOOL_MAIN
 * for the original-C executable. CPU times come from the preloaded test
 * boundary (scripted times()), so every printed field is reproducible. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void Timetool_times(char *name, char *flag);

static void Port_call(const char *name, const char *flag)
{
  /* The original API takes non-const char pointers; neither is written. */
  Timetool_times((char *)name, (char *)flag);
}

int Port_reference_tests_Timetool(void)
{
  const char *scenario = getenv("PORT_TIMETOOL_SCENARIO");
  if (scenario == NULL) scenario = "tree";
  if (strcmp(scenario, "tree") == 0) {
    /* The call sequence of the original's inactive "#if 0" main, without its
       foo() CPU load: nested, repeated, re-entered and sibling regions. */
    Port_call(NULL, "init");
    Port_call("1", "enter");
    Port_call("2", "enter");
    Port_call("2", "exit");
    Port_call("3", "enter");
    Port_call("4", "enter");
    Port_call("4", "exit");
    Port_call("5", "enter");
    Port_call("5", "exit");
    Port_call("4", "enter");
    Port_call("4", "exit");
    Port_call("5", "enter");
    Port_call("5", "exit");
    Port_call("3", "exit");
    Port_call("1", "exit");
    Port_call("6", "enter");
    Port_call("6", "exit");
    Port_call(NULL, "print");
  } else if (strcmp(scenario, "aliases") == 0) {
    /* Case-insensitive flags and names, start/end aliases, a name longer than
       the 30-column field, and the show/output print aliases. */
    Port_call(NULL, "INIT");
    Port_call("Alpha", "Start");
    Port_call("beta", "ENTER");
    Port_call("BETA", "End");
    Port_call("gamma", "start");
    Port_call("gamma", "exit");
    Port_call("alpha", "EXIT");
    Port_call("a-very-long-routine-name-beyond-thirty-columns", "enter");
    Port_call("a-very-long-routine-name-beyond-thirty-columns", "end");
    Port_call(NULL, "Show");
    Port_call(NULL, "output");
  } else if (strcmp(scenario, "undefined") == 0) {
    /* The original diagnostic for an unknown flag, followed by exit(100). */
    Port_call(NULL, "init");
    Port_call("x", "enter");
    Port_call("x", "pause");
  } else {
    fprintf(stderr, "unknown Timetool scenario %s\n", scenario);
    return 90;
  }
  return 0;
}

#ifdef PORT_REFERENCE_TESTS_TIMETOOL_MAIN
int main(void)
{
  return Port_reference_tests_Timetool();
}
#endif
