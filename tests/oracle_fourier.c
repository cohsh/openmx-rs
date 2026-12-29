/* Test-only adapter calling complete unchanged FT_PAO/FT_NLP entry points.
 * FT routines and their original callees: T. Ozaki, GNU GPL.
 * Original malloc calls are linked to oracle_malloc below: its initialized
 * allocation makes the otherwise unused Bessel derivative read at k=0 defined.
 * This allocator condition is part of this oracle, not a reference-file edit.
 */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include "openmx_common.h"
#include "mpi.h"
#include <omp.h>

void *oracle_malloc(size_t size)
{
    void *pointer = malloc(size);
    if (pointer != NULL) memset(pointer, 0, size);
    return pointer;
}

static double read_double(void)
{
    uint64_t encoded;
    double number;
    if (scanf("%" SCNx64, &encoded) != 1) exit(2);
    memcpy(&number, &encoded, sizeof(number));
    return number;
}

static double sentinel(uint64_t seed, size_t index)
{
    uint64_t encoded = seed + UINT64_C(17) * index;
    double number;
    memcpy(&number, &encoded, sizeof(number));
    return number;
}

static void emit(double value)
{
    uint64_t encoded;
    memcpy(&encoded, &value, sizeof(encoded));
    printf(" %016" PRIx64, encoded);
}

