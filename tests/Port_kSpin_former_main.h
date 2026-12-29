/* What the main function of an earlier kSpin.c did around its dispatch, and the reference keeps disabled ("Disabled by
 * N. Yamaguchi"): the orbital tables that Band_Dispersion.c and Circular_Search.c read. The observers of these two
 * include it. The statements are unchanged but for the declarations. */
#include <stdio.h>
#include <stdlib.h>
#include "mpi.h"

/* read_scfout.h, Tools_BandCalc.h and GetOrbital.h (objects of the linked program). */
extern int atomnum, *Total_NumOrbs;
extern int TNO_MAX, ClaOrb_MAX[2], **ClaOrb;
extern char OrbSym[5][2], **OrbName, **An2Spe;
void Classify_OrbNum(int **ClaOrb, char **An2Spe, int Print_AtomInfo);
#define asize10         10

/* kSpin.c:216-264. */
static void Port_former_main_setup(int myrank)
{
  int i, j;
  // ### Total Num Orbs  ###
  TNO_MAX = 0;
  for(i=1;i<=atomnum;i++){
  if(TNO_MAX < Total_NumOrbs[i]) TNO_MAX = Total_NumOrbs[i];
  }
  // ### Classify Orbs   ###
  An2Spe = (char**)malloc(sizeof(char*)*(atomnum+1));
  for (i=0; i<=atomnum; i++){
  An2Spe[i] = (char*)malloc(sizeof(char)*(asize10));
  }
  ClaOrb = (int**)malloc(sizeof(int*)*(atomnum+1));
  for (i=0; i<=atomnum; i++){
  ClaOrb[i] = (int*)malloc(sizeof(int)*(TNO_MAX+1));
  for (j=0; j<=TNO_MAX; j++) ClaOrb[i][j]=0;
  }
  MPI_Barrier(MPI_COMM_WORLD);

  if (myrank == 0){
  Classify_OrbNum(ClaOrb, An2Spe, 1);
  }else{
  Classify_OrbNum(ClaOrb, An2Spe, 0);
  }

  ClaOrb_MAX[1] = 0;
  for(i=1;i<=atomnum;i++){
  for (j=0; j<=TNO_MAX; j++){
  if(ClaOrb_MAX[1] < ClaOrb[i][j]) ClaOrb_MAX[1] = ClaOrb[i][j];
  }
  } ClaOrb_MAX[0] = 0;
  OrbSym[0][0] = 's';  OrbSym[0][1] = '\0';
  OrbName = (char**)malloc(sizeof(char*)*(ClaOrb_MAX[1]+1));
  for (i=0; i<=ClaOrb_MAX[1]; i++){
  OrbName[i] = (char*)malloc(sizeof(char)*3);
  if (i == 0){// 0
  OrbName[i][0]='s';  OrbName[i][1]=(char)(1+48);      OrbName[i][2]='\0';
  }else if(i > 0 && i < 4){// 1,2,3
  if (ClaOrb_MAX[0] < 1){ ClaOrb_MAX[0] = 1; OrbSym[1][0] = 'p';   OrbSym[1][1] = '\0';}
  OrbName[i][0]='p';  OrbName[i][1]=(char)((i+0)+48);  OrbName[i][2]='\0';
  }else if(i > 3 && i < 9){// 4,5,6,7,8
  if (ClaOrb_MAX[0] < 2){ ClaOrb_MAX[0] = 2; OrbSym[2][0] = 'd';   OrbSym[2][1] = '\0';}
  OrbName[i][0]='d';  OrbName[i][1]=(char)((i-3)+48);  OrbName[i][2]='\0';
  }else if(i >8 && i <16){// 9,10,11,12,13,14,15
  if (ClaOrb_MAX[0] < 3){ ClaOrb_MAX[0] = 3; OrbSym[3][0] = 'f';   OrbSym[3][1] = '\0';}
  OrbName[i][0]='f';  OrbName[i][1]=(char)((i-8)+48);  OrbName[i][2]='\0';
  }else{//16
  OrbName[i][0]=(char)((i-15)/10+48);
  OrbName[i][1]=(char)((i-15)%10+48);  OrbName[i][2]='\0';
  }
  //    if (myrank == 0) printf("OrbName:%s\n",OrbName[i]);
  }//i
}

/* kSpin.c:362-371. */
static void Port_former_main_free(void)
{
  int i;
  for (i=0; i<=ClaOrb_MAX[1]; i++){
    free(OrbName[i]);
  } free(OrbName);
  // ### (MulP Calculation)   ###
  for (i=0; i<=atomnum; i++){
    free(An2Spe[i]);
  } free(An2Spe);
  for (i=0; i<=atomnum; i++){
    free(ClaOrb[i]);
  } free(ClaOrb);
}
