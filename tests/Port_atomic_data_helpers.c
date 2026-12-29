/* Test-only caller of the atomic-data helpers; no helper implementation here.
 * One function table is filled either with the original C functions of
 * expao.c, mpao.c, gen_defile.c, DFT_DATA19/PAO/mpao.c or pdb2pao.c (compiled
 * with -Dmain=Port_original_main, define PORT_ATOMIC_ORIGINAL here) or with the
 * Rust functions of the same original names (tests/Port_atomic_data_helpers.rs.in).
 * The same calls and printf observations therefore run on both sides. */
#include <stdio.h>
#include <string.h>

typedef struct {
  char *(*string_tolower)(char *, char *); /* absent from gen_defile.c */
  int (*input_open)(const char *);
  int (*input_close)(void);
  int (*input_cmpstring)(const char *, int *, int, char **, int *);
  int (*input_errorCount)(void);
  int (*input_logical)(const char *, int *, const int);
  int (*input_int)(const char *, int *, const int);
  int (*input_double)(const char *, double *, const double);
  int (*input_string)(const char *, char *, const char *);
  int (*input_string2int)(const char *, int *, int, char **, int *);
  int (*input_stringv)(const char *, const int, char **, char **);
  int (*input_doublev)(const char *, const int, double *, double *);
  int (*input_intv)(const char *, int, int *, int *);
  FILE *(*input_find)(const char *);
  int (*input_last)(const char *);
  char *(*mystrcasestr)(char *, const char *);
} Port_parser;

typedef struct {
  void (*Set_Names)(void);
  void (*pdb2pao)(char *, char *, char *);
  char *(*substr)(char *, const char *, int, int);
  void (*strcpy2)(char (*)[100], char *, char *);
  char (*Name_Residues)[100];
  char (*NameAtoms)[100][2][100];
  int *Num_Atoms;
} Port_pdb;

