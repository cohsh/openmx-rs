/* Include after Port_lno_units.h in the unit driver. Expose Output with
 * the driver's private-entry mechanism on both links. */
#ifndef PORT_SCF_FILE_UNITS_H
#define PORT_SCF_FILE_UNITS_H

#include <errno.h>

extern int order_max;
void Port_SCF2File_Output(FILE *fp, char *inputfile, double ******position, double *****momentum);

/* SCF2File.c:182 evaluates an unset FILE pointer on nonhosts. Exercise the
 * writer itself with a defined pointer on every rank. The two communicator
 * orders put different processes in charge of the file. */
static void Port_scf_file_output(int me, int size)
{
  static int pass;
  static Port_atom_blocks fourth;
  static int origin[PORT_ATOMS], *images[PORT_ATOMS];
  static double xyz[PORT_ATOMS][4], *points[PORT_ATOMS];
  const int contracted = pass++;
  PORT_REQUIRE(contracted<=1 && order_max==1);
  SpinP_switch = 1;
  Port_lno_prepare(0, me, size, 1);
  Port_lno_blocks(1);
  F_G2M = S_G2M;
  for (int ga=0; ga<=atomnum; ga++) {
    images[ga] = origin;
    points[ga] = xyz[ga];
    xyz[ga][1] = ga/8.0;
  }
  TCpyCell = 0;
  atv_ijk = ncn = images;
  atv = Gxyz = points;
  List_YOUSO[8] = PORT_ATOMS;
  List_YOUSO[5] = 3;
  SpinP_switch = 3;
  List_YOUSO[23] = SpinP_switch+1;
  Cnt_switch = PeriodicGamma_flag = contracted;
  Solver = 2;

  /* Rotate four distinguishable, read-only blocks across the file sections.
   * The two LNO channels have already been filled with collinear indices. */
  double ****a = Port_lno.nh[0], ****b = Port_lno.nh[1], ****s = Port_sys.atoms;
  double ****d = Port_fill_blocks(&fourth);
  for (int m=1; m<=Matomnum; m++) d[m][0][0][0] *= -1.0;
  double ****fields[] = {a, b, s, d, a, b, s};
  double *****position[] = {fields+1, fields+2, fields+3};
  double *****density = fields+3;
  H = fields;
  CntH = fields+1;
  iHNL = fields+2;
  OLP = fields+2;
  CntOLP = fields+3;
  DM = &density;
  iDM = &H;

  /* The original writes the entire 256-byte fgets buffer. Fill it on
   * the first read, including the newline and terminating zero. */
  char input[32], output[32], record[256];
  FILE *fp = NULL;
  snprintf(input, sizeof(input), "scf-file-%d.dat", contracted);
  snprintf(output, sizeof(output), "scf-file-%d.scfout", contracted);
  if (me==Host_ID) {
    FILE *source = fopen(input, "wbx");
    PORT_REQUIRE(source!=NULL);
    memset(record, 'A'+contracted, sizeof(record)-2);
    record[sizeof(record)-2] = '\n';
    record[sizeof(record)-1] = '\0';
    PORT_REQUIRE(fwrite(record, 1, sizeof(record)-1, source)==sizeof(record)-1);
    PORT_REQUIRE(fclose(source)==0);
    fp = fopen(output, "w+bx");
    PORT_REQUIRE(fp!=NULL);
  }

  MPI_Comm team = mpi_comm_level1;
  Port_sizes_sent = Port_sizes_received = 0;
  Port_spinor_comm = &team;
  Port_SCF2File_Output(fp, input, position, fields);
  Port_spinor_comm = NULL;
  H = CntH = iHNL = OLP = CntOLP = NULL;
  DM = iDM = NULL;
  /* H, iHNL, S, position, momentum, DM and iDM each send one size per
   * channel and remote atom. The driver compares every byte of both files. */
  const int channels = 4+3+1+3+3+4+2;
  PORT_REQUIRE(Port_sizes_sent==(me==Host_ID ? 0 : channels*Matomnum));
  PORT_REQUIRE(Port_sizes_received==(me==Host_ID ? channels*(atomnum-Matomnum) : 0));
  if (me==Host_ID) {
    int neighbors = 0, elements = 0, solver, count;
    char saved[sizeof(record)];
    for (int ga=1; ga<=atomnum; ga++) neighbors += FNAN[ga]+1;
    for (int r=0; r<size; r++) elements += Port_sys.rank_values[r];
    long prefix = (7+4+2*atomnum+2*neighbors)*sizeof(int)
                + (4+6*4+4*atomnum+channels*elements)*sizeof(double);
    PORT_REQUIRE(!ferror(fp) && fflush(fp)==0 && fseek(fp, prefix, SEEK_SET)==0);
    PORT_REQUIRE(fread(&solver, sizeof(solver), 1, fp)==1 && solver==(contracted ? 3 : 2));
    PORT_REQUIRE(fseek(fp, 10*sizeof(double), SEEK_CUR)==0);
    PORT_REQUIRE(fread(&count, sizeof(count), 1, fp)==1 && count==1);
    PORT_REQUIRE(fread(saved, 1, sizeof(saved), fp)==sizeof(saved));
    PORT_REQUIRE(!memcmp(record, saved, sizeof(saved)) && fgetc(fp)==EOF && feof(fp));
    PORT_REQUIRE(fclose(fp)==0);
  }
}

static void Port_scf_file_units(void)
{
  MPI_Comm saved = mpi_comm_level1;
  /* A non-write mode allocates and releases the two temporary matrices. */
  Port_set_cluster(2, Port_rank, Port_nproc);
  strcpy(filepath, "./");
  strcpy(filename, "scf-skip");
  Port_record_start();
  SCF2File("read", "");
  Port_record_stop();
  PORT_REQUIRE(Port_taken>0);
  if (Port_rank==Host_ID) PORT_REQUIRE(fopen("scf-skip.scfout", "rb")==NULL && errno==ENOENT);
  Port_in_both_orders(Port_scf_file_output);
  mpi_comm_level1 = saved;
}

/* A separate cleanup boundary test. Spin 2 is outside the input reader's
 * domain. Only free_OLP_r sees it, with no H allocation to release. */
static void Port_scf_file_release(int me, int size)
{
  double *****axes[] = {&OLPpox, &OLPpoy, &OLPpoz};
  Port_set_cluster(1, me, size);
  PORT_REQUIRE(atomnum==0 && Matomnum==0);
  SpinP_switch = 0;
  Port_record_start();
  for (int k=0; k<PORT_RUNS(axes); k++) {
    PORT_ROWS(*axes[k], 1, 1);
    PORT_ROWS((*axes[k])[0][0], 1, 1);
    (*axes[k])[0][0][0][0] = 0.0;
  }
  OLP = &OLPpox;
  broadcast_S_matrix_elements_to_all_processes(me);
  broadcast_Position_matrix_elements_to_all_processes(me);
  OLP = NULL;
  SpinP_switch = 2;
  free_OLP_r();
  Port_record_stop();
}

#endif
