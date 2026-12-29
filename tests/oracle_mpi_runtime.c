/* Test-only plain external MPI oracle. No OpenMX C/Fortran is linked. */
#include <mpi.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
_Static_assert(sizeof(int)==4 && sizeof(int32_t)==4 && sizeof(double)==8,"32-bit C int / binary64 required");
_Static_assert(_Generic((int32_t)0,int:1,default:0),"int32_t and C int must be the same C type on this ABI");
static const uint64_t patterns[8]={UINT64_C(0),UINT64_C(0x8000000000000000),UINT64_C(0x7ff8000000000137),UINT64_C(0x7ff0000000000000),UINT64_C(0xfff0000000000000),UINT64_C(1),UINT64_C(0x7fefffffffffffff),UINT64_C(0x3ff4000000000000)};
static FILE *output;
static int tag_upper;
static double from_bits(uint64_t b){double v;memcpy(&v,&b,8);return v;}
static double marker(int rank,int i){return from_bits(UINT64_C(0x40b123456789abcd)+17*((uint64_t)rank*20+(uint64_t)i));}
static void integers(const char *name,const int *v,int n){fprintf(output,"%s",name);for(int i=0;i<n;i++)fprintf(output," %d",v[i]);fputc('\n',output);}
static void doubles(const char *name,const double *v,int n){fprintf(output,"%s",name);for(int i=0;i<n;i++){uint64_t b;memcpy(&b,&v[i],8);fprintf(output," %016" PRIx64,b);}fputc('\n',output);}
static void receipt(const char *name,int sent,const MPI_Status *status,MPI_Datatype datatype){int source=-1,tag=-1,count=-1;if(status){source=status->MPI_SOURCE;tag=status->MPI_TAG;MPI_Get_count(status,datatype,&count);}fprintf(output,"%s %d %d %d %d\n",name,sent,source,tag,count);}
static void exercise(MPI_Comm comm,const char *name){
 int rank,size;MPI_Comm_rank(comm,&rank);MPI_Comm_size(comm,&size);fprintf(output,"@COMM %s %d %d %d\n",name,rank,size,tag_upper);MPI_Barrier(comm);char label[80];
 for(int root=0;root<size;root++){
  int a[7];for(int i=0;i<7;i++)a[i]=-9000-17*rank-i;if(rank==root)for(int i=0;i<3;i++)a[i]=100*root+i;
  MPI_Bcast(a,3,MPI_INT,root,comm);sprintf(label,"@BI %d",root);integers(label,a,7);MPI_Bcast(a,0,MPI_INT,root,comm);sprintf(label,"@BI0 %d",root);integers(label,a,7);
  double b[10];for(int i=0;i<10;i++)b[i]=marker(rank,i);if(rank==root)for(int i=0;i<8;i++)b[i]=from_bits(patterns[(i+root)%8]);
  MPI_Bcast(b,8,MPI_DOUBLE,root,comm);sprintf(label,"@BF %d",root);doubles(label,b,10);MPI_Bcast(b,0,MPI_DOUBLE,root,comm);sprintf(label,"@BF0 %d",root);doubles(label,b,10);
 }
 MPI_Op operations[3]={MPI_SUM,MPI_MIN,MPI_MAX};
 for(int which=0;which<3;which++){
  int a[5]={rank+1,-rank-1,2*rank,100+rank,-197},b[7]={-7000,-7001,-7002,-7003,-7004,-7005,-7006};
  MPI_Allreduce(a,b,4,MPI_INT,operations[which],comm);sprintf(label,"@AI %d",which);integers(label,b,7);MPI_Allreduce(a,b,0,MPI_INT,operations[which],comm);sprintf(label,"@AI0 %d",which);integers(label,b,7);
  double x[5]={0.5*(double)(rank+1),-0.25*(double)rank,(double)(rank-1),1.,-91.},y[7];for(int i=0;i<7;i++)y[i]=marker(rank,i);
  MPI_Allreduce(x,y,4,MPI_DOUBLE,operations[which],comm);sprintf(label,"@AF %d",which);doubles(label,y,7);MPI_Allreduce(x,y,0,MPI_DOUBLE,operations[which],comm);sprintf(label,"@AF0 %d",which);doubles(label,y,7);
 }
 for(int shift=0;shift<size;shift++){
  int destination=(rank+shift)%size,source=(rank-shift+size)%size;MPI_Request request;MPI_Status status;
  int a[5],b[7]={-6100,-6101,-6102,-6103,-6104,-6105,-6106};for(int i=0;i<5;i++)a[i]=100*rank+10*shift+i;int count=(rank+shift)%4;
  MPI_Isend(a,count,MPI_INT,destination,999,comm,&request);MPI_Recv(b,5,MPI_INT,source,999,comm,&status);MPI_Wait(&request,MPI_STATUS_IGNORE);sprintf(label,"@XI_STATUS %d",shift);receipt(label,1,&status,MPI_INT);sprintf(label,"@XI %d",shift);integers(label,b,7);
  double x[8],y[10];for(int i=0;i<8;i++)x[i]=from_bits(patterns[(i+rank)%8]);for(int i=0;i<10;i++)y[i]=marker(rank,i);
  MPI_Isend(x,8,MPI_DOUBLE,destination,1001,comm,&request);MPI_Recv(y,10,MPI_DOUBLE,source,1001,comm,&status);MPI_Wait(&request,MPI_STATUS_IGNORE);sprintf(label,"@XF_STATUS %d",shift);receipt(label,1,&status,MPI_DOUBLE);sprintf(label,"@XF %d",shift);doubles(label,y,10);
  MPI_Isend(a,0,MPI_INT,destination,tag_upper,comm,&request);MPI_Recv(b,0,MPI_INT,source,tag_upper,comm,&status);MPI_Wait(&request,MPI_STATUS_IGNORE);sprintf(label,"@XZ_STATUS %d",shift);receipt(label,1,&status,MPI_INT);
 }
 receipt("@EMPTY",0,NULL,MPI_INT);
 if(size>1){int a[3]={73,74,75},b[4]={-91,-92,-93,-94};MPI_Request request;MPI_Status status;int sent=rank==0,received=rank==1;
  if(sent)MPI_Isend(a,2,MPI_INT,1,7,comm,&request);if(received)MPI_Recv(b,3,MPI_INT,0,7,comm,&status);if(sent)MPI_Wait(&request,MPI_STATUS_IGNORE);receipt("@ONEWAY_STATUS",sent,received?&status:NULL,MPI_INT);integers("@ONEWAY",b,4);
 }else fprintf(output,"@ONEWAY_SKIPPED_SINGLETON\n");
 MPI_Barrier(comm);fprintf(output,"@END %s\n",name);
}
static void interop(int rank,int size){
 if(size!=2)MPI_Abort(MPI_COMM_WORLD,9);fprintf(output,"@INTEROP %d %d\n",rank,size);int other=1-rank;MPI_Status status;MPI_Request request;
 int a[5]={rank*100+1,rank*100+2,rank*100+3,rank*100+4,-77},b[7]={-11,-12,-13,-14,-15,-16,-17};
 MPI_Isend(a,4,MPI_INT,other,991,MPI_COMM_WORLD,&request);MPI_Recv(b,6,MPI_INT,other,991,MPI_COMM_WORLD,&status);MPI_Wait(&request,MPI_STATUS_IGNORE);receipt("@IX_STATUS",1,&status,MPI_INT);integers("@IX",b,7);
 double x[8],y[10];for(int i=0;i<8;i++)x[i]=from_bits(patterns[(i+rank)%8]);for(int i=0;i<10;i++)y[i]=marker(rank,i);
 MPI_Isend(x,8,MPI_DOUBLE,other,992,MPI_COMM_WORLD,&request);MPI_Recv(y,10,MPI_DOUBLE,other,992,MPI_COMM_WORLD,&status);MPI_Wait(&request,MPI_STATUS_IGNORE);receipt("@FX_STATUS",1,&status,MPI_DOUBLE);doubles("@FX",y,10);
 for(int root=0;root<2;root++){for(int i=0;i<7;i++)b[i]=-11-i;if(rank==root)for(int i=0;i<4;i++)b[i]=100*root+i;MPI_Bcast(b,4,MPI_INT,root,MPI_COMM_WORLD);char label[40];sprintf(label,"@IB %d",root);integers(label,b,7);}
 int sum[5]={-1,-2,-3,-4,-5};MPI_Allreduce(a,sum,4,MPI_INT,MPI_SUM,MPI_COMM_WORLD);integers("@IA",sum,5);MPI_Barrier(MPI_COMM_WORLD);
}
int main(int argc,char **argv){
 if(argc<2)return 2;int initialized,finalized;MPI_Initialized(&initialized);MPI_Finalized(&finalized);int before_i=initialized,before_f=finalized;MPI_Init(&argc,&argv);
 int rank,size,thread,flag;MPI_Comm_rank(MPI_COMM_WORLD,&rank);MPI_Comm_size(MPI_COMM_WORLD,&size);MPI_Query_thread(&thread);int support=thread==MPI_THREAD_SINGLE?0:thread==MPI_THREAD_FUNNELED?1:thread==MPI_THREAD_SERIALIZED?2:thread==MPI_THREAD_MULTIPLE?3:-1;
 int *upper=NULL;MPI_Comm_get_attr(MPI_COMM_WORLD,MPI_TAG_UB,&upper,&flag);if(!flag||!upper||*upper<32767)MPI_Abort(MPI_COMM_WORLD,7);tag_upper=*upper;
 char path[4096];if(snprintf(path,sizeof path,"%s/rank-%04d.txt",argv[1],rank)>=(int)sizeof path)MPI_Abort(MPI_COMM_WORLD,5);output=fopen(path,"wx");if(!output)MPI_Abort(MPI_COMM_WORLD,6);
 fprintf(output,"@LIFE %d %d\n",before_i,before_f);MPI_Initialized(&initialized);MPI_Finalized(&finalized);fprintf(output,"@LIFE %d %d\n",initialized,finalized);
 int major,minor,length;char version[MPI_MAX_LIBRARY_VERSION_STRING];MPI_Get_version(&major,&minor);MPI_Get_library_version(version,&length);fprintf(output,"@VERSION %d %d %d ",major,minor,length);for(int i=0;i<length;i++)fprintf(output,"%02x",(unsigned char)version[i]);fputc('\n',output);
 fprintf(output,"@META %d %d %d %d 4 8\n",rank,size,support,tag_upper);
 int si,s32,sd;MPI_Type_size(MPI_INT,&si);MPI_Type_size(MPI_INT32_T,&s32);MPI_Type_size(MPI_DOUBLE,&sd);if(si!=4||s32!=4||sd!=8)MPI_Abort(MPI_COMM_WORLD,8);fprintf(output,"@C_TYPES 1 %d %d %d\n",si,s32,sd);
 MPI_Errhandler handler;MPI_Comm_get_errhandler(MPI_COMM_WORLD,&handler);fprintf(output,"@C_DEFAULT_FATAL %d\n",handler==MPI_ERRORS_ARE_FATAL);MPI_Errhandler_free(&handler);
 if(argc>2&&strcmp(argv[2],"--interop")==0)interop(rank,size);
 else{
  exercise(MPI_COMM_WORLD,"world");MPI_Comm duplicate;MPI_Comm_dup(MPI_COMM_WORLD,&duplicate);exercise(duplicate,"duplicate");
  MPI_Comm parity;MPI_Comm_split(MPI_COMM_WORLD,rank%2,-rank,&parity);exercise(parity,"parity_reverse");
  MPI_Comm selected;MPI_Comm_split(MPI_COMM_WORLD,rank%2==0?0:MPI_UNDEFINED,rank,&selected);fprintf(output,"@SELECTED %d\n",selected!=MPI_COMM_NULL);if(selected!=MPI_COMM_NULL){exercise(selected,"selected");MPI_Comm_free(&selected);}
  MPI_Comm absent;MPI_Comm_split(MPI_COMM_WORLD,MPI_UNDEFINED,INT_MIN,&absent);if(absent!=MPI_COMM_NULL)MPI_Abort(MPI_COMM_WORLD,4);fprintf(output,"@SPLIT_ALL_NONE 1\n");
  MPI_Comm maximum;MPI_Comm_split(MPI_COMM_WORLD,INT_MAX,rank,&maximum);exercise(maximum,"maximum_color");
  MPI_Barrier(MPI_COMM_WORLD);MPI_Comm_free(&maximum);MPI_Comm_free(&parity);MPI_Comm_free(&duplicate);
 }
 MPI_Finalize();MPI_Initialized(&initialized);MPI_Finalized(&finalized);fprintf(output,"@LIFE %d %d\n",initialized,finalized);if(fclose(output))return 3;return 0;
}
