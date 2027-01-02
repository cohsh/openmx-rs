# Build and verification

Use the [pinned Port2Rust environment](README.md#port2rust-development-dependency) for the Python porting and verification tools.

## Platform

Use Linux on x86-64 and a stable Rust toolchain supporting edition 2024. The main executable needs Open MPI including the Fortran 2008 bindings, FFTW3, ScaLAPACK with BLACS, LAPACK, BLAS, the GNU Fortran and OpenMP runtimes, and libm. Install compatible development packages for the same MPI implementation. A separate Python embedding target requires the Python 3.12 development library.

The shared [link settings](runtime/Port_link.rs) query `mpicc --showme:link`. Set `MPICC` to a single executable name if necessary. Set `OPENMX_SOURCE_LIB_DIRS` to additional library directories separated by colons. `OPENMX_SOURCE_NUMERICAL_LIBS` replaces the list of numerical libraries with comma-separated linker names. The default ScaLAPACK list is `scalapack-openmpi,lapack,blas`. The compiler wrapper and libraries must come from a trusted installation.

### Distributed matrix products with Open MPI

Use ScaLAPACK and BLACS built with the same Open MPI as the program. For example, with a reference ScaLAPACK library named `libscalapack-openmpi.so` and sequential oneMKL for local LAPACK and BLAS, set

```sh
export OPENMX_SOURCE_NUMERICAL_LIBS=scalapack-openmpi,mkl_gf_lp64,mkl_sequential,mkl_core
```

Use the same libraries in the same order for the OpenMX comparison build. Check the resolved libraries of both executables with `ldd`. A three-rank cluster calculation with the oneMKL 2024.1 combination `mkl_scalapack_lp64,mkl_blacs_openmpi_lp64` faulted in `MPI_Comm_size` during `pdgemm`. A single-rank run did not exercise the failing communication path.

The multi-rank regression used reference ScaLAPACK 2.2.2 with Open MPI 4.1.8, sequential oneMKL 2024.1 for local operations and one thread per rank. At each of 3, 4 and 6 ranks, [whole-file comparisons](skills/openmx-rs-verify/SKILL.md#compare-every-written-file) of 26 reduced inputs gave 22 normal completions with identical outputs and three identical rejections of noncollinear stress calculations. These short runs do not establish convergence.

The remaining input used a spin-polarized eight-atom hydrogen chain with one localized natural orbital per atom and `scf.EigenvalueSolver Cluster-LNO`. The original faulted in `Calc_DM_Cluster_collinear_LNO` at each rank count. The Rust run finished normally. A separate C control skipped the second back transformation on non-owning ranks after advancing the packed index. Its outputs matched Rust byte for byte at all three rank counts. These control comparisons do not count as passes against the unmodified release.

## Build the main program

From the source root on the supported platform, run

```sh
cargo metadata --locked --offline --format-version 1 --no-deps
cargo build --locked --offline --release --features source-program --bin openmx
```

The executable is `target/release/openmx`. Other binaries have their own feature requirements in [TARGETS.md](TARGETS.md). Some names differ from the upstream script names to satisfy Cargo's target naming rules.

## Focused checks

Run `python3 -IB tools/regression.py check` to check Cargo metadata and run both commands below.

```sh
cargo test --locked --offline --test Port_link
cargo test --locked --offline --features source-program --test source_public -- --test-threads=1
```

These checks cover link configuration and selected public routines. Additional C and Fortran files in `tests/` are comparison drivers. Some require upstream sources, compile-time definitions, or external fixtures. They do not form a standalone regression suite. Probe-only examples may require a separate C driver at link time.

The [complex arithmetic regression](skills/openmx-rs-verify/SKILL.md#check-complex-arithmetic) compares C99 expressions with the same expressions lowered to calls to Rust helpers. At revision `b548bea`, the driver found zero mismatches in 4,194,304 input combinations, each with 42 complex and eight real results. The test used Clang 18.0.0 for the syntax trees, GCC 8.5.0 for both C variants and Rust 1.98.1 for the helpers. It covers the fixture and its arithmetic rules only.

The x87 fixture `tests/Port_binary80.txt` is included for the Rust unit tests. Its C producer and invocation are in `tests/Port_binary80.c`. The optional `PORT_DIIS_PROGRAM` configuration of the C comparison driver requires a generated `Port_diis_allocation_plan.h` for a particular set of cases. That configuration is outside the checks above and its case generator is not included.

The optional `liberi` feature of `runtime/source` expects external bindings at `PORT_LIBERI_BINDINGS` and matching libraries. No bindings or libraries are included. The main program's default feature selection leaves this option disabled. Avoid enabling every feature at once. Some features exist for individual test configurations.

## Running

Obtain inputs, basis sets and pseudopotentials independently under the applicable terms. Set the input paths for the installation and use a fresh working directory. Start with a single MPI process and one OpenMP thread. Some translated regions require one worker. Only use a trusted input and a dedicated working directory since utilities can modify files.

Record the exact input and data checksums, reference release, compiler and library versions, process and thread counts, and convergence settings when comparing results. Check that both calculations converged before comparing energies, forces and other observables.

### Comparing full calculations

Use the [single-allocation workflow](skills/openmx-rs-verify/SKILL.md#build-and-compare-in-one-allocation) to build and compare several inputs with `python3 -IB tools/regression.py cycle`. A fresh run can build both programs concurrently. Subsequent development runs can reuse an explicitly selected OpenMX reference and a dedicated Cargo target directory. Keep the original toolchain and input data fixed when reusing results.

The [verification guide](skills/openmx-rs-verify/SKILL.md) describes the paired build and batch commands. The build uses the upstream CPU makefile in a separate directory and links both binaries with the same input and SCF observers. Ordinary Cargo builds omit these observers. The comparison checks the input snapshot, SCF events and final quantities including energy components, atomic forces and stress. A successful run applies only to the inputs, configuration and observables exercised. Review the coverage of each affected unit separately.

### Release build reproducibility

At `fa92e54`, the ordinary Rust release executable (optimization level 3) and the upstream CPU executable (`-O3 -ffp-contract=off`) used the same numerical libraries and one MPI rank. Neither build included the comparison observers or coverage counters. Each input ran twice per program and thread setting. Both programs finished normally and reached SCF convergence at every step. The one-thread setting was reported by the programs. For four threads, the OpenMP runtime reported all four worker IDs in each program.

The comparison used absolute and relative tolerances of `1e-10` on printed values. It required equal iteration counts and compared SCF energies, changes, residuals, thresholds, total energy, cell vectors, trajectory rows and the stress components where available. The counts below give matching program pairs out of two attempts. Repeatability compares the two attempts within each program.

| Input | One thread | Four threads | Four-thread repeatability |
| --- | ---: | ---: | --- |
| Methane | 2/2 | 0/2 | Both varied |
| Diamond | 2/2 | 2/2 | Both matched |
| Displaced methane | 2/2 | 1/2 | Both matched within tolerance |
| Geometry optimization | 2/2 | 0/2 | Both varied |
| NVE | 2/2 | 0/2 | Both varied |
| Displaced diamond | 2/2 | 2/2 | Both matched |

Both programs reproduced their own printed results with one thread. With four threads, seven pairs failed the SCF history comparison and four of those differed in iteration count. The largest differences over common iterations were about `1.303e-5` Hartree for electronic energy and `6.7202e-5` for the residual. Printed positions, forces and stresses agreed. The maximum total energy difference was about `6.30e-11` Hartree. Agreement of final observables does not resolve the history differences. These checks cover the printed precision and short runs of up to three steps. The cause of the four-thread variation remains open.

### Cluster-LNO observations

The [SCF comparison](tools/compare_scf.py) checks the final Cluster-LNO record after the full-basis diagonalization. It enforces identical event sequences and global dimensions on all ranks. Only the host records the full spectrum and the three double-counting energy terms. A final event requires at least two iterations and a successful convergence record.

In two one-rank batches using ELPA1 and ELPA2 with absolute and relative tolerances of `1e-10`, 14 of 18 cases reached convergence and had zero maximum absolute difference. The original failed to converge in two CH cases and aborted in two expanded-basis chain cases. These are comparison diagnostics. The results do not establish whole-unit verification of the solver or its SCF callers.

### Methane regression

At revision `e6ff859`, the paired run compared the Rust port with OpenMX 4.0 CPU plus the 4.0.1 patch. It used the unmodified `work/Methane.dat` from the CPU archive below, the corresponding C and H basis sets and PBE19 pseudopotentials, the cluster solver, one MPI process and one OpenMP thread.

The upstream build used GCC and GNU Fortran 8.5.0. The port used Rust 1.98.1. Both used optimization level 0, Open MPI 4.1.8, FFTW 3.3.10 and sequential oneMKL 2024.1.

Both programs completed one step and converged in 13 SCF iterations with `scf.criterion` set to `1e-10` Hartree. With absolute and relative tolerances both set to `1e-10`, the maximum absolute difference across 1,312 observed values was zero. The input and SCF snapshots each matched byte for byte. This case covers a spin-unpolarized molecule. Optimized builds, parallel runs and other solvers require separate comparisons.

At `da15f2b` with Port2Rust 0.3.0, the same methane case again gave 13 iterations and zero maximum absolute difference across 1,312 values. Both snapshots matched between OpenMX and Rust. The input reader also produced identical observations across the two C originals and the four Rust configurations in the [reader check](skills/openmx-rs-verify/SKILL.md#check-the-shared-input-reader).

### Five CPU cases

At `4003ed2`, the [CPU suite](skills/openmx-rs-verify/SKILL.md#compare-five-cpu-cases) used Port2Rust 0.3.2 and the unoptimized single-rank, single-thread configuration above. The run reused the verified OpenMX executable and observations and built and ran the Rust executable again. Both the absolute and relative tolerances were `1e-10`. All five input and SCF snapshot pairs matched byte for byte.

| Input | Calculation | SCF iterations | Observed values | Maximum absolute difference |
| --- | --- | ---: | ---: | ---: |
| Methane | Cluster | 13 | 1,312 | 0 |
| Diamond | Band, 7 × 7 × 7 grid | 12 | 540,653 | 0 |
| Methane with DFT-D3 | ZERO damping | 13 | 1,312 | 0 |
| Methane with DFT-D3 | BJ damping | 13 | 1,312 | 0 |
| Methyl radical | Spin-polarized cluster | 16 | 2,219 | 0 |

For diamond, a separate byte comparison also matched the band energies, both density-of-states files and all three Fermi-surface files. The SCF observer does not record individual band eigenvalues. These results apply to the inputs above and do not establish whole-unit coverage of either solver.

### DFT-D3 initialization

The [source comparison](skills/openmx-rs-verify/SKILL.md#check-common-functions-and-dft-d3-tables) on 2026-12-30 used the patched CPU release on x86-64 with GCC 8.5.0, Rust 1.98.1, optimization level 0 and one Open MPI rank. Both functions in `DFTD3vdW_init.c` matched their Rust counterparts in name, argument names and order. The C and Rust observation streams matched byte for byte.

For atomic numbers 1 through 94, the observer checked all 8,836 ordered element pairs and 64,516 pairs of reference coordination environments per initialization. It repeated the check in reverse species order, exercised all eight periodicity masks and compared verbose output for repeated species. Invalid atomic numbers -1 and 95 produced the same diagnostic and exit status. The original does not define the parameter data for atomic number zero. The test excludes it.

A separate instrumented C run reached all 296 executable lines reported by GCC. The inventory counts the entire 33,761-line source, including its parameter tables. The [CPU suite](skills/openmx-rs-verify/SKILL.md#compare-five-cpu-cases) exercised both ZERO and BJ damping in SCF calculations. Both gave nonzero dispersion corrections and matched OpenMX over 13 iterations each.

### Common functions

The [source comparison](skills/openmx-rs-verify/SKILL.md#check-common-functions-and-dft-d3-tables) on 2026-12-30 used the same unoptimized x86-64 CPU configuration for `openmx_common.c`. The Port2Rust 0.3.1 run checked 49 function names and 133 parameter positions, including spelling. The 7,242-line observer streams matched byte for byte. The comparison includes all 3,822 rows in the three Lebedev grids, complex arithmetic, harmonics, grid and string operations, matrix inversion, occupations, five exit paths and one-rank BLACS descriptors.

A separate instrumented C run reached all 49 functions and 15,844 of 15,847 executable lines. With binary64 arithmetic the Legendre threshold `1.0 - 1e-24` rounds to one. The two process-grid adjustment lines need multiple ranks. On another reached line the assignment behind `if(nblk_m<1)` never ran, because the block size starts at 128 and is halved only while it exceeds one. The comparison does not cover distributed grids. Singular arithmetic diagnostics apply only to this floating-point environment.

The public `FermiFunc` entry accepts full arrays. The 48 occupation cases include matches beyond the first slot and multiple matches. Six band and cluster units pass addresses of individual scalars. Their 25 calls use the bounded Rust entry described in [the change record](CHANGES.md). Reads beyond a scalar in the original have no defined result to reproduce.

Two consecutive generations of the six callers produced identical files in the test environment. The checked-in callers apply the same binding rule directly to the previous source layout. A fresh translation differs from that layout in formatting, generated scope numbers and two internal control-flow labels in `Band_DFT_Dosout`. Both builds passed the five CPU cases. The Port2Rust 0.3.2 run on the checked-in layout reproduced all individual SCF records and source probe digests. The linker reported alignment warnings for common symbols shared by the C observers and Rust. Other toolchains and optimization levels require separate checks.

### Local ELPA comparison

At `da15f2b`, the [local ELPA check](skills/openmx-rs-verify/SKILL.md#check-local-elpa-routines) compared the bundled ELPA 2018.05.001 sources in the patched CPU release with the Rust library. The x86-64 build used GCC and GNU Fortran 8.5.0 with `-O0 -ffp-contract=off`, Rust 1.98.1 at optimization level 0 and the GNU Fortran ABI.

- `map_global_to_local.F90` returned identical ownership flags and both local indices for 65,016 calls across 108 grid cases. These include nonowners and block sizes 1, 2, 3 and 16.
- `real.F90` and `complex.F90` selected the double-precision kernels with `USE_ASSUMED_SIZE`. The 312 Householder cases covered `nb` values 2, 3, 5 and 8, row counts from 0 through 24 and direct calls to the fixed complex kernels for 4, 8 and 12 rows. Every element of the output arrays, including padding, matched in hexadecimal notation.

The full streams matched byte for byte on both a clean build and a repeat using the same Cargo target. These three units account for 210 upstream lines. The included templates retain their partial status. This check does not cover other precision settings or distributed execution.

On 2027-01-02 the extended observer compared four additional ELPA units using GCC and GNU Fortran 11.2.0 and Rust 1.98.1 on Linux x86-64. Both 743-line streams matched byte for byte. The test of `aligned_mem.F90` checked the allocation arguments and release pointer, including a zero-byte request, two invalid alignments and an injected allocation failure. The failure path stops before attempting the large allocation.

The check compiled the original declarations of `mod_precision.F90`, `fortran_constants.F90` and `precision_kinds.F90`. Each of the four real and complex precision profiles compared all 13 common kinds and 60 constants in declaration order, the selected kinds, storage size and the bit patterns of zero, one and minus one. Single-precision arithmetic kernels and MPI communication are outside this declaration check.

### ELPA1 real and complex modules

The CPU build of ELPA 2018 selects double precision. A GNU Fortran caller compiled against the original modules resolved all six generic interfaces to their expected specific procedures. Both links used the same caller. The Rust test entries used the corresponding module aliases. Each pair of executables also called both real tridiagonal solvers. The symbol checks and original function counters identified all eight public specific procedures in each normal batch.

Twelve comparisons matched on four and six MPI ranks with one OpenMP worker. The vector tests used real and complex inputs, changed reduction roots, empty ranges, partial blocks and guards around the arrays. The tridiagonal tests used orders eight and twelve with zero couplings between processor columns. The comparisons required matching spectra on every rank and matching local eigenvector buffers. Both recursive merge instances ran. The enclosing job reported a nonzero exit after the individual batches wrote their complete comparison and symbol records. Only the independently checked normal batches are used here. These results cover the module definitions and selections in `elpa1_compute_real.F90` and `elpa1_compute_complex.F90`. The separate inventory entries for the included templates retain their own comparison requirements.

### Natural bond orbitals in the cluster solver

The CPU comparison of `NBO_Cluster.c` used one OpenMP worker per rank. Seven one-rank calculations covered methane and spin-polarized methyl with and without orbital files, water in two atom orders and carbon monoxide. Both programs completed the analysis. Input observations and SCF histories matched at absolute and relative tolerances of `1e-10`. The maximum absolute difference was zero over 169,776 values. Output through the start of the timing report matched byte for byte. The 37 hybrid, bonding and antibonding orbital cube files also matched. Earlier CO inputs requested orbital optimization with an incompatible basis and were rejected. The completed cases used the uncontracted basis with optimization off.

Direct comparisons checked the eigenvalue rejections, an empty Rydberg partition and the boundary before a zero-dimensional eigensolver call. For the sixth rejection only, a control supplied a positive scalar of `2^-48` to the final overlap solve after observing the unmodified scalar. Both solvers returned that eigenvalue and both callers stopped at the original threshold. This tests the diagnostic response. It does not show that a physical input produces that condition.

A three-rank comparison reversed the communicator order and checked the gathered orbital blocks through a returning natural atomic orbital analysis. The original reduction at line 163 assigns the receive count only at the root. The allocations at 193–195 use it on every rank. The returning control supplied the allocation extent on the other ranks and initialized only the unused eigensolver border around the active matrix. An earlier observation stopped before the undefined allocation. Its invalid branch counts were excluded. These comparisons do not establish the safety of unmodified multi-rank execution or of copying unassigned eigensolver padding.

GCC 11.2.0 recorded the one function, 2,462 of 3,016 executable lines and 1,765 of 2,286 branch outcomes. All 554 unexecuted lines and the partial lines 1597, 2930, 2967, 3023, 3545 and 4870 are gated by the local `outputlev` fixed at zero. Of the 521 remaining outcomes, 507 belong to disabled output or its guards, 11 repeat the host test within the host path, and two require a nonzero verbosity at 5934 and 6027. The spin loop and the preceding up-spin test determine the last outcome at 372. All remain in the counts.

### Distributed Wannier population analysis

The direct `Population_Analysis_Wannier2.c` comparison on 2027-01-02 used one and three MPI ranks and one worker per rank. The serial case included two occupied shells and a spectator function. A seven-site test compared one and two spin channels in opposite rank orders, including peers with no messages. Only a locally supported target was occupied in that test. The checks compared the copied overlap and density blocks on their owners and receivers, the local overlap-density products, all 1,999 optimization steps, occupations, similarities, overlap rows and normal returns. Five separate invalid inputs matched the diagnostics, MPI finalization and exit status.

The declarations matched four functions and 21 argument positions. GCC 11.2.0 recorded all four functions, 932 of 936 executable lines with no partial lines and 581 of 582 branch outcomes. The first basis check at line 241 exits for an insufficient number of channels. Neither count changes before the same check at 275. The four unreachable error lines and one outcome remain in the totals.

### Wannier population analysis

The direct `Population_Analysis_Wannier.c` comparisons on 2027-01-02 used one and three MPI ranks with one OpenMP worker per rank. The three-rank case split two sites between two owners and left one rank empty. Serial inputs included a seven-site ring with missing reverse blocks, empty occupation lists, both spellings of the occupation keyword, malformed records and an insufficient basis. Five analyses completed all 1,999 updates. Five other inputs took the expected error exits. The complete streams, files and exit states agreed byte for byte. A fixed iteration count does not establish convergence.

The declaration check matched four functions and 16 argument positions. GCC 11.2.0 recorded all four functions, 614 of 620 executable lines with no partial lines, and 391 of 394 branch outcomes. The first basis check at 205 rejects the same insufficient channel counts before 239. The loop beginning at 1212 keeps the orbital index strictly below the number of targets at 1225 and 1232. The six unreachable lines and three outcomes remain in the totals.

### Optical response

On 2027-01-02 the direct CPU comparisons of `Calc_optical.c` used one and two MPI ranks and one OpenMP worker per rank. The two-rank tests split nine state pairs into five and four, covered near-degenerate levels and compared the local and reduced tensors. The one-rank tests covered the collinear gradient calculation, the noncollinear response and the exponent limit. The three comparisons matched the streams, six snapshots and 44 optical output files byte for byte. They exercised both optical approaches and spin codes 0, 1 and 3. The checks apply to the supplied states and matrix elements.

The declarations matched nine functions and 27 argument positions. GCC 11.2.0 recorded all nine functions, 884 of 886 executable lines and 362 of 380 branch outcomes. The partial line at 56 tests atom zero in a loop starting at one. Equal indices give identical finite occupations, so the skip at 724 excludes the diagonal case at 895–897. The remaining outcomes require a spin or optical approach outside the choices above, or a fifth channel in a four-channel loop. These items remain in the totals.

### ELPA simple Householder transformations

On 2027-01-02 the original `simple_template_real.F90` and the four Rust entries matched for real and complex data in single and double precision. The direct comparisons used GNU Fortran 11.2.0 and Rust 1.98.1 on one CPU worker. Each entry ran nine shapes with block lengths from 2 to 64, including zero active rows and padded leading dimensions. All 17,460 scalar components of the output arrays, including padding, matched in hexadecimal output. The reflector arrays remained unchanged. The bundled CPU makefile does not dispatch a solver to this template.

### ELPA2 complex module

On 2027-01-02 the double-complex CPU instantiation of `elpa2_compute_complex.F90` matched the original on one MPI rank with one OpenMP worker. The [ELPA driver](tests/Port_elpa_units.c) checked 14 cases for reduction to band form, tridiagonalization and both eigenvector transformations. The comparisons required matching status, streams, matrix dimensions and values, including rejected block sizes. The original function counters identified all four public procedures and the private Hermitian reduction. The linker warned about alignment of common symbols for cell geometry outside the tested module. This result covers the module and its template selections. The included templates have their own entries and coverage requirements.

### ELPA Householder routines and solver checks

On 2027-01-02 the single-rank comparison used GNU Fortran 11.2.0, Rust 1.98.1, Open MPI 4.1.8 and one thread. Both links used the same [ELPA driver](tests/Port_elpa_units.c) with cases selected before compilation. The counted original used the CPU makefile objects. Both programs matched on 127 cases with 1,236 checked records, including expected stops, and on three additional leading-dimension errors. The comparison required identical exit status, output streams and files. An earlier check had omitted the ends of two CUDA utility diagnostics from its expected text. The repeated comparison checked the complete messages, including the action after the operation name.

The double-complex template reached all eight original functions, 464 executable lines and 42 branch outcomes. Direct cases tested single and paired reflectors, the fixed-width kernels, padding, and row counts from 0 through 64. For both complex dispatchers, leading dimension 27 produced the original STOP message before matrix work. The inventory covers the double-precision CPU instantiation.

The two modules that include `compute_hh_trafo.F90` select the real and complex double-precision OpenMP entries. The driver called both entries directly. It compared initialized matrix slices, the empty last stripe, odd and even column counts, operation counts and defined timing updates across 215 selector and shape combinations. GCC attributed 28 executable lines to the include and recorded no separate function counters there. All 28 lines ran. The input selectors covered 0 through 24 for real and 0 through 14 for complex data. The second logical worker used a separate initialized slice. Only the complex GENERIC, BGP and BGQ cases used worker one for active operations, since other paths can read an uninitialized start time. No agreement is claimed for an undefined timer, actual parallel scheduling or GPU execution.

Thirteen additional single-rank comparisons checked the 2018 helpers. The column tests used 19 logical row calls with whole, partial, singleton and empty ranges. Two secular equations exercised the other shift. Together with the earlier cases the double-precision tools template reached all five functions, 83 executable lines and 46 branch outcomes.

For `elpa_utilities.F90`, the local index test compared 264 combinations with the 2018 module entry. Three least-common-multiple tests covered immediate exit, delayed exit and normal loop exhaustion. The original and Rust output and error unit numbers were 6 and 0. The comparisons reached all six functions and 34 executable lines, with 23 of 26 branch outcomes. The three missing edges on line 145 are the negative-step path of the compiler's Fortran loop and both bounds-test exits on that path. The increment is a positive communicator size in the CPU callers. The coverage record retains all three edges.

The other ELPA comparisons exercised the one- and two-stage drivers, tridiagonal solves, merging, band reductions, back transformations and allocation diagnostics. Their incomplete coverage remains outside the verified count. The linker reported differing common-symbol alignments between the C driver and Rust.

### Force and stress consistency commands

The two CPU commands shared a pair of program builds for 12 comparisons on one rank with one worker and flag zero. Each command ran the reduced hydrogen example directly and with an explicit starter. The checks required both process exits, the input snapshot, the ordered final records for nine force or nineteen stress steps and the appended analytic, finite-difference and difference values. Separate cases blocked result creation, either listing or the final append. The failed appends produced a diagnostic and returned zero. These cases test command behavior, without inferring convergence from a short run.

Four direct controls covered the five-argument calls outside the command dispatcher and the two-rank ownership decisions in both communicator orders. The latter supplied finite energy samples at the truncation and DFT boundaries and checked perturbations, transfers and the single writer. They do not establish a distributed production force calculation. The comparisons matched exit status, streams and files. Each unit matched two function declarations and three argument positions. With GCC 11.2.0, the observed paths reached all 163 executable lines and 46 branch outcomes in `Force_test.c` and all 220 lines and 118 of 120 outcomes in `Stress_test.c`. The two false outcomes at 336 and 394 remain in the denominator. Both chains have already handled values 0 through 7 and the loop stops before 9.

### Atomic forces

The CPU comparison of `Force.c` used one worker per rank. The 37 contributing groups contained 60 matched cases on one, two, three or five MPI ranks. They compared exit status, streams and written files. Returning calls checked the three components on each owned atom. Other cases observed intermediate sums, derivative matrices, real and imaginary density planes, or transfers of overlap and projector data. Prefix observations and expected exits establish no final force. Some direct controls use switch combinations that the input reader rejects.

A five-site comparison removed one reciprocal neighbor pair before constructing the density and overlap tables. Both programs skipped the absent terms in the kinetic, Hubbard, neutral potential and core-hole calculations. Separate comparisons checked exchanged projectors, reversed rank order, a wall force on a non-host atom and the effect of disabling the nonlocal force. The collinear Hubbard controls kept the imaginary density allocated through the call at line 2019. The original can pass an unassigned pointer there when no imaginary storage was allocated. A matching result on that path cannot establish a defined reference value.

The definitions matched 14 functions and 114 parameter positions. GCC 11.2.0 recorded all 29 functions including parallel regions, 6,368 of 6,378 executable lines and 3,131 of 3,218 branch outcomes in the direct groups. Replays of the [SCF](#cpu-stress-tensor) and [trajectory comparisons](#geometry-optimization-and-dynamics) reached eight more outcomes involving repeated calls, rank and verbosity tests and the imaginary density guard. The remaining 79 outcomes concern earlier decisions, selector ranges, filtered pair lists, radial bounds and the requirements for initialized orbital and projector data. The counts retain all outcomes.

Lines 1292 and 2338 were partial. Line 1271 already takes spin one before the repeated test at 1292, leaving 1293–1295 unreachable. The fixed mesh index of four precludes 2379–2380 and the radius floor precludes 3373–3375 for finite coordinates. Lines 2339–2340 require a populated shell beyond the radial mesh. The original would then use unset derivatives at 2646–2653. The comparison makes no claim for that continuation, concurrent writes by several workers or optimized execution.

### CPU stress tensor

The comparison of `Stress.c` on 2027-01-02 used one OpenMP worker and one, two or three MPI ranks. The direct test groups comprised 59 paired cases for stress and related force operations. They compared exit status, streams and files, including the intermediate tensor reductions. Returning calls checked all nine components, the pressure correction along selected axes, and release of the real and imaginary density blocks. Component checks covered the fine integration grid, local and exchanged orbitals, neutral and nonlocal projectors, the distributed density FFT and the dual Hubbard term. Noncollinear states supplied directly to these routines do not imply support for noncollinear stress in an input file.

The definitions matched 15 functions and 68 parameter positions. The original and Rust both use `MPI_FLOAT` for `MPI_Type_DS_VNA`. GCC 11.2.0 recorded all 38 functions including parallel regions and 4,103 of 4,109 executable lines. The test for `SpinP_switch == 1` at line 1666 precedes the repeated test at 1714, leaving that line partial and 1715–1717 unreachable. The radius floor at 2913 precludes 2922–2924 for finite inputs. The direct groups reached 2,100 of 2,166 branch outcomes. Ten separate one-rank comparisons with GCC 12.2.1 and the same counter inventory added four small-radius outcomes. All counts retain the original denominator.

Of the remaining 62 outcomes, 49 are fixed by earlier conditions, loop bounds, selector ranges or the requirements for initialized projector and contraction tables. Twelve concern output on non-host ranks. One is the fall-through at 2116 when the imaginary density was never allocated. In this case the original passes an unassigned pointer at 2008. The comparison stops before that call on affected paths and checks the nonlocal operation independently with initialized arguments. Only returning calls with defined storage establish final tensor agreement. Rejections and observations stopped inside a routine establish no final result.

At `fa92e54`, the separate [SCF comparison](tools/compare_scf.py) ran displaced methane with dispersion, the same case with real-space neutral potentials, spin-polarized methyl and methane with dual Hubbard projectors on two and four ranks. Both programs used optimization level zero and one worker per rank. The four inputs converged in 15, 15, 16 and 14 iterations respectively at both rank counts. All 17,416 recorded values matched with zero maximum absolute difference at absolute and relative tolerances of `1e-10`. The original replays reached the twelve non-host outcomes. Agreement of these runs cannot validate an unassigned C argument. An earlier Hubbard input missing the per-atom flags was rejected by both programs and is excluded from the convergence results. These checks do not establish reproducibility with more threads or optimized builds.

### Geometry optimization and dynamics

A displaced methane molecule was compared using the same instrumented OpenMX and Rust binaries as the [stress checks](#cpu-stress-tensor), with one OpenMP worker per rank and optimization level zero. Each step reached SCF convergence. The absolute and relative tolerances were `1e-10`. The maximum absolute difference was zero over 58,143 observed values. An instrumented replay of the original reproduced the observations.

| Method | MPI ranks | Steps | SCF iterations | SCF values | Geometry observer values |
| --- | ---: | ---: | ---: | ---: | ---: |
| `Opt` | 1 | 16 | 150 | 15,830 | 609 |
| `NVE` | 2 | 4 | 49 | 5,882 | — |
| `NVT_VS` | 2 | 4 | 50 | 5,988 | — |
| `NVT_NH` | 2 | 4 | 49 | 5,882 | — |
| `NVT_Langevin` | 2 | 4 | 50 | 5,988 | — |
| `NVT_VS2` | 2 | 4 | 50 | 5,988 | — |
| `NVT_VS4` | 2 | 4 | 48 | 5,776 | — |
| `EvsLC` | 2 | 4 | 52 | 6,200 | — |

The [geometry observer](tools/md_observer.py) checked 15 moves followed by convergence at step 16 of a possible 40. The final maximum force was approximately `8.2154e-5` Hartree/bohr against a threshold of `1e-4`. An earlier launch stopped during MPI initialization. The successful run used the same input and binaries in a single-process launch.

The other inputs used the displaced DFT-D3 case, explicit initial velocities and four steps. The [SCF observer](tools/compare_scf.py) compared electronic histories, positions, forces, stress and energies at the recorded steps. The lattice scan and short trajectories do not establish long-time stability, sampling statistics or agreement for every optimizer in `MD_pac.c`.

### DIIS and ADIIS density mixing

One-rank direct comparisons used the same original objects and Rust archive with one worker. DIIS also ran a four-worker comparison with 16 solves and 48 checked parallel regions. The tests exercised finite density histories, spin and constraint choices, residual weights and inverse work arrays. Independent binary64 boundary tests observed the original lowercase infinity and quiet NaN searches and the replacement weights. The exceptional inputs checked arithmetic flags, classifications and control flow. No nonfinite value was accepted by a numerical tolerance test. Spelling substitutions and altered reference solvers are excluded.

With GCC 11.2.0 and the C locale the matched records reached 394 of 394 executable lines and 403 of 408 branch outcomes for `DIIS_Mixing_DM.c`, and 444 of 444 lines and 390 of 396 outcomes for `ADIIS_Mixing_DM.c`. The declaration checks matched two functions and six parameter positions in each file. For each mixer, the two mixed-case searches cannot succeed after the lowercase searches fail with the observed native format. Three failed upper bounds are excluded by the preceding intervals at 473–477 and 604–608, respectively. The ADIIS loop at 397 holds `po` at zero and stops by iteration count. All eleven outcomes remain in the totals.

### Generating reference output

The CPU comparisons for `Maketest.c` used one OpenMP worker and Port2Rust 0.3.7. The single-rank driver at `d25cfda` exercised all eleven directory choices, failures at each of the two directory opens and a reduced methane example. The two-rank program ran a reduced hydrogen example alone and together with methane. Each comparison matched the exit status, output streams and files. The copied output of each calculation matched the file in its working directory. These short runs check command behavior and file contents. They do not establish SCF convergence.

With GCC 8.5.0 and Open MPI 4.1.1, the single-rank comparisons reached the function, all 97 executable lines and 42 of 50 branch outcomes. The two-rank runs with GCC 11.2.0 and Open MPI 4.1.8 exercised the nonhost paths at lines 56, 115, 173, 183, 195, 209 and 213. The remaining outcome at line 108 would require a mode outside the eleven dispatched by `openmx.c` and leave the original directory pointer unset. It remains in the count. The directory failures were tested only on one rank. The declaration check matched the function name and all three parameter positions.

### Density mixing

Four paired one-rank tests made 34 dispatcher calls with one OpenMP worker. The original objects and the Rust static library were unchanged across the two batches. The checks covered the first iteration, restart and later steps, real and imaginary density histories, reciprocal-space mixing, the transitions to Pulay iterations and an unsupported selector. The inputs included prepared internal states outside the SCF input grammar. The original and Rust agreed on the complete streams, including updated weights, residuals, saved densities, the 18-point reciprocal grid and the terminal diagnostic.

With GCC 11.2.0 and Open MPI 4.1.8, the matched cases reached all 62 executable lines and 70 branch outcomes of `Mixing_DM.c` and all 110 executable lines and 98 outcomes of `Simple_Mixing_DM.c`. The dispatcher checks do not establish whole-unit agreement for the solvers it calls.

### Distributed grid and energy files

On 2027-01-02 the CPU transport input comparison covered both returns from `TRAN_Input_std.c` with one MPI rank and ten rejections with two ranks. All runs used one OpenMP worker per rank. The returning case checked the early exit for a different solver, then read two complete noncollinear leads and compared the bias updates, gate voltages, integration nodes, weights, methods and output files. The two-rank cases checked incompatible lead vectors and spins, invalid grids and invalid energy steps. Both ranks read the full lead records before each expected rejection. The exit status, streams and files matched byte for byte. The GCC 11.2.0 records reached the single function, all 156 executable lines and all 70 branch outcomes. The declaration check covered eight argument positions. An earlier launch failed during MPI initialization and contributed no evidence. These checks do not establish agreement for the transmission calculation.

On 2027-01-02 two MPI ranks with one worker each compared the five routines in `Poisson.c` in both communicator orders. Direct grids of size 1 × 2 × 3 and 2 × 3 × 1 exercised the distributed FFTs and all twelve density selectors. The singleton axis keeps the reciprocal divisor nonzero before the original zero-index test. The comparison checked both complex components, the Hartree grid and the saved periodic potential with and without a spherical cutoff. The two implementations produced identical bytes. A separate single-rank run matched the diagnostic, MPI finalization and exit for density selector 12.

The GCC 11.2.0 records reached all 456 executable lines and 241 of 243 branch outcomes. The declarations matched all 19 argument positions. The two remaining outcomes stay in the totals. At 955 a negative density selector would leave the transform input unset, and selectors above 11 stop before the switch. At 1111 the callers supply only real or complex output modes 0 and 1. These are direct grid checks and do not establish SCF convergence.

On 2027-01-02 the two-rank comparison of `TRAN_Set_Electrode_Grid.c` used each Cartesian transport axis and both collinear and noncollinear leads. The density planes, atomic densities, interpolated charge and complex Hartree boundary rows matched byte for byte. Direct interpolation tests used nonuniform knots, both endpoints and the outer intervals. Two single-rank calls matched the diagnostics and exits for coordinates outside the knot range.

The declarations matched both functions and 14 argument positions. GCC 11.2.0 recorded 276 of 284 executable lines with no partial lines and 170 of 174 branch outcomes. In the tested cells the orbital cutoff excludes the opposite image before 349. At 491 at least one lattice vector component must have magnitude above one to assign the axis. For at least three strictly increasing knots, the in-range search produces an upper index from 1 through N−1. The lower clamp raises 1 to 2. This excludes the upper clamp at 710 and the first stencil at 718–726. All eight lines and four branch outcomes remain in the totals.

The direct `Hamiltonian_Cluster_SO.c` comparison used six MPI ranks, five atoms and eight orbitals. The ranks gathered the real and imaginary rows in separate passes, including a rank with no local atoms. With one OpenMP worker per rank, the original and Rust streams matched byte for byte in both communicator orders, including the orbital offsets and every complex matrix row on each rank. The GCC 11.2.0 record reached the one function, all 90 executable lines and all 52 branch outcomes. The declaration check matched four argument positions.

A separate one-rank, one-worker comparison called `Contract_iHNL` twice with a unit contraction coefficient, one orbital and three imaginary components. The second call reversed all three signs. Both calls returned, preserved the unused slot and produced the expected values byte for byte. GCC 11.2.0 recorded the function, all 21 executable lines and all 18 branch outcomes. The declaration check covered both arguments. The driver supplied the contraction state directly and stopped after checking deallocation. This comparison applies to `Contract_iHNL.c` alone. The input reader rejects orbital contraction with noncollinear spin.

The transport restart comparison used one and two MPI ranks and one OpenMP worker per rank. A single rank wrote and read back a 9,040-byte noncollinear lead. Its bytes matched the lead from the two-rank input tests. The checks covered both sides, mixed-case keywords, an unsupported position, an unknown mode and a missing file. They compared exit status, streams and files and checked the orbital blocks and both grids on readback. The two declarations in `TRAN_RestartFile.c` matched all seven argument positions.

The GCC 11.2.0 records reached both functions, 208 of 222 executable lines with no partial lines, and 95 of 104 branch outcomes. The remaining 14 lines and nine outcomes are unreachable in the CPU source and remain in the counts. The four atom loops start at one and increment, so the zero-index arms at 305, 318, 371, 384, 411, 424, 453 and 466 cannot run. The first side check returns for every position other than left or right. The same unchanged string must therefore match at the second check, excluding the error at 550–551. This comparison covers complete records and the failed open. It does not cover truncated input files.

The transport grid writer ran with three and six MPI ranks and one worker per rank. A five-column grid with three values per column gave uneven ownership, including a rank with no columns in the six-rank run. The original and Rust wrote identical 15-double files in both modes, in forward and reversed communicator order. An additional selector outside the normal modes was used only on the empty rank, where it sent zero elements. These checks reached all 25 executable lines and 18 branch outcomes of `TRAN_Output_HKS_Write_Grid.c`.

The energy decomposition writer ran on one, two and three ranks with one worker per rank. The inputs supplied five energy terms per orbital and both spin channels. The checks compared the complete files for spin codes 0, 1 and 3, repeated the writes with reversed rank order, and compared the failed-open diagnostic on one rank. The original reached all 237 executable lines and 140 of 152 branch outcomes of `Output_Energy_Decomposition.c`. The 12 remaining outcomes would each require a spin code other than 0, 1 and 3. All remain in the denominator.

### Primitive and contracted orbital grids

On 2027-01-02 the [orbital grid driver](tests/Port_Set_Orbitals_Grid.c) compared `Set_Orbitals_Grid.c` on two MPI ranks with one worker per rank. Nine profiles included local and remote centers, points inside and beyond the radial mesh, and empty ranges. The rank files matched bit for bit for written orbitals and untouched slots. The driver checked finite values, grid visits, allocations, releases and per-atom timing with a fixed clock.

GCC 11.2.0 recorded all three functions including the two parallel regions, 407 of 429 executable lines with no partial lines and 164 of 180 branch outcomes. In each region the lengths computed from these dyadic coordinates cannot fall below the absolute component. The near-origin path fixes the index at 4 on an eleven-point mesh. The other interpolation path reads indices `m-2` and `m+1` before testing the two end bins, which would already require out-of-bounds reads. After degrees 0 through 3 the remaining angular momenta start at 4. These exclusions remain in the totals.

### Orbital derivatives, potential grids and D2 initialization

The following CPU comparisons used GCC 11.2.0, Rust 1.98.1, Open MPI 4.1.8 and one OpenMP worker per rank. The tests compared the complete streams and products of each selected call. Measurements refer to the instrumented original with the 4.0.1 patch.

- The [orbital grid driver](tests/Port_Set_Orbitals_Grid.c) ran nine profiles of the full derivative entry and 36 of the component entry at each of one and two ranks. The two-rank comparison reached all five functions, 109 executable lines and 46 branch outcomes of `Set_dOrbitals_Grid.c`. The driver checked grid coordinates, allocation counts, finite output values and the untouched storage surrounding them. For the remote contracted case the test supplied a complete local-to-global table for the indices read by the original. This result applies to that initialized table.
- The 65 one-rank calls of `Set_Vpot.c` covered the spin and field choices, projected and explicit neutral potentials, exchange-correlation selectors, term masks and the first two mixing iterations. Four initialized planes were available to the original for every spin. A two-rank comparison checked nine transferred values and the subsequent field copies on both ranks. Together the calls reached all three functions, 214 executable lines and 128 of 130 branch outcomes. The other outcomes require a spin code outside 0, 1 and 3 at line 293 or a change to a static flag that remains one at line 371.
- The `DFTDvdW_init.c` comparison exercised the initial allocation, a later step and replacement after a permutation of six species on three ranks in both communicator orders. The pair tables, image bounds and allocation records matched. Single-rank calls also matched the two rejections for atomic numbers below zero and above 103. The comparisons reached the one function, all 162 executable lines and 43 of 44 outcomes. The second failure at line 205 is unreachable. Out-of-range entries fail the first test and every in-range radius is positive.

### Contraction coefficient files

The comparison at `48d26aa` exercised all three functions in `File_CntCoes.c` with one MPI rank and one worker. The two local atoms were numbered in reverse order. Each file held four rows of two double-precision coefficients. The complete round trip and the case with one blocked file agreed on every coefficient, untouched row, guard value, return code, diagnostic and output byte. The failed read returned zero after the product reduction. An unrecognized mode left the allocation count unchanged. The matched calls reached all 49 executable lines and all 22 branch outcomes in the GCC 11.2.0 build. Short reads were outside these cases.

### Source preparation scripts

At `893dadd`, the Rust drivers for `source/sep_mpi` and `source/w2u` matched all four commands of each original script on x86-64 Linux. The comparisons used Bash, the original Perl helpers, the C locale, Rust 1.98.1 in the debug profile and Port2Rust 0.3.7. Each driver ran in a fresh directory, with pre-existing command and list files, and with the header file missing. All six comparisons matched the exit status, both streams, the complete file contents and the file modes, including the generated command file. The checks covered empty files, repeated MPI finalization tokens, carriage returns and files outside each script's selection. They used ordinary file names without shell metacharacters.

### BoltzTraP converters

At `7a07931`, the [converter comparison](skills/openmx-rs-verify/SKILL.md#compare-the-boltztrap-converters) on 2026-12-31 ran `work/MX_TRAP.sh` and `work/MX_TRAP2.sh` of the patched CPU release against the two Rust executables. The scripts ran with GNU Bash 4.4.20 and the GNU utilities of one x86-64 Linux distribution in the C locale. The executables were built with Rust 1.98.1 at optimization level 0 and Port2Rust 0.3.3. The copies of both scripts under `work/work4.0` have the same digests.

Each script ran 11 cases. Three are the band outputs shipped in `work/input_example` for spin-unpolarized graphite, spin-polarized MnO and noncollinear GaAs. Seven variants of them use the named lattice rows, the other length unit, the default temperature and an odd number of k points in the noncollinear branch. One case enters a file name that both programs reject without writing. In all 22 cases the messages, the records of the background workers and the diagnostics agreed under the rules of the guide, and all 73 product files matched byte for byte.

A traced repeat of every original run reproduced the compared run. Together the traces reached all 1,892 command rows of `MX_TRAP.sh` and all 1,506 of `MX_TRAP2.sh`. The inventory counts all 2,862 and 2,344 lines of the scripts. For spin-polarized input `MX_TRAP2.sh` starts an `rm` and a `touch` of the same file in the background. In three compared runs and two traced runs the unchanged script failed for that reason, and the runner repeated it with the `touch` finished first. Other shells, utilities and locales require separate checks.

### Overlap and kinetic-energy matrices

At `31fa722`, two comparisons on 2026-12-31 covered `Set_OLP_Kin.c`. The x86-64 build used GCC and GNU Fortran 8.5.0 with `-O0 -ffp-contract=off`, Rust 1.98.1 at optimization level 0, Open MPI 4.1.8, FFTW 3.3.10 and sequential oneMKL 2024.1. Every run used one MPI process and one thread.

The [routine comparison](skills/openmx-rs-verify/SKILL.md#compare-openmp-routines-with-several-team-sizes) recorded the matrices that the first call of `Set_OLP_Kin` returns for 11 unmodified inputs of the CPU release: `Benzene`, `Cr2`, `Crys-MnO`, `GaAs`, `Glycine`, `Graphite4`, `H2O-EF`, `HMn`, `Methane`, `Mol_MnO` and `Ndia2`. Each of the 96,644 matrix elements has 11 components, namely the overlap and the kinetic energy with their three derivatives and the three angular momentum integrals. All 1,063,084 values matched byte for byte. The seven functions of the unit and their 17 parameters agree in name and order.

An instrumented build of the original repeated ten full calculations whose SCF observations had matched with zero difference, and reproduced them. Together they reached all seven functions, 452 executable lines and 148 branch outcomes that GCC reports. More processes or threads and optimized builds require separate comparisons.

### Cluster and band matrix distribution

On 2027-01-02 the function driver compared the C and Rust builders directly on Linux x86-64 with GCC 11.2.0, Rust 1.98.1, Open MPI 4.1.8 and one thread per process. The [unit cases](skills/openmx-rs-verify/SKILL.md#compare-function-level-cases) passed all 157 single-process comparisons. The three `cluster-distributed` cases and `cluster-spinor` also matched at 3 and 6 ranks, including the exit status, each rank's streams in rank order and all output files.

The driver initializes the matrix elements and padding independently of SCF. It checks rank order in both directions, empty transfers, the two diagonal overlap blocks, Hermitian off-diagonal spin blocks and an extra column that only the alternate Hamiltonian preserves. The band calls also run in subcommunicators. The declaration comparison checked 12 functions and 108 parameters across these seven original files, counting the shared index function once per original definition.

| C source | Executable lines reached | Branch outcomes |
| --- | ---: | ---: |
| `Hamiltonian_Cluster_Hs.c` | 109 of 109 | 50 of 54 |
| `Overlap_Cluster_Ss.c` | 108 of 108 | 48 of 52 |
| `Hamiltonian_Cluster_NC_Hs2.c`, `Hamiltonian_Band_NC_Hs2.c` | 144 of 144 each | 82 of 86 each |
| `Hamiltonian_NC_Hs2.c` | 141 of 141 | 80 of 84 |
| `Overlap_Cluster_NC_Ss2.c` | 130 of 130 | 82 of 86 |
| `Overlap_Band_NC_Ss2.c` | 132 of 132 | 82 of 86 |

Each file has four unreachable outcomes for valid process grids. In the scalar builders the enclosing owner test establishes both inner equalities and the two remainder comparisons. In the spinor index map the fourth alternative is forced in both chains by the loop range 1 through 4. The row and column remainders equal the destination process coordinates by construction.

The whole-program comparison of 80 inputs at each of 3 and 6 ranks separately recorded 153 matching normal completions, four matching stops and three discrepancies in runs with localized Wannier functions. Those runs do not establish agreement for the SCF or energy routines. The inventory credit above comes from the direct comparisons.

### Direct matrix and output comparisons

The function driver compared initialized data with the unmodified CPU procedures on Linux x86-64 with GCC 11.2.0, Rust 1.98.1, Open MPI 4.1.8 and one thread per rank. The single-process suite passed 169 cases. Five matrix and output cases also matched at 3 and 6 ranks. The checks compare exit status, per-rank streams and file bytes. They include both communicator orders, empty owners, matrix margins, a nonzero wave vector, identity and reduced localized bases, and successful and failed file opens. The MD and input cases run on one rank. A follow-up comparison reran the affected cases with the same numerical objects after changes to the fixtures. It ran the single-process tests outside the MPI launch after a launch-environment failure.

| Original source | Executable lines reached | Branch outcomes |
| --- | ---: | ---: |
| `BroadCast_ComplexMatrix.c` | 57 of 57 | 54 of 54 |
| `BroadCast_ReMatrix.c` | 33 of 33 | 26 of 26 |
| `Hamiltonian_Band_NC.c` | 132 of 132 | 88 of 88 |
| `Hamiltonian_Cluster_NC.c` | 295 of 295 | 174 of 177 |
| `Overlap_Cluster_LNO_Ss.c` | 128 of 128 | 62 of 66 |
| `Set_ContMat_Cluster_LNO.c` | 143 of 143 | 73 of 74 |
| `Output_CompTime.c` | 119 of 119 | 26 of 26 |
| `Voronoi_Charge.c` | 126 of 126 | 38 of 38 |
| `iterout_md.c` | 62 of 62 | 10 of 10 |
| `neb_check.c` | 52 of 52 | 8 of 8 |

In the dense cluster Hamiltonian the three switch statements cover all four or six possible channels. The nonmatching exits cannot occur. In the distributed LNO overlap the outer ownership test establishes the two inner equalities and both remainder comparisons. In the collinear LNO contraction only spin one can follow the failed spin-zero test. These eight outcomes remain unexecuted. The ten units have no partially executed lines in the combined records.

### Direct projector, Hubbard and orbital checks

The function driver ran 12 focused single-rank cases and eight cases on each of three and six ranks. Additional runs varied the order of projectors, extended the local potential to a larger angular basis and checked the revised fixtures on all three rank counts. The same CPU library and instrumented original objects were used throughout, with one OpenMP worker per rank. Exit status, streams and files matched byte for byte. All the executable lines below were fully exercised except for the five inactive memory-report statements described below.

| Original source | Executable lines reached | Branch outcomes |
| --- | ---: | ---: |
| `Set_Nonlocal.c` | 792 of 792 | 366 of 366 |
| `Set_ProExpn_VNA.c` | 1,334 of 1,339 | 762 of 766 |
| `Eff_Hub_Pot.c` | 302 of 302 | 184 of 184 |
| `Orbital_Moment.c` | 561 of 561 | 210 of 210 |

The [projector fixture](tests/Port_nonlocal_units.h) checks the overlap derivatives, nonlocal Hamiltonian and both local-potential contractions. It initializes the extra Bessel element read by the zero-argument derivative. The direct helper checks include a shifted radial mesh and an unmatched projector after an initialized s projector. These are procedure-level boundary cases. They do not extend the physical input domain.

In `Set_ProExpn_VNA.c`, `Set_VNA3` initializes its private `firsttime` to zero and only ever assigns zero. Its memory reports and reset at lines 2143–2148 cannot run. At lines 1700 and 2421 the outer test gives `L0 <= L1` and the sum index is nonnegative, so `L0 <= L1 + LL` holds. At line 1103 the single worker always has at least one orbital in the scheduled loop. No empty worker slice occurs in this profile. All four missing outcomes remain in the totals.

The [Hubbard fixture](tests/Port_hubbard_units.h) supplies explicit storage for the unused-occupation and extra-spin boundary cases in the potential builder. The [orbital fixture](tests/Port_orbital_units.h) checks both moment routines with and without file output. The separate LNAO diagnostic changes the solver status after a successful solve. Its result is a control. The [SCF file fixture](tests/Port_scf_file_units.h) calls the writer with initialized arguments on every rank. These controls and the occupation tests do not establish full verification of their respective callers.

### Atomic density grid

The [atomic density observer](tests/Port_Set_Aden_Grid.c) ran the same 12 profiles with one, two and four OpenMP workers at each of one and two MPI ranks. Two more profiles per rank count began with partial core correction disabled and then used zero core charge and zero initial populations. Separate single-worker calls exercised the fall-through cases for the open-core and spin selectors outside the input grammar. The two links used the same initialized arrays. Rank files, worker records, message counts, diagnostics and exits matched. Only the original CPU routine supplied coverage.

The combined checks reached 373 of 373 executable lines and 194 of 204 branch outcomes of `Set_Aden_Grid.c`. Nine other outcomes would require a spin greater than one other than three, which leaves the allocation multiplier undefined. At line 375 the second solver comparison must succeed if the first comparison fails. All ten outcomes remain in the denominator.

### Neighbor lists and integration grids

The CPU comparison of `truncation.c` covered the public entry, grid construction, replacement and teardown. It included periodic images, first and second neighbors, relative indices, orbital overlaps, contraction and density histories, transport grids, and the Krylov and EGAC ownership maps. Two-rank tests reversed the communicator order and checked repeated requests for the same remote atom at different translations. The six-rank tests included empty partitions and a 3 × 2 × 2 mesh whose final transpose determines the largest local buffer on four ranks.

The GCC 11.2.0 series retained 74 matched comparisons from 55 groups using one, two, three or six ranks. These included returning calls, expected rejections, explicit observation boundaries and prepared storage controls. The comparisons checked status, streams and files. Separate grid checks used one, two and four OpenMP workers. The definitions matched 15 functions and 16 parameter positions. The measured original reached all 21 functions including outlined regions, 5,737 of 5,756 executable lines and 3,772 of 3,818 branch outcomes.

Six supplementary one-rank comparisons with GCC 12.2.1 used the same item inventory. They included a broken reverse translation and the two internal diagnostic settings of the logical Wannier output flag. They added twelve lines and four outcomes. Replays of the [converged SCF comparisons](#cpu-stress-tensor) reached four further outcomes for host output and remote atom lists. All seven unreached lines and 38 remaining outcomes stay in the totals.

- The short-bond warning was observed. The OpenMP region at 3764 sets a private flag. The reduction at 3851 reads the outer zero, so the exit at 3856–3860 does not run. At 4910 the search cannot accept more points than its inclusive box contains, assuming representable integer products.
- The overlap cursor starts nonnegative. A rewind is clamped immediately. When the cursor is zero, the search on a populated center increments it before decrementing it. This leaves the negative correction at 5238 partial. Other outcomes are constrained by the supported selectors, repeated guards, allocation state, grid axes and valid communication maps. An open failure before `setvbuf` has no defined continuation.
- In the first grid estimate the original can copy unassigned list entries. The populated count test stopped at the broadcast before the copies. A zero-point case returned through both estimates. Independent tests supplied initialized grids with room for one-based scratch indices and checked the actual overlap lists, counts and release. Some multi-element sorts used a typed adapter for the original comparator. The comparison excludes unassigned values and the mismatched callback type. Storage controls do not establish solver convergence.

### Array release and communicator ownership

On 2027-01-02, 31 paired CPU cases covered the three functions of `Free_Arrays.c` with one or three MPI ranks and one worker per rank. The checks compared the returned state, files, diagnostics and release order of selected live allocations through the end of teardown. They covered density and Hamiltonian histories, contraction, grid and core-hole storage, molecular orbital coefficients, communicator ownership and nonempty remote blocks. The three-rank case compared message counts and atom maps in both communicator orders before release. Both implementations returned normally on all included cases.

The comparisons used the original release routines with initialized inputs. Separate controls supplied the transport layout, orbital tables and remote ownership maps. The partition setup used a typed sort adapter and initialized the unused border of the inertia matrix. The Krylov case constructed the grid before teardown. A failed gridless case and an incomplete observer record were excluded. These checks do not establish solver convergence, validate the original sort callback or rule out memory leaks.

The declarations matched three functions and one parameter. GCC 11.2.0 recorded all 2,120 executable lines without partial lines and 1,522 of 1,538 branch outcomes. The 16 remaining outcomes stay in the totals. The accepted spin, field and orbital selectors exclude seven of them. The input reader rejects recursion and GDC, and the inner overlap test repeats the outer solver condition. The cluster eigenvalue arrays require the cluster solver, the atom map is installed before teardown and the header preparation flag has been cleared. The first DC-LNO communicator count equals the atom count under the enclosing rank bound.

### Array allocation and electronic density grid

The [allocation driver](tests/Port_allocate_units.h) compared all sixteen selectors of `Allocate_Arrays` and the default return on one rank. It checks allocation sizes, release order, replacement of previously allocated rows and fields initialized by the routine. The original reached all 582 executable lines and all 365 branch outcomes. Direct calls to selectors for disabled solvers test their storage only.

The [density observer](tests/Port_Set_Density_Grid.c) compared 27 grid profiles and a transport case at each of one and two MPI ranks, with one OpenMP worker per rank. Extra cases covered the contraction guards, isolated peers and unequal transfers. The rank files agreed for contracted orbitals, scratch arrays, the B, C and D grids and noncollinear spin. The original reached all nine functions, all 618 executable lines and 322 of 334 branch outcomes. Separate zero-channel calls reached eight more outcomes outside the input grammar.

The four remaining outcomes stay in the denominator. Three are OpenMP assignments of an extra iteration at lines 410, 509 and 565. Division by a one-worker team always leaves zero remainder. At line 720 the second solver test must succeed when the first fails. The comparison excludes larger teams because the original has conflicting writes to the team size at line 318 and the per-atom time at line 576.

### Core holes and transport

The single-worker driver matched the original CPU routines in all three additional cases on each of one, three and six MPI ranks. The [core-hole cases](tests/Port_corehole_units.h) compare each channel for s, p, d and f holes, matrix margins, communicated rows and the sum over projections. A separate direct-call control exercises selector fall-through with initialized output. In `Set_CoreHoleMatrix.c`, the two remaining switch-chain outcomes at lines 909 and 1310 require a selected angular momentum outside the four alternatives that can set the application flag.

The [transport cases](tests/Port_transport_units.h) check grid limits and region flags on all ranks. The one-rank cases also compare additive current densities, the overlap inverse and the central overlap matrices. Three false outcomes in `TRAN_Set_CentOverlap.c` would leave the transport axis unset before its first use at lines 136, 241 and 310. They cannot be used for numerical agreement.
The noncollinear checks compare boundary updates in both rank orders on one, three and six ranks. They check untouched blocks and a repeated update at unit weight. The matching runs reached 158 of 210 executable lines and 72 of 90 branch outcomes of `TRAN_Set_CentOverlap_NC.c`. A nonempty central assembly reads `xa` before assignment at line 203, even with the bias disabled. The comparison leaves that path open.

| Original source | Executable lines reached | Branch outcomes |
| --- | ---: | ---: |
| `Set_CoreHoleMatrix.c` | 627 of 627 | 320 of 322 |
| `TRAN_Calc_GridBound.c` | 116 of 116 | 56 of 56 |
| `TRAN_Calc_CurrentDensity.c` | 155 of 155 | 78 of 78 |
| `TRAN_Set_CentOverlap.c` | 157 of 157 | 97 of 100 |

### Functions and stand-alone programs

At `75d181e`, two comparisons on 2027-01-01 covered 102 source units without a self-consistent calculation. The [function-level cases](skills/openmx-rs-verify/SKILL.md#compare-function-level-cases) called the original objects and the Rust library from one C driver. The [program cases](skills/openmx-rs-verify/SKILL.md#compare-stand-alone-programs) ran whole executables on prepared files. The x86-64 build used GCC and GNU Fortran 11.2.0 with `-O0 -ffp-contract=off`, Rust 1.98.1 at optimization level 0, Open MPI 4.1.8, FFTW 3.3.10 and sequential oneMKL 2024.1 with `MKL_CBWR=COMPATIBLE`. Every case ran as one MPI process with one thread. On another system with GCC 11.4.1 and oneMKL 2023.2, the 140 function-level cases and the program cases of `3452067` had agreed in the same way for 98 of these units.

All 152 function-level cases and all 163 program cases agreed in exit status, standard output, standard error and every written file, byte for byte. Only the digits of the elapsed times that `jx` prints were blanked first. The 102 units define 278 functions with 1,320 parameters. Their names, the names of the parameters and their order agree. The release never calls some private functions, for example the eigensolvers that `Eigen_lapack.c` contains besides the LAPACK calls. The test build exports these from both programs so that the driver can call them.

A separate instrumented build of the original repeated the cases and reproduced the compared output of every one.

| Units | Number | Upstream lines | Executable lines reached |
| --- | ---: | ---: | ---: |
| Exchange-correlation functions, radial tables, basis orbitals, special functions, matrix inversion, sorting, the cell for a cutoff energy, allocation and communicators | 43 | 8,973 | 3,769 of 3,820 |
| Eigensolvers: `EigenBand_lapack.c`, `Eigen_lapack.c`, `Eigen_lapack2.c`, `Eigen_lapack3.c` and the twelve `lapack_dst*.c` | 16 | 3,963 | 1,531 of 1,531 |
| Special k-points: `Generating_MP_Special_Kpt.c` | 1 | 4,226 | 1,777 of 1,777 |
| Transport: 28 `TRAN_*.c` units | 28 | 5,748 | 2,012 of 2,023 |
| Programs: `DosMain.c`, `cohp.c`, `OpticalConductivityMain.c`, `chi_symmetry.c`, `find_Emin.c`, `find_Emin2.c` and the eight units of `jx` | 14 | 9,113 | 3,788 of 3,880 |

In 82 of these units the cases reach every executable line. At the other 154 lines, no input leads there or the original has no defined result.

| Unit | Reached | Remaining lines |
| --- | ---: | --- |
| `DosMain.c` | 1,246 of 1,334 | Trapezoidal sums behind `sw == 1`. Each function sets `sw` to 2 just before the test |
| `Get_dOrbitals.c`, `Get_Orbitals.c` | 792 of 804, 162 of 165 | Below the first mesh point the index is fixed at 4, so the corrections for the first interval never apply. Beyond the last mesh point the original multiplies angular factors that it has not set |
| `TRAN_Deallocate_RestartFile.c` | 99 of 108 | Tests for atom 0 in loops that start at 1 |
| `RadialF.c`, `Dr_RadialF.c`, `PhiF.c`, `VNAF.c`, `Dr_VNAF.c`, `RF_BesselF.c` | 43 of 51, 52 of 55, 66 of 69, 66 of 69, 67 of 70, 52 of 53 | Corrections for the outermost intervals, which the preceding search never returns |
| `dampingF.c`, `deri_dampingF.c` | 55 of 58, 56 of 59 | A branch of the private matrix inversion for order 0. Its only caller asks for order 3 |
| `xyz2spherical.c` | 27 of 30 | Guards against a distance smaller than one of its components |
| `OpticalConductivityMain.c`, `cohp.c` | 113 of 116, 458 of 459 | An output or input file that cannot be opened. The original then uses the null stream or mesh sizes that it has not read |
| `Lapack_LU_inverse.c` | 123 of 125 | A failure of `zgetri` after a successful `zgetrf` |
| `leakdetect.c` | 131 of 133 | Guards that repeat a test of every caller |
| `TRAN_Channel_Functions.c` | 119 of 121 | Statements after `MPI_Abort` |
| `XC_CA_LSDA.c` | 111 of 112 | A second test for the smallest density inside the branch that excludes it |
| `XC_EX.c` | 30 of 31 | Two spin densities above the threshold. The original then uses two variables that it has not set |

A line counts as reached as soon as one of its statements ran. gcov marks 15 reached lines of which a part never did. For 14 of them no input leads to that part with a defined result either.

| Unit | Lines | Condition that never held |
| --- | ---: | --- |
| `Gaunt.c` | 1 | A sum of quantum numbers that is not an integer, in a function whose arguments are integers |
| `Generating_MP_Special_Kpt.c` | 2 | The second and third repetition of a test whose first statement has already changed the value |
| `Get_Orbitals.c`, `Get_dOrbitals.c` | 4 | A basis function in the loops for a point beyond the last mesh point. Their bodies are among the lines of the table above |
| `OpticalConductivityMain.c` | 2 | A different range of states for one spin. The preprocessor removes the statements that would read such a range |
| `find_Emin.c`, `find_Emin2.c` | 2 | A matrix of fewer than 20 rows. Both programs use 400 rows |
| `XC_PBE.c` | 1 | A spin polarization below -1. Both densities have a positive lower limit |
| `cohp.c` | 1 | An input name that ends in a slash. The program cannot read such an input |
| `TRAN_Calc_SurfGreen_Sanvito.c` | 1 | Unequal numbers of modes in the two directions. After its message the original leaves a part of its arrays unset or writes behind their end |

The last of the 15 lines tests the mesh shift for the body-centered orthorhombic lattice in `Generating_MP_Special_Kpt.c`. At `582aeeb`, the new `kpt-parities` case tried all eight combinations of even and odd mesh dimensions for each lattice. The matched runs reached every branch outcome on line 1299. Only lines 3909 and 3910 of this unit still ran in part. All 153 function-level cases and 163 program cases agreed on the system with GCC 11.4.1. `Cutoff.c` prints the widened cell only in the first process, so the other way of this test needs several processes.

The cases leave out arguments for which the original reads storage that it never set or that lies outside an array. Examples are mesh points outside a radial table, fewer than two iterations of the surface Green's function and special k-points for a species without atoms. `DosMain` adds one such element to several projected sums. Its driver clears the stack before each projection, so both programs start from zero. The comparison does not cover several MPI processes, several threads or optimized builds.

### Full calculations

Four batches of the [whole-file comparison](skills/openmx-rs-verify/SKILL.md#compare-every-written-file) on 2026-12-31 ran the two programs on example inputs of the CPU release and on copies of them with one keyword changed, one file that OpenMX cannot open or an alternative source unit. The limits of `examples` cut their SCF cycles, grids and k-points. Two batches used revision `2fbb85d` and the other two `f58da4b`, which has the same translated sources. The x86-64 builds used `-O0 -ffp-contract=off`, Rust 1.98.1 at optimization level 0, Open MPI 4.1.8, FFTW 3.3.10 and sequential oneMKL with `MKL_CBWR=COMPATIBLE`. One system had GCC and GNU Fortran 11.4.1 with oneMKL 2023.2, the other GCC 11.2.0 with oneMKL 2024.1. Every run used one MPI process and one thread.

The programs agreed byte for byte on 1,377 different inputs in the exit status, both output streams, the streams of the input and SCF observers and every written file. OpenMX ended 954 of these runs normally and stopped the other 423 with a message. They also agreed in 52 repetitions of three of these inputs, each with another file that could not be opened. Another 185 runs gave no agreement for the following reasons.

| Runs | Reason |
| ---: | --- |
| 57 | The allocation ended before both programs did |
| 50 | The original crashes. In nine of these runs it closes a result file that it could not open |
| 32 | The original prints or uses local variables that it has not set |
| 27 | Both programs compute NaN, and only its sign differs |
| 12 | The original writes the unset bytes behind the text of character arrays. The build at `f58da4b` clears them |
| 3 | A negative width makes the original read outside an array |
| 2 | MPI aborts both programs, and its message contains the process number |
| 2 | `Krylov.c` was compiled with its SSE2 loops. The port at the time followed the loops for `nosse`, which add the same products in another order |

Before the correction, the first SCF step differed by less than 1e-10 Hartree in the band energy. In a structure optimization with incomplete SCF cycles, the total energies later differed by 0.03 Hartree. The CPU makefile leaves `nosse` undefined. The updated [Krylov translation](runtime/source/program/Krylov.rs) follows the SSE2 branch on x86-64. Its [shared products](runtime/source/port_krylov.rs) handle four rows at a time. They preserve the two independent accumulators per row, the horizontal sum and the scalar remainder. Basis rotation accumulates the scalar remainder across layers before adding the horizontal sum.

On 2027-01-01 the two reduced examples `ml_example-DIA8_Krylov.dat` and `ml_example-Glycine_Kry.dat` matched the input digests of the previous failures. Both programs ended normally. All 35 files of the first comparison and 40 of the second, including the input and SCF observations, matched byte for byte. The x86-64 check used one MPI process, one thread, the instrumented GCC and GNU Fortran 11.2.0 reference at `-O0` and Rust 1.98.1 at level 0 with `-Cpasses=mem2reg,sroa,early-cse,simplifycfg`. Regeneration of `Krylov` and `mimic_sse` reproduced both Rust files. The shortened SCF cycles do not establish convergence. The parallel solver and the rest of the unit still require verification.

The [line counts](skills/openmx-rs-verify/SKILL.md#measure-the-original-lines-reached-by-a-batch) of the runs that agreed include every executable line of 13 units. Four of these are ELPA templates. gcov counts each function made from them separately.

| Unit | Functions | Executable lines reached |
| --- | --- | ---: |
| `FT_PAO.c`, `FT_NLP.c`, `FT_VNA.c` | 1 each | 100 of 100, 105 of 105, 85 of 85 |
| `FT_ProExpn_VNA.c`, `FT_ProductPAO.c` | 1 each | 108 of 108, 130 of 130 |
| `MTRAN_EigenChannel.c` | 2 | 113 of 113 |
| `Merge_LogFile.c` | 1 | 72 of 72 |
| `solve_evp_real.f90`, `solve_evp_complex.f90` | 2 | 22 of 22, 31 of 31 |
| `real_template.F90` | 4 for double-precision real matrices | 187 of 187 |
| `redist_band.F90`, included by `mod_redist_band_real.F90` and `mod_redist_band_complex.F90` | 1 real, 1 complex | 182 of 182 |
| `pack_unpack_cpu.F90`, included by `mod_pack_unpack_cpu_real.F90` and `mod_pack_unpack_cpu_complex.F90` | 2 real, 2 complex | 34 of 34 |
| `elpa_transpose_vectors.F90` | 1 real, 1 complex | 52 of 52 |

On 11 of these lines the statement behind a condition never ran. The two drivers in `solve_evp_*.f90` print their run times on six lines only if `elpa_print_times` is set, and nothing in the release sets it. `real_template.F90` stops at a leading dimension that is not a multiple of four, but its caller rounds this dimension up. Two lines of `redist_band.F90` go on to the next receiving process, and two of `pack_unpack_cpu.F90` leave a loop for a thread without eigenvectors. These four need several processes or threads.

The four including modules contain only the declaration of the module and the lines that select and include a template. All these functions have the names of the original and the same parameters in the same order. The CPU makefile does not select the branches for other precisions, GPUs or a build without MPI or OpenMP. With one process these routines exchange data only with themselves. Several processes, several threads and optimized builds require separate comparisons.

### One and two MPI processes

On 2027-01-01 the [whole-file comparison](skills/openmx-rs-verify/SKILL.md#compare-every-written-file) used the two x86-64 configurations above with one thread per process. The original counted its lines during the comparison. Each MPI process wrote separate streams. The table counts inputs within each batch, including shortened examples. The same input can occur in both two-process batches.

| GCC | Processes | Normal ends matched | Stops matched | Started without agreement | Unstarted |
| --- | ---: | ---: | ---: | ---: | ---: |
| 11.4.1 | 1 | 1,594 | 678 | 230 | 3,796 |
| 11.2.0 | 2 | 484 | 236 | 262 | 919 |
| 11.4.1 | 2 | 607 | 213 | 343 | 738 |

None of the three batches passed as a whole. The counts below use only cases for which the exit status, streams and files agreed byte for byte. A matching diagnostic stop does not establish SCF convergence. The other cases include incomplete runs, missing observations and differences in output. The one-process batch also encountered memory exhaustion. The two-process batches had 675 matching inputs in common.

Each of the following units reached every function, executable line and branch outcome reported by GCC. The one-process batch covered `neb_run.c`. Each two-process batch independently covered the other six units. The declaration check matched all eight function names and the names and positions of their 35 arguments.

| Unit | Processes | Executable lines | Branch outcomes |
| --- | ---: | ---: | ---: |
| `neb_run.c` | 1 | 65 | 28 |
| `Matrix_Band_LNO.c` | 2 | 105 | 58 |
| `Overlap_Cluster.c` | 2 | 97 | 42 |
| `Allocate_DM_for_LPQ.c` | 2 | 82 | 48 |
| `Hamiltonian_Cluster.c` | 2 | 93 | 42 |
| `Hamiltonian_Band.c`, `Overlap_Band.c` | 2 | 80 each | 38 each |

### Effective screening medium

The GCC 11.2.0 comparisons combined one- and two-process calculations with the `esm-fft` case for the private `One_dim_FFT` routine. The matched cases reached both functions, all 529 executable lines and 171 of 172 branch outcomes in `Poisson_ESM.c`. The declaration check matched both names and all ten argument positions.

The remaining outcome is the false arm of `ESM_switch == 3` at line 696. The input reader assigns values 0 through 4. All calls from `DFT.c` exclude 0, and the preceding arms handle 1, 2 and 4. Only 3 reaches this test.

### Initialization of velocities and poles

On 2027-01-02 a direct comparison of `init.c` used two MPI ranks in both communicator orders with one OpenMP worker per rank. Twelve initializations per order checked explicit and tabulated masses, generated and supplied velocities, a fixed coordinate, the kinetic energy, temperature and initialization flags. The tests also compared continued-fraction, quadratic cluster and EGAC poles and residues, moment terms, method arrays and the output of the three private summation routines. The streams matched byte for byte.

The declaration check matched all seven functions. GCC 11.2.0 recorded all seven, 251 of 293 executable lines and 101 of 120 branch outcomes. The original assigns the near and replacement pole counts together at lines 246–254. Only the pair (1, 6) can enter the replacement block at 261. The other tables account for all 42 missing lines, both partial lines and the unreachable outcomes, which remain in the totals.

### Declarations for the auxiliary SCF output reader

On 2027-01-02 the declaration-only header `mimic_read_scfout.h` matched the Rust declarations with all four settings of `HWF` and `SOField`. The checks covered the active function prototypes, the grid type, the Open MPI datatype handle and 55 distinct global names. The four views contained 43, 43, 39 and 39 globals. Their sizes, alignments and initial values matched. The default reader also matched for the 31 shared global declarations and both shared functions. These checks cover the header only.

### Potential and reciprocal density DIIS

On 2027-01-02 the CPU comparisons of `Mixing_V.c` and `DIIS_Mixing_Rhok.c` combined the [SCF grid checks](tests/Port_SCF_Mixing.c) at one and two ranks with direct single-rank calls. The grid checks used one, two and four OpenMP workers. Additional calls exercised the first private potential step, the three spin settings, both transport dispatches, history shifts, clipping and both weight limits. The paired observations included the mixing matrices, coefficients, residuals, updated grids and inverse routines. The streams and rank files matched byte for byte.

Twelve separate binary64 boundary cases started from finite inputs. They compared the native coefficient classifications, lowercase diagnostic text, floating-point flags and recovery in the potential, density and transport paths. The inverse returned status zero. Both implementations raised overflow and invalid operation without division by zero and restored the same finite state using weights 0.1 and 0.9. These checks exercise exceptional control flow. No nonfinite value passed a tolerance comparison. Tests with substituted text were excluded.

The declaration checks matched five functions and 15 parameter positions for potential mixing and six functions and 41 positions for density mixing. GCC 11.2.0 recorded all functions including the parallel regions, with no partial lines.

| Original unit | Executable lines | Branch outcomes |
| --- | ---: | ---: |
| `Mixing_V.c` | 551 of 621 | 366 of 442 |
| `DIIS_Mixing_Rhok.c` | 680 of 750 | 481 of 564 |

Both original inverse routines fix the method to 1. The other methods account for 70 unexecuted lines and 64 outcomes per file. The remaining outcomes are excluded by the solver and spin selections, the preceding ordered norm comparisons and the lowercase searches that precede the mixed-case alternatives in the C locale. All remain in the totals.

### Reciprocal density mixing

On 2027-01-02 direct calls to `Kerker_Mixing_Rhok.c` compared ordinary and transport grids, including the second transport Poisson setting. The one-rank checks covered spins 0, 1 and 3, equal and unequal residual norms, both energy trends and both weight limits. They recorded the residuals, complete real and imaginary histories, grid values, work arrays, weights and counters. The streams matched byte for byte.

The full [SCF mixing observer](tests/Port_SCF_Mixing.c) compared potential and density mixing with one and two MPI ranks, each with one, two and four OpenMP workers. All six configurations matched across 19 profiles of seven iterations, including the augmented systems, history updates, FFT outputs and worker partitions. Separate one- and two-rank checks matched the Hamiltonian weight choices. The four original dispatcher comparisons also matched after sharing the weight update. These additional checks do not qualify the full DIIS, potential or Hamiltonian units.

The declaration comparison covered all three functions and 30 argument positions. GCC 11.2.0 recorded all three functions, all 321 executable lines and 227 of 232 branch outcomes. The dispatcher reaches line 79 only for solver 4. The input accepts only spin switches 0, 1 and 3 at 161, 527 and 582. The third channel at 432 is the only one left after channels zero and one. The five unreachable outcomes remain in the totals.

### Density mixing and restart inversions

At `9606538` the GCC 11.4.1 configuration matched all 156 function-level cases and 163 program cases. The inversion driver covered the ten private `Inverse` functions and the external one in `Set_XC_Grid.c`. The [whole-file comparison](skills/openmx-rs-verify/SKILL.md#compare-every-written-file) tested charge histories of two and three steps for structure optimization and molecular dynamics. Sixteen runs ended normally. The other eight matched the diagnostic that rejects a stress calculation with noncollinear spin. The runs used one process and one thread. They reached all seven functions of `RestartFileDFT.c` and 344 of its 461 executable lines.

In `GR_Pulay_DM.c`, the whole calculations with one and two processes reached 297 of 300 executable lines. The private inversion case supplied the remaining three lines by passing a last index of -1. Together the matched cases reached both functions and 215 of 218 branch outcomes. The declaration check matched both names and all five argument positions. Each missing outcome would require an upper bound on the residual to fail after the preceding test had already established that bound (lines 363, 365 and 367).

### Declarations

At `f893e56`, the [declaration comparison](skills/openmx-rs-verify/SKILL.md#compare-declarations-with-the-original-headers) of 2026-12-31 checked the translated C units against the original headers. It writes each Rust item that has a C counterpart as a C declaration, and GCC 11.4.1 compiles these behind the preprocessor lines of the original unit. A different type, parameter list, array bound, structure layout or constant is a compile error. The 393 units agree in 2,242 functions, 293,169 variables, 808 types, 296 structures and 951 constants, counted in every unit that declares them. The 2,023 functions that these units define have the names of the original and the same 9,083 parameters in the same order.

The headers in the following table consist of such declarations, so this comparison covers them. The numbers count the names that each original header declares.

| Headers | Upstream lines | Functions | Variables | Types | Macros |
| --- | ---: | ---: | ---: | ---: | ---: |
| `openmx_common.h` | 5,105 | 308 | 1,188 | 11 | 28 |
| `tran_prototypes.h`, `tran_variables.h` | 978 | 82 | 132 | 3 | 8 |
| `lapack_prototypes.h`, `f77func.h` | 333 | 48 | 0 | 6 | 6 |
| `flpq_dm.h` | 179 | 8 | 15 | 0 | 0 |
| `exx_log.h`, `exx_step1.h`, `exx_step2.h` | 98 | 14 | 0 | 0 | 11 |
| `jx.h`, `jx_LNO.h`, `jx_config.h`, `jx_quicksort.h`, `jx_tools.h`, `jx_total_mem.h` | 141 | 33 | 17 | 5 | 4 |
| `leakdetect.h`, `openmx_api.h`, `Inputtools.h`, `mimic_sse.h` | 75 | 28 | 0 | 1 | 0 |

Some declared names have no Rust item of their own.

| Names | Reason |
| --- | --- |
| `ABC_BandCol`, `AtomicCoreDenF`, `Calc_NAO_Band`, `Calc_polarization`, `Cluster_DFT_LNO`, `Diamond_structure`, `EC`, `FCC_structure`, `HCP_structure`, `RF_BesselF2`, `truncation_FEF` and eight functions of `tran_prototypes.h` | The release contains no definition and no active call |
| `DGEMM`, `dgemm`, `pdgemm` | Arguments of the macro `F77_NAME`, which gives `dgemm_` and `pdgemm_` |
| `cblas_dgemm`, `dsbev_`, `dsyev_`, `CBLAS_ORDER`, `CBLAS_TRANSPOSE`, five `MKL_*` macros, `doublereal`, `flag`, `ftnint`, `ftnlen`, `integer`, `BYTESIZE`, `YOUSO6`, `MPI_Type_Orbs_Grid`, `EXX_LOG_OPEN`, `EXX_LOG_CLOSE` | No unit uses them |
| `NBLK`, `NfundamentalNum`, `fundamentalNum`, `Version_OpenMX` | The header defines them as static, so each unit that uses them has its own copy with the same value |
| `MPI_Type_DS_VNA` | Stands for `MPI_FLOAT`, which `Force`, `Set_ProExpn_VNA` and `Stress` pass directly |
| Macros with parameters | Expanded where the original uses them |

`Inputtools.h` declares `input_cmpstring` without the `const` of its definition. `openmx_common.h` gives `Unfolding_Bands` two more parameters than `Unfolding_Bands.c.c`, which the makefile leaves out. The port follows the definitions. `mimic_sse.h` declares a structure and seven functions that replace SSE intrinsics if `nosse` is defined. `mimic_sse.c` only repeats these prototypes, and `Krylov.c` then uses ordinary loops. The current generator selects that definition only for the prototype unit. The comparison does not cover the branches for `LEAK_DETECT`, `nompi`, `kcomp`, `blaswrap` and `MKL_ILP64`, which no build of this port selects.

## Upstream source identification

Use the [OpenMX 4.0 CPU archive](https://www.openmx-square.org/openmx4.0.tar.gz) and the [4.0.1 patch](https://www.openmx-square.org/bugfixed/26May08/patch4.0.1.tar.gz). These are the SHA-256 checksums of the archives used for the source inventory.

```text
8d5338faf70885f276352bbd2826cdfed2ffd08f33eca58752666d79a7d0c3bf  openmx4.0.tar.gz
c5312eeee13e17e0123beeb4eb2379bcf7c7cafa1815b1dcf6846452f9620bef  patch4.0.1.tar.gz
```

Following the upstream [patch instructions](https://www.openmx-square.org/bugfixed/26May08/README.txt), the reference tree uses the patched `source/Band_DFT_Dosout.c`, `source/Mulliken_Charge.c` and `work/GaAs.dat`. The archive checksums identify these inputs. They do not authenticate their authors. The `source/makefile` checksum identifies the official CPU distribution. The Rust build utility uses Cargo and the environment described above. The original translation reference used different compiler and linker settings. Record the actual compiler, flags, preprocessor definitions and linked libraries when comparing results.

## CPU implementation review

Implementation and numerical agreement have separate records in [SOURCES.tsv](SOURCES.tsv). The review targets the patched CPU release and the compilation options described above. Code in disabled preprocessor branches, external libraries and other hardware profiles require separate review.

On 2027-01-02 a review of 96 C units covering 162,433 source lines found complete Rust implementations in the existing tree. These include the SCF driver, cluster and band solvers, transport routines and both C API translation units. The frontend retained all functions, including unused functions. The review checked the generated function lists, scope restoration, linked providers, absence of missing-operation exits and the original declarations of 439 functions with 3,164 parameters. The Rust files in the declaration check matched the reviewed files byte for byte. The executable and API examples built on Linux x86-64.

For this group a fresh conversion reproduced the checked-in text exactly or differed only in the numbers on unreferenced block labels. The [comparison](tools/source_graph/regenerate.py) pairs unique scope definitions in order and requires the entire remaining text to match. No calculation result follows from that test. These units are recorded as `ported_unverified`. Known reference faults, differences in Wannier output, and incomplete coverage of SCF branches remain open for numerical review.

A second review covered 36 units, 101,217 original lines and 241 function definitions. The CPU connector resolved every program entry without a single-worker fallback. The source comparison included the serial and threaded Krylov entries generated by shared macros. It checked the destination of each input-reader error jump and the scalar Fermi arguments where the regenerated text differed. It also checked reordered declarations and the original scopes restored in `MD_pac`, `Calc_optical` and `CWF2W90`. The original `MPI_Type_DS_VNA` macro and its Rust constant both select `MPI_FLOAT`. Numerical checks for these units remain open.

### Grid, energy, force and output paths

The review of `Force.c`, `Stress.c`, `Total_Energy.c`, `Set_XC_Grid.c`, `Set_Vpot.c` and `OutData.c` covered 32,515 original lines. The parameter comparison accounted for 80 original definitions and 267 arguments, including private functions now shared between modules. The selected CPU makefile leaves the alternative `f3omp` and `xt3` branches disabled. See [changes from upstream](CHANGES.md) for the adaptations to grid storage, threaded work and orbital output.

The [direct XC comparison](tests/Port_xc_grid_units.h) uses four initialized planes in the original and omits unused pointers on the Rust side. On one MPI rank with one worker, the 16 base cases, four additional collinear calls and 74 additional LSDA-PW cases matched byte for byte. The latter varied the energy and potential modes, spin, partial core correction, SCF iteration and double-counting selector, including aliased outputs. These checks reached four of six functions, 378 of 590 executable lines and 218 of 339 branch outcomes in the instrumented original. They provide no comparison of out-of-bounds caller reads. `Force.c`, `Stress.c`, `Set_XC_Grid.c` and `OutData.c` still require further numerical checks.

### Total energy

On 2027-01-02, 52 direct comparisons of `Total_Energy.c` used the same Rust static library and the same 287 original objects on x86-64 Linux. The builds used GCC 11.2.0 with `-O0 -ffp-contract=off`, Rust 1.98.1, Open MPI 4.1.8 and one OpenMP worker per rank. The drivers compared finite energy components, updated arrays, diagnostics, dipole files and Wannier energy files byte for byte. They checked the first and subsequent calls, contracted projectors, spin and double-counting choices, dispersion terms and energy decomposition. Independent density and potential buffers supplied all four planes read by the original.

The 30 ordinary single-rank cases and four distributed cases were supplemented by 18 direct boundary checks. These included prepared internal states outside the input grammar and two private Hubbard calls that reset a nonzero contribution to positive zero. The distributed cases used three and six ranks in both communicator orders. They included a rank with no local atoms and distinct guard values on the six faces of the density grid.

The original reached all 37 functions including outlined regions, all 2,010 executable lines with no partial lines, and 907 of 914 branch outcomes. Five remaining outcomes at lines 1507, 1665, 2133, 4120 and 4451 would leave a spin limit uninitialized before use. The radius floor at 2350 forces the second comparison at 2358 for finite inputs. The collinear dispatch at 4349 and the preceding spin-zero case force the test at 4430. All seven outcomes remain in the denominator. The comparisons cover the defined calls above and do not establish agreement for other thread counts or a complete SCF run.

### CPU library entry points

The Rust build driver maps object requests to Cargo products. On 2027-01-02 its six recipe tests passed, and both API archives exported `openmx_api` and `openmx_api_f` without a Python initializer. The Python 3.12 extension built separately, loaded and exposed its `run` method. The review also traced the CPython argument parsing and return status and the Fortran example's communicator selection and cleanup.

The [Fortran adapter test](tests/Port_openmx_api_f08.c) used four communicator values and nine filename inputs, including blanks, embedded NULs and non-ASCII bytes. Both direct calls and calls through the [Fortran caller](tests/Port_openmx_api_f08_caller.f90) produced identical original and Rust streams for all 36 inputs per route. This check used a recording callee. A separate run refused the first allocation for an empty input name. The GNU Fortran reference and Rust wrapper both exited with status 1 and the same diagnostic for the one-byte allocation. The comparison covers the wrapper on this ABI. It does not verify the C API calculation or any other compiler ABI.

## Regenerating the translated sources

The ordinary build uses the supplied Rust sources. To inspect the translation plan, prepare the patched compiler and parser tools, or regenerate the covered units, follow the [generation guide](tools/source_graph/README.md). Keep the upstream tree, compiler cache and intermediate output outside this source tree. Verify each intentional change with both the generation comparison and the appropriate numerical tests.