void Port_atomic_data_parser(const Port_parser *P, const char *Port_main_file,
                             const char *Port_nested_file, const char *Port_missing_file) {
  static const char *const Port_logical_keys[] = {
    "flag.on", "FLAG.YES", "flag.true", "flag.dottrue", "flag.ok", "flag.off", "flag.no",
    "flag.false", "flag.dotfalse", "flag.ng", "flag.bad", "flag.single", "flag.absent"};
  static const char *const Port_int_keys[] = {"int.value", "INT.VALUE", "int.neg", "int.bad",
                                              "int.single", "int.absent"};
  static const char *const Port_double_keys[] = {"double.value", "double.exp", "double.bad",
                                                 "double.single", "double.absent"};
  static const char *const Port_string_keys[] = {"string.value", "string.single", "string.absent"};
  static const char *const Port_unit_keys[] = {"unit.ang", "unit.au", "unit.bohr", "unit.bad",
                                               "unit.single", "unit.absent"};
  static const char *const Port_stringv_keys[] = {"vector.str", "vector.short", "vector.absent"};
  static const char *const Port_doublev_keys[] = {"vector.dbl", "VECTOR.DBL", "vector.dblbad",
                                                  "vector.short", "vector.absent"};
  static const char *const Port_intv_keys[] = {"vector.int", "vector.intbad", "vector.short",
                                               "vector.absent"};
  static const char *const Port_compare[] = {"ON", "off", "of", "maybe"};
  char Port_ang[] = "Ang", Port_au[] = "AU", Port_bohr[] = "bohr";
  char *Port_units[3] = {Port_ang, Port_au, Port_bohr};
  int Port_unit_values[3] = {0, 1, 2};
  char Port_on[] = "on", Port_off[] = "off";
  char *Port_switch[2] = {Port_on, Port_off};
  int Port_switch_values[2] = {1, 0};
  char Port_line[200];
  int Port_i, Port_k;

  Port_k = P->input_open(Port_main_file);
  printf("OPEN %d errors %d\n", Port_k, P->input_errorCount());
  for (Port_i = 0; Port_i < 13; Port_i++) {
    int Port_ret = -7, Port_rc = P->input_logical(Port_logical_keys[Port_i], &Port_ret, 5);
    printf("LOGICAL %s %d %d %d\n", Port_logical_keys[Port_i], Port_rc, Port_ret, P->input_errorCount());
  }
  for (Port_i = 0; Port_i < 6; Port_i++) {
    int Port_ret = -7, Port_rc = P->input_int(Port_int_keys[Port_i], &Port_ret, 11);
    printf("INT %s %d %d %d\n", Port_int_keys[Port_i], Port_rc, Port_ret, P->input_errorCount());
  }
  for (Port_i = 0; Port_i < 5; Port_i++) {
    double Port_ret = -7.5;
    int Port_rc = P->input_double(Port_double_keys[Port_i], &Port_ret, 0.125);
    printf("DOUBLE %s %d %a %d\n", Port_double_keys[Port_i], Port_rc, Port_ret, P->input_errorCount());
  }
  for (Port_i = 0; Port_i < 3; Port_i++) {
    char Port_ret[200];
    int Port_rc = P->input_string(Port_string_keys[Port_i], Port_ret, "fallback");
    printf("STRING %s %d %s %d\n", Port_string_keys[Port_i], Port_rc, Port_ret, P->input_errorCount());
  }
  for (Port_i = 0; Port_i < 6; Port_i++) {
    int Port_ret = -7;
    int Port_rc = P->input_string2int(Port_unit_keys[Port_i], &Port_ret, 3, Port_units, Port_unit_values);
    printf("STRING2INT %s %d %d %d\n", Port_unit_keys[Port_i], Port_rc, Port_ret, P->input_errorCount());
  }
  for (Port_i = 0; Port_i < 4; Port_i++) {
    int Port_ret = -7;
    int Port_rc = P->input_cmpstring(Port_compare[Port_i], &Port_ret, 2, Port_switch, Port_switch_values);
    printf("CMPSTRING %s %d %d\n", Port_compare[Port_i], Port_rc, Port_ret);
  }
  for (Port_i = 0; Port_i < 3; Port_i++) {
    char Port_values[3][100], Port_d0[] = "d0", Port_d1[] = "d1", Port_d2[] = "d2";
    char *Port_ret[3] = {Port_values[0], Port_values[1], Port_values[2]};
    char *Port_default[3] = {Port_d0, Port_d1, Port_d2};
    int Port_rc = P->input_stringv(Port_stringv_keys[Port_i], 3, Port_ret, Port_default);
    printf("STRINGV %s %d %s|%s|%s %d\n", Port_stringv_keys[Port_i], Port_rc, Port_ret[0], Port_ret[1],
           Port_ret[2], P->input_errorCount());
  }
  for (Port_i = 0; Port_i < 5; Port_i++) {
    double Port_ret[3], Port_default[3] = {0.5, 1.5, 2.5};
    int Port_rc = P->input_doublev(Port_doublev_keys[Port_i], 3, Port_ret, Port_default);
    printf("DOUBLEV %s %d %a %a %a %d\n", Port_doublev_keys[Port_i], Port_rc, Port_ret[0], Port_ret[1],
           Port_ret[2], P->input_errorCount());
  }
  for (Port_i = 0; Port_i < 4; Port_i++) {
    int Port_ret[3], Port_default[3] = {4, 5, 6};
    int Port_rc = P->input_intv(Port_intv_keys[Port_i], 3, Port_ret, Port_default);
    printf("INTV %s %d %d %d %d %d\n", Port_intv_keys[Port_i], Port_rc, Port_ret[0], Port_ret[1],
           Port_ret[2], P->input_errorCount());
  }
  {
    FILE *Port_found = P->input_find("<block.one");
    Port_k = P->input_last("block.one>");
    printf("FIND <block.one %d LAST %d\n", Port_found != NULL, Port_k);
    Port_found = P->input_find("<BLOCK.TWO");
    Port_k = P->input_last("block.two>");
    printf("FIND <BLOCK.TWO %d LAST %d\n", Port_found != NULL, Port_k);
    Port_found = P->input_find("<block.three");
    if (Port_found != NULL) {
      double Port_value = 0.0;
      int Port_read = fscanf(Port_found, "%lf", &Port_value);
      Port_k = P->input_last("block.three>");
      printf("FIND <block.three 1 READ %d %a LAST %d\n", Port_read, Port_value, Port_k);
    }
    Port_found = P->input_find("<block.absent");
    printf("FIND <block.absent %d\n", Port_found != NULL);
    Port_found = P->input_find("<block.one");
    if (Port_found != NULL && fgets(Port_line, 200, Port_found) != NULL) printf("NEXT %s", Port_line);
  }
  {
    char Port_text[] = "Alpha.Beta gamma", Port_upper[] = "BETA", Port_absent[] = "delta";
    char *Port_hit = P->mystrcasestr(Port_text, Port_upper);
    char *Port_miss = P->mystrcasestr(Port_text, Port_absent);
    printf("STRCASE %ld %d\n", Port_hit ? (long)(Port_hit - Port_text) : -1L, Port_miss == NULL);
  }
  if (P->string_tolower != NULL) {
    char Port_in[] = "MiXeD Case 12", Port_out[32];
    memset(Port_out, '#', 31);
    Port_out[31] = '\0';
    char *Port_ret = P->string_tolower(Port_in, Port_out);
    printf("LOWER %d %s\n", Port_ret == Port_in, Port_out);
  }
  Port_k = P->input_open(Port_nested_file);
  printf("NEST %d errors %d\n", Port_k, P->input_errorCount());
  {
    int Port_ret = -7, Port_rc = P->input_int("int.value", &Port_ret, 0);
    printf("NESTED INT %d %d\n", Port_rc, Port_ret);
    Port_rc = P->input_close();
    printf("CLOSE %d errors %d\n", Port_rc, P->input_errorCount());
    Port_ret = -7;
    Port_rc = P->input_int("int.value", &Port_ret, 0);
    printf("OUTER INT %d %d\n", Port_rc, Port_ret);
  }
  printf("MISSING %d\n", P->input_open(Port_missing_file));
  for (Port_k = 0; P->input_open(Port_nested_file); Port_k++) {
  }
  printf("MAXNEST %d\n", Port_k);
  fflush(stdout);
}