int main(int argc, char **argv)
{
    _Static_assert(sizeof(double) == sizeof(uint64_t), "64-bit double required");
    _Static_assert(sizeof(int) == 4, "32-bit C int required");
    MPI_Init(&argc, &argv);
    mpi_comm_level1 = MPI_COMM_WORLD;
    int ranks, rank;
    MPI_Comm_size(mpi_comm_level1, &ranks);
    MPI_Comm_rank(mpi_comm_level1, &rank);
    if (argc != 2 || ranks != 1) return 2;
    omp_set_dynamic(0);
    omp_set_num_threads(1);
    snprintf(filepath, sizeof(filepath), "%s/", argv[1]);
    strcpy(filename, "fourier");
    strcpy(restart_filename, "fourier");
    char directory[YOUSO10];
    snprintf(directory, sizeof(directory), "%s/fourier_rst", argv[1]);
    mkdir(directory, 0700);
    level_stdout = 0;
    MYID_MPI_COMM_WORLD = rank;
    SpeciesNum = MSpeciesNum = Num_Procs2 = 1;
    int species_zero = 0;
    Species_Top = Species_End = &species_zero;
    Scf_RestartFromFile = 0;

    int operation, intervals, nk, storage, shape, dependency, mesh;
    uint64_t seed;
    while (scanf("%d %d %d %d %d %d %d", &operation, &intervals, &nk,
                 &storage, &shape, &dependency, &mesh) == 7) {
        if (operation < 0 || operation > 1 || intervals < 1 || nk < 0 || storage < nk
            || mesh < 6 || shape < 0 || (operation == 0 && shape > 29)
            || dependency < 0 || dependency > 1) return 2;
        PAO_Nkmax = read_double();
        double cutoff = read_double();
        if (scanf("%" SCNx64, &seed) != 1) return 2;
        OneD_Grid = intervals;
        Ngrid_NormK = nk;
        List_YOUSO[15] = storage;
        List_YOUSO[25] = shape;
        Spe_Atom_Cut1 = &cutoff;
        NormK = malloc(sizeof(double) * (size_t)(nk + 1));
        size_t output_count = (size_t)(nk + 1), counter = 0;
        for (int k = 0; k <= nk; ++k) NormK[k] = sentinel(seed, counter++);
        int groups = operation == 0 ? shape + 1 : shape;
        int *metadata = malloc(sizeof(int) * (size_t)(groups + 1));
        for (int i = 0; i < groups; ++i)
            if (scanf("%d", &metadata[i]) != 1 || metadata[i] < 0) return 2;
        double *radii = malloc(sizeof(double) * (size_t)(mesh + 1));
        for (int i = 0; i < mesh; ++i) radii[i] = read_double();
        radii[mesh] = 123.0;
        double *species_radii[1] = {radii};
        int sizes[1] = {mesh};
        Spe_PAO_RV = Spe_VPS_RV = species_radii;
        Spe_Num_Mesh_PAO = Spe_Num_Mesh_VPS = sizes;

        if (operation == 0) {
            Spe_MaxL_Basis = &shape;
            int *species_counts[1] = {metadata};
            Spe_Num_Basis = species_counts;
            double ***basis = malloc(sizeof(double **) * (size_t)groups);
            double ***output = malloc(sizeof(double **) * (size_t)groups);
            for (int l = 0; l < groups; ++l) {
                basis[l] = malloc(sizeof(double *) * (size_t)metadata[l]);
                output[l] = malloc(sizeof(double *) * (size_t)metadata[l]);
                for (int mul = 0; mul < metadata[l]; ++mul) {
                    basis[l][mul] = malloc(sizeof(double) * (size_t)(mesh + 1));
                    output[l][mul] = malloc(sizeof(double) * (size_t)storage);
                    for (int i = 0; i < mesh; ++i) basis[l][mul][i] = read_double();
                    basis[l][mul][mesh] = 456.0;
                    for (int k = 0; k < storage; ++k) output[l][mul][k] = sentinel(seed, counter++);
                    output_count += (size_t)storage;
                }
            }
            double ***species_basis[1] = {basis};
            double ***species_output[1] = {output};
            Spe_PAO_RWF = species_basis;
            Spe_RF_Bessel = species_output;
            FT_PAO();
            printf("%zu", output_count);
            for (int k = 0; k <= nk; ++k) emit(NormK[k]);
            for (int l = 0; l < groups; ++l) {
                for (int mul = 0; mul < metadata[l]; ++mul) {
                    for (int k = 0; k < storage; ++k) emit(output[l][mul][k]);
                    free(basis[l][mul]); free(output[l][mul]);
                }
                free(basis[l]); free(output[l]);
            }
            free(basis); free(output);
        } else {
            int *angular = malloc(sizeof(int) * (size_t)(shape + 1));
            angular[0] = -99;
            for (int l = 0; l < shape; ++l) angular[l + 1] = metadata[l];
            int *species_angular[1] = {angular};
            Spe_VPS_List = species_angular;
            Spe_Num_RVPS = &shape;
            VPS_j_dependency = &dependency;
            double **basis[2], **output[2];
            for (int so = 0; so < 2; ++so) {
                basis[so] = malloc(sizeof(double *) * (size_t)shape);
                output[so] = malloc(sizeof(double *) * (size_t)(shape + 1));
                for (int l = 0; l < shape; ++l) {
                    basis[so][l] = malloc(sizeof(double) * (size_t)(mesh + 1));
                    for (int i = 0; i < mesh; ++i) basis[so][l][i] = read_double();
                    basis[so][l][mesh] = 456.0;
                }
                for (int l = 0; l <= shape; ++l) {
                    output[so][l] = malloc(sizeof(double) * (size_t)storage);
                    for (int k = 0; k < storage; ++k) output[so][l][k] = sentinel(seed, counter++);
                    output_count += (size_t)storage;
                }
            }
            double **species_basis0[1] = {basis[0]}, **species_basis1[1] = {basis[1]};
            double ***spin_basis[2] = {species_basis0, species_basis1};
            double **species_output0[1] = {output[0]}, **species_output1[1] = {output[1]};
            double ***spin_output[2] = {species_output0, species_output1};
            Spe_VNL = spin_basis;
            Spe_NLRF_Bessel = spin_output;
            FT_NLP();
            printf("%zu", output_count);
            for (int k = 0; k <= nk; ++k) emit(NormK[k]);
            for (int so = 0; so < 2; ++so) {
                for (int l = 0; l <= shape; ++l) {
                    for (int k = 0; k < storage; ++k) emit(output[so][l][k]);
                    free(output[so][l]);
                }
                for (int l = 0; l < shape; ++l) free(basis[so][l]);
                free(output[so]); free(basis[so]);
            }
            free(angular);
        }
        printf("\n");
        free(radii); free(metadata); free(NormK);
    }
    MPI_Finalize();
    return 0;
}