void Port_atomic_data_pdb(const Port_pdb *P) {
  static const char *const Port_unknown[][2] = {
    {"UNK", "CA "}, {"ALA", "ZZZ"}, {"XXX", "ZZZ"}, {"GLY", "OXT"}, {"CYS", "CA "}, {"cys", ""}};
  static const char Port_record[] =
    "ATOM      1  N   MET A   1      27.340  24.430   2.614  1.00  9.67           N";
  char Port_pao[100], Port_res[100], Port_atom[100], Port_buffer[100];
  char Port_names[2][100];
  int Port_i, Port_j, Port_empty = 0;

  P->Set_Names();
  for (Port_i = 0; Port_i < 100; Port_i++)
    if (P->Num_Atoms[Port_i] || P->Name_Residues[Port_i][0])
      printf("RESIDUE %d %s %d\n", Port_i, P->Name_Residues[Port_i], P->Num_Atoms[Port_i]);
  for (Port_i = 0; Port_i < 30; Port_i++)
    for (Port_j = 0; Port_j < 100; Port_j++) {
      if (P->NameAtoms[Port_i][Port_j][0][0] || P->NameAtoms[Port_i][Port_j][1][0])
        printf("TABLE %d %d %s|%s\n", Port_i, Port_j, P->NameAtoms[Port_i][Port_j][0],
               P->NameAtoms[Port_i][Port_j][1]);
      else
        Port_empty++;
    }
  printf("EMPTY %d\n", Port_empty);
  for (Port_i = 0; Port_i < 20; Port_i++)
    for (Port_j = 0; Port_j <= P->Num_Atoms[Port_i]; Port_j++) {
      strcpy(Port_res, P->Name_Residues[Port_i]);
      strcpy(Port_atom, P->NameAtoms[Port_i][Port_j][0]);
      strcpy(Port_pao, "unset");
      P->pdb2pao(Port_pao, Port_res, Port_atom);
      printf("MAP %s|%s|%s\n", Port_res, Port_atom, Port_pao);
    }
  for (Port_i = 0; Port_i < 6; Port_i++) {
    strcpy(Port_res, Port_unknown[Port_i][0]);
    strcpy(Port_atom, Port_unknown[Port_i][1]);
    strcpy(Port_pao, "unset");
    P->pdb2pao(Port_pao, Port_res, Port_atom);
    printf("MAP %s|%s|%s\n", Port_res, Port_atom, Port_pao);
  }
  printf("SUBSTR %s|", P->substr(Port_buffer, Port_record, 0, 4));
  printf("%s|", P->substr(Port_buffer, Port_record, 13, 16));
  printf("%s|", P->substr(Port_buffer, Port_record, 17, 20));
  printf("%s|", P->substr(Port_buffer, Port_record, 23, 26));
  printf("%s|", P->substr(Port_buffer, Port_record, 31, 38));
  printf("%s|\n", P->substr(Port_buffer, Port_record, 5, 5));
  {
    char Port_first[] = "CB ", Port_second[] = "C1";
    memset(Port_names, '#', sizeof(Port_names));
    P->strcpy2(Port_names, Port_first, Port_second);
    printf("STRCPY2 %s|%s|%c\n", Port_names[0], Port_names[1], Port_names[0][5]);
  }
  fflush(stdout);
}

#ifdef PORT_ATOMIC_ORIGINAL
#ifdef PORT_PDB2PAO
extern void Set_Names();
extern void pdb2pao(char pao[100], char res[100], char atom[100]);
extern char *substr(char *buffer, const char *string, int nStart, int nStop);
extern void strcpy2(char names[2][100], char pdb[100], char pao[100]);
extern char Name_Residues[100][100];
extern char NameAtoms[30][100][2][100];
extern int Num_Atoms[100];
int main(void) {
  Port_pdb Port_table = {Set_Names, pdb2pao, substr, strcpy2, Name_Residues, NameAtoms, Num_Atoms};
  Port_atomic_data_pdb(&Port_table);
  return 0;
}
#else
#ifndef PORT_NO_STRING_TOLOWER
extern char *string_tolower(char *buf, char *buf1);
#endif
extern int input_open(const char *fname);
extern int input_close(void);
extern int input_cmpstring(const char *str, int *ret, int nvals, char **strval, int *ivals);
extern int input_errorCount(void);
extern int input_logical(const char *key, int *ret, const int defval);
extern int input_int(const char *key, int *ret, const int defval);
extern int input_double(const char *key, double *ret, const double defval);
extern int input_string(const char *key, char *ret, const char *defval);
extern int input_string2int(const char *key, int *ret, int nvals, char **strval, int *ivals);
extern int input_stringv(const char *key, const int nret, char **ret, char **defval);
extern int input_doublev(const char *key, const int nret, double *ret, double *defval);
extern int input_intv(const char *key, int nret, int *ret, int *defval);
extern FILE *input_find(const char *key);
extern int input_last(const char *key);
extern char *mystrcasestr(char *str1, const char *str2);
int main(int Port_argc, char **Port_argv) {
#ifdef PORT_NO_STRING_TOLOWER
  char *(*Port_lower)(char *, char *) = NULL;
#else
  char *(*Port_lower)(char *, char *) = string_tolower;
#endif
  Port_parser Port_table = {Port_lower, input_open, input_close, input_cmpstring, input_errorCount,
                            input_logical, input_int, input_double, input_string, input_string2int,
                            input_stringv, input_doublev, input_intv, input_find, input_last,
                            mystrcasestr};
  if (Port_argc != 4) return 2;
  Port_atomic_data_parser(&Port_table, Port_argv[1], Port_argv[2], Port_argv[3]);
  return 0;
}
#endif
#endif
