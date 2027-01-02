---
name: openmx-rs-verify
description: Run openmx-rs regressions for input readers, local ELPA kernels and C99 complex arithmetic, build observed OpenMX and Rust executables, compare SCF iterations, forces, stress, geometry updates, OpenMP teams and converter scripts, measure execution coverage, or diagnose a numerical discrepancy.
---

# Verify a Rust port against OpenMX

Use the [Port2Rust tool environment and shared guide](../../README.md#port2rust-development-dependency) with these project-specific checks.

Use Python 3.12 or later from the repository root. Follow [BUILD.md](../../BUILD.md)
for the Linux toolchain, library settings and archive checksums. Use only the
identified CPU release with its patch and data obtained under the applicable
terms. Keep the upstream tree read-only and all build artifacts, inputs,
snapshots and logs outside the checkout.

## Choose the check

- For changes to porting tools, set `OPENMX_REFERENCE` as described below
  and use `python3 -IB tools/regression.py check-tools` with a private
  temporary directory. This checks the source hashes and progress figures
  and runs the Python suites.
- Identify the behavior and affected targets with `$openmx-rs-plan`. Run
  `python3 -IB tools/regression.py check` for the focused Cargo tests. For a
  utility or an isolated routine, use its existing driver in `tests/` with
  each implementation and compare all observable outputs, including errors.
- For a self-consistent calculation, start with one MPI process and one
  thread. Use trusted, self-contained inputs with output in the current
  directory and data in `../DFT_DATA19`. Select inputs that exercise the
  affected code. Check which forces and stress components are actually
  computed. For Cluster-LNO (solver 12), use collinear spin, no orbital
  contraction and ELPA1 or ELPA2. The final event is 3 after the full-basis
  solve. It includes the PAO eigenvalues and the three double-counting
  energy terms. Intermediate events omit the reduced spectrum.
- Set `OPENMX_REFERENCE` to the absolute path of the pristine patched tree,
  including `work` and `DFT_DATA19`. Set `OUTPUT_PARENT` to a separate absolute
  directory owned by the current user with mode 0700. Choose unused output
  names. Set `CC`, `FC` and `LIB` to the upstream makefile's compiler commands
  and link flags for the same Open MPI and numerical libraries as Rust.
  Use C common symbols (`-fcommon`), disable link-time optimization and use
  a linker supporting GNU `--wrap`. Record tool versions and build settings.
  For an unoptimized GCC comparison, use `-O0` in both compiler commands
  and export `CARGO_PROFILE_RELEASE_OPT_LEVEL=0` before building. Include
  `-std=gnu11 -fgnu89-inline` in `CC` so GCC emits the upstream definition of
  `Spherical_Bessel2`. Treat each optimization level as a separate test
  configuration.
- Four noncollinear band units request `-O2` in a pragma, also in an `-O0`
  build. GCC then merges the sine and cosine of one argument into `sincos`,
  whose last bit can differ from the two calls. The runner adds
  `-fno-builtin-sin -fno-builtin-cos` to every build of the original and
  records the full command as `original_cc` in `build.json`.

## Choose a build for the next change

- For a new reference on an allocated node with enough memory for both
  builds, add `--parallel` to `build`. The two compilers share the same
  observer objects. The upstream make target keeps its existing ordering.
- For repeated builds from a single checkout, create an empty, dedicated
  Cargo target directory with mode `0700` outside the source trees and
  pair directories. Pass its absolute path with `--target-dir` to each
  `build` command, starting with the first build. To use incremental Rust
  compilation, set `CARGO_INCREMENTAL=1` consistently for the series.
  Cargo decides which dependencies to rebuild. The runner requires a
  fresh link for the executable with the current pair's observers.
- Use a separate target per active job. The runner locks the target until
  the executable is copied. Keep the checkout and toolchain stable and
  use normal file modification times. Start fresh after restoring a source
  snapshot, switching toolchains or replacing libraries. Omit `--target-dir`
  for an isolated build.

## Build and compare in one allocation

Use `cycle` for a paired build followed by a batch. This runs the same
`build` and `run` commands described below. Keep the target directory
dedicated to this checkout and build configuration. For example, prepare
a private target once and run a new comparison with

```sh
target="$OUTPUT_PARENT/cargo"
mkdir -m 700 "$target"
export CARGO_INCREMENTAL=1
python3 -IB tools/regression.py cycle "$OUTPUT_PARENT/initial" "$OPENMX_REFERENCE/work/Methane.dat" \
  --cc="$CC" --fc="$FC" --libs="$LIB" --steps 1 --atol "$ATOL" --rtol "$RTOL" \
  --target-dir "$target" --parallel
```

For a Rust change with the [same reference conditions](#repeat-a-comparison-after-a-rust-change),
run the next cycle in a new output directory with

```sh
python3 -IB tools/regression.py cycle "$OUTPUT_PARENT/next" "$OPENMX_REFERENCE/work/Methane.dat" \
  --cc="$CC" --fc="$FC" --libs="$LIB" --steps 1 --atol "$ATOL" --rtol "$RTOL" \
  --target-dir "$target" --reuse-upstream "$OUTPUT_PARENT/initial"
```

Pass multiple compatible input paths together and use `--workers` for
independent cases. Each cycle keeps its binaries under `pair/` and its
observations under `batch/`. Check the exit status, both records and every
case. The private `timing.json` measures build and batch wall time inside
the allocation. Queueing and transfers are outside this interval.

## Compare five CPU cases

Use the CPU archive's unmodified `work/Methane.dat`, `work/Cdia.dat` and
matching atomic data, including `C_CA19`. Give the input copies, build and
batch separate private directories outside both source trees. The runner
checks both example digests before creating the input directory.

```sh
python3 -IB tools/regression.py cycle "$OUTPUT_PARENT/cpu" \
  --cpu-suite "$OUTPUT_PARENT/inputs" --steps 1 --workers 5 \
  --cc="$CC" --fc="$FC" --libs="$LIB" --parallel --atol 1e-10 --rtol 1e-10
```

The same `--cpu-suite` option works with `run` and an existing pair. Each run
needs a fresh input directory. The suite runs the original examples, isolated
methane with DFT-D3 ZERO and BJ damping, and a spin-polarized methyl radical
at the remaining four methane positions. The methyl input starts with one
unpaired electron. The runner leaves the original convergence criteria in place.

Require `passed` in `batch/summary.json` as well as a successful process exit.
The suite verifies solver, spin and atom count, and checks that both programs
report zero dispersion energy for the original methane and distinct nonzero
contributions for the two damping options. The SCF comparison still applies to
all recorded fields. Each `final_UvdW` pair lists OpenMX first and Rust second.

## Check common functions and DFT-D3 tables

Use the same CPU build settings and an allocated host with enough process
stack space for the automatic DFT-D3 arrays. Keep MPI startup messages out
of the observation streams. The runner preserves diagnostics on failure.

```sh
python3 -IB tools/regression.py source-local "$OUTPUT_PARENT/units" common d3 \
  --cc="$CC" --libs="$LIB" --target-dir "$target"
```

Select either unit alone to investigate a difference. The two checks share
one build of the Rust library and the original common object. Each program
uses the same observer object in two separate links. Port2Rust checks the
names and positions of function arguments and the coverage of expected cases.
These checks complement the source review and the byte comparison.

Check `summary.json`, then each unit in `results.jsonl`. The default streams
are under `UNIT/upstream/observations.txt` and `UNIT/rust/observations.txt`.
The DFT-D3 driver also runs separate verbose, below-range and above-range
cases. Both invalid inputs must produce the original diagnostic and exit
status. The common driver includes singular arithmetic diagnostics, tests
the defined array interface of `FermiFunc` and uses a one-rank BLACS grid.

## Compare function-level cases

`unit-cases` runs the cases of `tests/Port_unit_harness.c` and of the groups in
`tests/Port_unit_cases.h` with one process each. The header of the driver lists
what each case observes: functions that the compared inputs do not execute, exits
on invalid arguments, and the order of allocations and releases in the
preparation of the cluster solver. The groups call the routines of a unit with
arguments that reach every line that defined arguments can reach. Use the same CPU
build settings as for a paired build.

```sh
python3 -IB tools/regression.py unit-cases "$OUTPUT_PARENT/cases" \
  --cc="$CC" --fc="$FC" --libs="$LIB" --workers "$N" --coverage
```

The command builds the original program once and links the driver against
its objects, without the main function. `Set_Initial_DM.c` and
`TRAN_Calc_SurfGreen_Sanvito.c`, which the makefile target leaves out,
are compiled with the same command. The function of the second one gets the
name under which the Rust library exports it. The same driver objects are linked
against the Rust library with the features `port-test-probes` and
`source-variants`. Both links wrap the same calls.

Some private functions have no caller, and both compilers drop them. `PRIVATE` in
`tools/unit_cases.py` lists those that the driver calls. GCC compiles
their unchanged units with `-fkeep-static-functions`, and `objcopy` gives the
functions the external name `Port_UNIT_FUNCTION`. `rustc` keeps every function of
the library with `-Clink-dead-code`, and the linker defines the same name for the
Rust function.

Each case runs in a directory of its own, both programs at once, so N workers use
2N processes. A case passes if the original ends with exit status 0 and the end
record of that case, and if the exit status, both output streams and every written
file are equal byte for byte.

Check `summary.json`, then each case in `results.jsonl`. The streams are in
`CASE/upstream` and `CASE/rust`. With `--coverage` the original is built so that it
[counts its lines](#measure-the-original-lines-reached-by-a-batch), and `coverage.json`
lists the items of each unit that the matched cases reached. Runs with several ranks
are outside this command.

## Compare stand-alone programs

`programs` compares tools that have their own `main` function. Each case
gives both programs the same files, arguments and answers on standard input.

```sh
python3 -IB tools/regression.py programs "$OUTPUT_PARENT/programs" \
  --cc="$CC" --libs="$LIB" --workers "$N" --coverage \
  --names find_Emin find_Emin2 chi_symmetry DosMain cohp OpticalConductivityMain jx
```

`tools/dos_cases.py` and `tools/jx_cases.py` write the files of the last four
programs. Fixed formulas give every level, population and matrix element, so no
SCF calculation is needed.
Some cases of `DosMain` start the entry in `tests/Port_DosMain.c` in place of the
main function. It reaches the histogram, which main disables, and the
projections. Each projection adds an element of its own stack that OpenMX never
sets. The entry fills that stack with zeros before the call. `find_Emin` and
`find_Emin2` contain a generator of random numbers that they never call. The entry
in `tests/Port_standalone_tools_helpers.c` calls it. `tests/Port_jx.c`
fixes the clock and prints every value that `jx` reduces over its ranks. It can
tell `jx` a rank and a number of ranks, so one process does the share of that rank.

The units of an original program are compiled once with the flags of the
makefile. Cargo builds the Rust program without link-time optimization. A case
passes if the original ends with the stated exit status and writes exactly the
named files, and if the exit status, both output streams and every file are
equal byte for byte. Only the digits of printed run times are masked. Check
`summary.json` and `results.jsonl`, then `coverage.json` for the original lines
that the matched cases reached.

## Compare declarations with the original headers

`headers` turns every declaration of a Rust unit into C and compiles it behind the
preprocessor lines of the original unit. The C compiler then decides whether
each variable, function, type and structure agrees with the declaration that the
unit sees. This includes functions that only their own unit calls, if a header
declares them. Constants must have the type and the exact value of the macro. Every
function that the unit defines must have a Rust body with the same name, the same
number of parameters and the same parameter names.

```sh
python3 -IB tools/regression.py headers "$OUTPUT_PARENT/headers" --cc="$CC" --workers "$N"
```

`results.jsonl` lists the compared names of each unit. A unit that cannot be
compiled fails alone. The headers of LIBERI are left out, because the release does
not contain them. `FURTHER` in `tools/header_cases.py` adds a header that declares a
function of a unit without being included there. `CONTRADICTED` names the two
definitions of the original that disagree with their header. For each original header
`summary.json` gives the number of declared names and the names that no Rust item
states. Explain every missing name before recording a header as compared, for
example a prototype without definition or caller. Include guards and macros with
parameters are listed separately, because they have no Rust item.

## Check the shared input reader

With the same upstream root and output parent, use

```sh
python3 -IB tools/regression.py inputtools "$OUTPUT_PARENT/readers" --kspin --program
```

The existing kSpin test driver exercises parsing, default values, malformed
inputs, block boundaries, nesting and error handling. It compares the full
observation stream byte for byte across both C originals, the shared Rust
module, both kSpin configurations and the main program library. The
`--program` option exercises the file wrappers in `runtime/source/native.rs`.
Use either option separately or omit both for an isolated reader check
without Cargo or MPI. The driver does not exercise the numerical routines.

## Check local ELPA routines

Use an allocated PBS host or Slurm step, GNU Fortran with its default integer
and logical kinds, and the Open MPI compiler wrappers from the build above.
For an unoptimized comparison, keep the Cargo development profile at level 0.

```sh
python3 -IB tools/regression.py elpa-local "$OUTPUT_PARENT/elpa" --cc "$CC" --fc "$FC"
```

This builds the bundled Fortran modules and one Rust library with
`port-test-probes`. Both links use the same observer object. For repeated
checks, pass `--target-dir` with a dedicated Cargo target as described above.
The observer first checks the aligned allocation and release interfaces.
It exercises two alignments, a zero-byte request, two invalid alignments
and an injected allocation failure. It checks the pointer passed to
`free` after each successful allocation. Four precision records include
the compiled kind parameters, the ELPA constants and the bit patterns of
zero, one and minus one for real and complex single and double precision.
Port2Rust checks the coverage of 108 grid cases and 312 real and complex
Householder cases. The runner checks array lengths, the final marker and
byte agreement of both complete streams. Inspect the first difference in
`upstream/observations.txt` and `rust/observations.txt` under the output
directory. The grid cases simulate ownership without MPI communication.

## Check complex arithmetic

Use this check for changes to complex expression translation or the Rust
helpers. Set `OPENMX_REFERENCE` and `OUTPUT_PARENT` as above. In an allocated
PBS job or Slurm step, set `CLANG_PATH` to the absolute path of Clang and
provide GCC and rustc on `PATH`. Run

```sh
python3 -IB tools/regression.py complex "$OUTPUT_PARENT/complex"
```

GCC compiles the original C99 fixture and the copy prepared by the
translator with `-O2 -ffp-contract=off`. The copy calls the Rust arithmetic
helpers. The driver checks the result bits, including signed zero, and
accepts two NaNs regardless of sign or payload. Require a successful exit,
a nonzero case count and zero mismatches. Inspect `observations.txt` for
the operands and form index of a mismatch. Trace that form through
`complex-lowering.json` to the helper.

This isolates the translation of complex arithmetic. The test does not run
C2Rust or an OpenMX calculation. Check affected units separately with
`$openmx-rs-regenerate` and the corresponding numerical comparison.

## Run and inspect a pair

Choose finite, nonnegative `ATOL` and `RTOL` before running. Every floating
field in native units must satisfy
`abs(rust - upstream) <= ATOL + RTOL * abs(upstream)`. The input snapshots
must match byte for byte. Use separate batches for different criteria
or expected MD lengths. For example, run the one-step methane case with

```sh
python3 -IB tools/regression.py build "$OUTPUT_PARENT/pair" --cc="$CC" --fc="$FC" --libs="$LIB"
python3 -IB tools/regression.py run "$OUTPUT_PARENT/batch" "$OPENMX_REFERENCE/work/Methane.dat" \
  --upstream "$OUTPUT_PARENT/pair/upstream" --rust "$OUTPUT_PARENT/pair/rust" \
  --steps 1 --atol "$ATOL" --rtol "$RTOL"
```

Pass more input paths together after the first input to run a batch.
For independent cases on an allocated compute node, use `--workers N`
to run up to N cases concurrently. Each case runs OpenMX and Rust at the
same time with one MPI process and one thread each, so N cases use 2N
processes. Choose N to fit the CPU and memory available on that node. The
default is one case at a time. With `--reuse-upstream` a case first checks the
saved OpenMX observation and then runs Rust alone.

With `--ranks R` each program starts R MPI processes, and N cases use 2NR
processes. `--launcher` names the command that starts them on this system, for
example `--launcher='mpirun --bind-to none -np'`. R, the program and its
arguments follow it. If several cases share a node, the launcher must not bind
the ranks of each program to the same cores. `coverage` takes the same option.
Every rank writes its own input and SCF streams, named with a `.rankK` suffix.
The comparison pairs the streams of the same rank and requires the same steps on
every rank. At each MD step the ranks together must own every atom once. Only
the first rank records the cluster eigenvalues and the final geometry, forces,
stress and energies. The geometry observer and the CPU suite need one rank.
The numbered directories and the final report follow the input order.
During execution, Port2Rust sends each completed case to the writer immediately.
The writer flushes each row of `results.jsonl` and restores input order before
checking the batch. For an interrupted run, identify each row by its case key.
Keep the directory on persistent storage and verify the recorded input and
build identities before selecting missing or failed cases. A partial file
without a passing `summary.json` cannot establish a passing batch.

Match the binary digests in `build.json` and `configuration.json`. Check every row
of `results.jsonl`. A failed case gives the batch a nonzero exit status.
Inspect its numbered directories for both run logs and the first divergent
field. Missing observations, non-finite values, incomplete steps, a different
iteration sequence or failure to converge invalidate the comparison.
Replay an SCF comparison with the same limits using

```sh
python3 -IB tools/compare_scf.py "$OUTPUT_PARENT/batch/1/upstream/scf.snapshot" \
  "$OUTPUT_PARENT/batch/1/rust/scf.snapshot" --atol "$ATOL" --rtol "$RTOL"
```

Replay alone cannot establish input identity, normal exit or the requested
step count. Report the tested revision, configuration, input and data
digests, criteria, observed differences and remaining gaps. Keep the
reference independent. Only a documented whole-unit comparison supports
a verified entry in `$openmx-rs-progress`.

## Compare every written file

`files` runs both programs of a pair on each input and compares the exit status,
both output streams, the streams of the input and SCF observers and every written
file byte for byte. It needs no tolerance and no convergence, so a few SCF steps of
an input are enough to compare the output of an option.

```sh
python3 -IB tools/regression.py build "$OUTPUT_PARENT/pair" --cc="$CC" --fc="$FC" --libs="$LIB" --coverage
python3 -IB tools/regression.py files "$OUTPUT_PARENT/whole" "$OUTPUT_PARENT/pair" "$INPUTS"/*.dat \
  --workers "$N" --coverage
```

OpenMX prints run times and the date, and it writes some array elements that it
never sets. Every pair therefore links `tests/Port_repeatable.c`. This command sets
`PORT_REPEATABLE`, and each reading of the clock then advances a counter, the date is
fixed and new memory holds zeros in both programs. `--memory BYTE` gives every byte of new
memory another value. A loop that clears an array then cannot be missing in the port without
effect. Without the variable the object passes every call on to the real function.

An input passes if the original ends with status 0 and its message of a normal end and if the
Rust program leaves the same files, directories and modes. The observers must have recorded the
input and the SCF steps of the original, and all recorded numbers must be finite. One copy of
the files stays in `CASE/upstream/files`, or none with `--discard`. If the outcomes differ, the
files of the Rust program stay in `CASE/rust/files`.

N workers use 2N processes. `--ranks` and `--launcher` work as for `run`, and every rank has
output streams of its own. `--coverage` needs a pair
that was built with the same option. The Rust program is then compared with the
[instrumented original](#measure-the-original-lines-reached-by-a-batch), and the lines of
every matched case count for `coverage.json`.

A run also finds the files and links in the directory with the name of its input, here
`INPUTS/NAME` for `INPUTS/NAME.dat`. It looks for the commands that it starts first in
`INPUTS/NAME/commands`. A line `Port.Arguments` in the input replaces the command line
`NAME.dat -nt 1`, and `INPUT` stands there for the name of the input. OpenMX starts itself again
in some modes. Every process goes through `./openmx`, which is `tests/Port_run.sh`. The script
notes the exit status and the arguments of each process in `ends.txt`, and the comparison
covers this file like all others.

Use `--after BATCH` for inputs that continue from the files of earlier runs. The command
copies the restart directory named by `scf.restart.filename` or `System.Name` and the files
named by `NEGF.filename.hks.l` and `NEGF.filename.hks.r` from the matched case that wrote
them. `restarts` prepares such inputs from the methane example and the methyl
radical: unchanged systems, a removed neighbor, another basis, a Coulomb cutoff,
spin-orbit coupling with and without DFT+U, and noncollinear runs that start
from collinear files.

```sh
python3 -IB tools/regression.py restarts "$OUTPUT_PARENT/restarts"
python3 -IB tools/regression.py files "$OUTPUT_PARENT/first" "$OUTPUT_PARENT/pair" \
  "$OUTPUT_PARENT"/restarts/first/*.dat --workers "$N"
python3 -IB tools/regression.py files "$OUTPUT_PARENT/second" "$OUTPUT_PARENT/pair" \
  "$OUTPUT_PARENT"/restarts/second/*.dat --after "$OUTPUT_PARENT/first" --workers "$N"
```

`examples OUTPUT --atoms N` prepares the example inputs of the CPU release with at most N
atoms in the same two stages. `LIMITS` in `tools/input_cases.py` cuts their numbers of
steps, cutoff energies, grids and k-points and lets the mixing schemes and optimizers start
earlier. The atoms, the basis and all options stay as they are.

`settings OUTPUT INPUT ...` copies each input once for every value of every keyword and puts
the new line at the top, where OpenMX finds it first. The keywords and the names of their
choices come from the calls in the original `Input_std.c`, `TRAN_Input_std.c`,
`TRAN_Main_Analysis.c`, `neb.c` and `neb_check.c`. A choice gets each of its names and the
name `unlisted`, which OpenMX refuses. A logical keyword gets both values, an
integer `-1` to `3` and a real number `-1.0` and `0.0`. Further copies change one block of the
input. The block is missing, lacks its last row or its end, starts at another number, or gives the
atoms their initial up and down electrons in the other order. `--groups` selects keywords and
blocks by their first words, for example `CWF` for an input that constructs closest Wannier
functions or `scf.Hubbard`. OpenMX
refuses some of these inputs. With `--stops`, `files` also compares an input at which OpenMX
ends itself with a status below 128 and without its message of a normal end. The entry
`stopped` of such a case in `results.jsonl` is its last message. A signal still fails it.

```sh
python3 -IB tools/regression.py settings "$OUTPUT_PARENT/settings" Methane.dat Cdia.dat
python3 -IB tools/regression.py files "$OUTPUT_PARENT/changed" "$OUTPUT_PARENT/pair" \
  "$OUTPUT_PARENT"/settings/*.dat --stops --workers "$N"
```

`blocked OUTPUT BATCH` prepares the messages for files that OpenMX cannot open. For every
matched case of the batch and every file of its run it writes a copy of the input, and beside
the copy a link into a missing directory takes the place of that file. The file can then
neither be read nor written. The input itself, the commands of the run and the streams of the
observers stay as they are. `--names` limits the inputs.

```sh
python3 -IB tools/regression.py blocked "$OUTPUT_PARENT/blocked" "$OUTPUT_PARENT/whole" --names Methane.dat
python3 -IB tools/regression.py files "$OUTPUT_PARENT/unopened" "$OUTPUT_PARENT/pair" \
  "$OUTPUT_PARENT"/blocked/*.dat --stops --workers "$N"
```

`modes OUTPUT INPUT ...` prepares the runs that the command line of OpenMX selects: `-maketest`
and `-runtest` for every folder of examples, `-forcetest` and `-stresstest` for each selection of
energy terms, `-mltest`, `-show`, and command lines that OpenMX refuses. The inputs are examples
with the names that `examples` gives them, so `input_example-Methane.dat` belongs to `-runtest`.
Name one or two small examples for each folder. `-runtest` compares them with the results that
the release stores. For `-mltest`, the case brings a `ps` with a fixed output, because the sizes of
the two programs differ.

```sh
python3 -IB tools/regression.py modes "$OUTPUT_PARENT/modes" "$OUTPUT_PARENT"/examples/first/{input,force,ml}_example-Methane.dat
python3 -IB tools/regression.py files "$OUTPUT_PARENT/called" "$OUTPUT_PARENT/pair" \
  "$OUTPUT_PARENT"/modes/*.dat --stops --workers "$N"
```

The release contains eleven source units that no rule of its makefile builds, for example
`Occupation_Number_LDA_U-2.c`. `build --variants` links them into both programs besides the built
units, under names of their own, and a run uses one of them if its input has the keyword
`Port.Source.Variant`. The same keyword selects one of seven units that are built but that
nothing calls any more, for example `Cluster_DFT_Dosout.c`, and functions of ten other units
that nothing calls, for example `Mixing_H:Pulay_Mixing_H_MultiSecant`. A run calls such a function
in place of the built one where a comment of the unit still holds the call, and behind a built
function of the unit otherwise. `tests/Port_source_variants_observer.c` says for each function
where it runs, what it gets there and what of its results the run prints. `variants` copies each
input once for each named choice and puts this keyword at the top. Such copies can be the inputs of
`settings` or `blocked` like any others.

```sh
python3 -IB tools/regression.py build "$OUTPUT_PARENT/pair" --cc="$CC" --fc="$FC" --libs="$LIB" --coverage --variants
python3 -IB tools/regression.py variants "$OUTPUT_PARENT/chosen" "$INPUTS"/*.dat \
  --names Occupation_Number_LDA_U-0 Occupation_Number_LDA_U-2
python3 -IB tools/regression.py settings "$OUTPUT_PARENT/hubbard" "$OUTPUT_PARENT"/chosen/*.dat --groups scf.Hubbard scf.dc
python3 -IB tools/regression.py files "$OUTPUT_PARENT/alternative" "$OUTPUT_PARENT/pair" \
  "$OUTPUT_PARENT"/hubbard/*.dat --stops --workers "$N" --coverage
```

`tests/Port_source_variants_observer.c` passes the calls of the built function to the unit and prints
what the unit returns. `entries` in `results.jsonl` counts these calls, and a normal end without one
fails the case. Select one LNO function per run. The two `Cluster_DFT_Col` grid probes
require a single MPI process because they read all occupied states from the local eigenvectors.
The `mixing_occupation` probe requires collinear or unpolarized spin, and the `init` probes
require a positive pole count. An ineligible call leaves the entry count unchanged.
A part after a colon, for example
`Embedded_GFM:coupling`, gives the unit a state that no input reaches. The file explains each part.
Four of these units do not compile or link with the release: `Cluster_DFT_OptOrb.c`,
`Embedded_GFM.c`, `TRAN_Band.c` and `Unfolding_Bands.c.c` call or define a function with other
parameters or call one that no unit defines. The C compiler gets a copy of them with every
original line. Only the lines with such a callee or with the header that contradicts the unit
differ, and one loop of `Unfolding_Bands.c.c` whose index the workers share stands behind
`omp critical`. The observer supplies the callees for both programs.

`--start-within SECONDS` lets a long batch end before its allocation does. An input whose turn
comes later is recorded as not started and needs another batch. The summary and
`coverage.json` then describe the inputs that ran.

## Compare stress and geometry optimization

`mechanics` writes five inputs derived from the two CPU examples into a new
private directory. `Distorted.dat`, `Crystal.dat` and `Spin.dat` request the
stress tensor for a distorted methane with DFT-D3, a diamond cell with one
displaced atom and the methyl radical. `Opt.dat` and `Relax.dat` run
`MD.Type Opt` on methane for three steps and for up to 40 steps.

```sh
python3 -IB tools/regression.py mechanics "$OUTPUT_PARENT/mechanics"
python3 -IB tools/regression.py run "$OUTPUT_PARENT/stress" \
  "$OUTPUT_PARENT"/mechanics/{Distorted,Crystal,Spin}.dat --steps 1 --workers 3 \
  --upstream "$OUTPUT_PARENT/pair/upstream" --rust "$OUTPUT_PARENT/pair/rust" --atol "$ATOL" --rtol "$RTOL"
python3 -IB tools/regression.py run "$OUTPUT_PARENT/opt" "$OUTPUT_PARENT/mechanics/Opt.dat" \
  --optimization --steps 3 \
  --upstream "$OUTPUT_PARENT/pair/upstream" --rust "$OUTPUT_PARENT/pair/rust" --atol "$ATOL" --rtol "$RTOL"
python3 -IB tools/regression.py run "$OUTPUT_PARENT/relax" "$OUTPUT_PARENT/mechanics/Relax.dat" \
  --until-converged \
  --upstream "$OUTPUT_PARENT/pair/upstream" --rust "$OUTPUT_PARENT/pair/rust" --atol "$ATOL" --rtol "$RTOL"
```

With `--optimization`, a third observer wraps `MD_pac`. For every step it
records the maximum force, the step scale, the energy history, each
displacement and the unchanged gradient. The comparison applies the same
tolerances and also requires the same convergence decision, the same moved
steps and no movement on fixed axes or at termination. `--until-converged`
includes these checks and requires both programs to meet the force
criterion within the input's iteration limit. The observer accepts only a
new single-rank `MD.Type Opt` run that reads no restart file.

For other optimizers and molecular dynamics, replace `--steps N` with
`--original-steps`. Both programs then run the unchanged input to its end.
The SCF observer compares the cell, positions, forces, stress and energies
of every step that OpenMX completes, and the row records their number.

## Measure the original lines reached by a batch

`build --coverage` adds a third program to a pair: OpenMX from the same sources, compiled
with the flags of the pair and GCC's `--coverage` option. GCC marks the functions that it
outlines for OpenMP regions as artificial, and gcov leaves such functions out of its report.
For both static and measured reports the tools clear this mark in a report-local copy of
each affected note. Unchanged notes are linked. The build can remain read-only, and the
lines of a region are counted like all others.

Several units of ELPA include one Fortran template. Each function made from
it has its own lines in the count, and a template is `complete` only if every one of these
functions reached them. If two of them start at different lines of the template, gcov gives
only their sum.

The counters of all matched runs are added with `gcov-tool merge`, and `gcov` reads the
sum once. Both tools must belong to the compiler that built the pair.

`coverage` replays the matched inputs of the given batches with this program and one
process. Each instrumented run must reproduce the recorded reference snapshots, and the
saved pair must still agree, before its counters count.

```sh
python3 -IB tools/regression.py coverage "$OUTPUT_PARENT/lines" "$OUTPUT_PARENT/pair" \
  "$OUTPUT_PARENT/batch" "$OUTPUT_PARENT/stress" --workers "$N"
```

The pair and all batches must share their sources, binaries and data. A
case counts by its own comparison. Cases that differed are left out and
listed as `skipped` in `configuration.json`, and so is every case of a
batch whose check of the whole batch failed. `coverage.json` gives for each
upstream unit the numbers of executable lines, branch outcomes and
functions, the numbers reached by passing replays, and the `missing`,
`partial`, `failed_only` and `unexpected` items. A unit is `complete` only if every
replay passed and together they reached every item. The counts describe runs
with one worker in each OpenMP team. The report describes the comparisons and
leaves `SOURCES.tsv` unchanged.

A line counts as reached as soon as one of its statements ran. The lines in `partial` hold
another statement that never did, for example the second one of `if (x<0.0) return 0.0;` if the
condition was never true. gcov marks them with an asterisk. Treat such a statement like an
unreached line: compare it with a further case, or name it in the record of the unit.

`remaining` combines the records of several batches with the same static items. It ranks the
units without a recorded comparison by the lines that no matched case reached. The columns are
the number of these lines, the number of lines that ran only in part, the upstream lines of the
unit, their running sum and the numbers of both kinds of lines, separated by an asterisk. With
`--units` it prints these lines of the named upstream files and marks the second kind with an
asterisk.

```sh
python3 -IB tools/regression.py remaining "$OUTPUT_PARENT"/*/coverage.json
python3 -IB tools/regression.py remaining "$OUTPUT_PARENT"/*/coverage.json --units source/FT_PAO.c
```

## Compare OpenMP routines with several team sizes

`teams` links one probe from `tests/` into both programs and stops each run
after the first real call of the selected routine returns. The input prefix
before that call runs with one thread, except for `truncation`, which runs
its whole prefix with the requested team.

```sh
python3 -IB tools/regression.py teams "$OUTPUT_PARENT/teams" \
  "$OUTPUT_PARENT"/mechanics/{Distorted,Spin}.dat --names Force Stress Total_Energy truncation \
  --threads 1 2 4 --workers "$N" --cc="$CC" --fc="$FC" --libs="$LIB"
```

Each probe has its own pair under `NAME-pair` and its results under `NAME`.
The first pair compiles the original objects and later pairs link them
again with their own probe. `Stress` needs inputs that request the stress
tensor. The two record streams of a case must agree byte for byte,
including signed zeros. Only the second record of `Set_OLP_Kin`, which holds
the clock counters of each program, is checked against the observed number
of pairs instead. The comparison also checks the record grammar, the team
and worker sequence and the totals in the final record.

In three regions the original `Stress` and `Total_Energy` leave the loop
index `i` shared among the workers. `SHARED_LOOPS` in `tools/team_probes.py`
lists these loops. The port runs each of them one worker at a time. For
these two probes the reference is therefore a second original build,
`upstream-synchronized`, whose only change is a named critical section
around the same loops. The build fails unless only the object of that
unit changed and it enters the named section. The port must match this
control at every team size. The unmodified original must match with one
worker. With larger teams each row records in `original_matched` whether
it agreed and in `original_race` how it differed. This outcome does not
decide the case. Report such rows as a property of the original, not as
agreement with it.

`Set_OLP_Kin` accepts only `--threads 1`: neighboring pairs of the original
can add to the same per-atom clock.

## Compare the BoltzTraP converters

`trap-probes` checks the digests of `work/MX_TRAP.sh`, `work/MX_TRAP2.sh` and
their copies under `work/work4.0`, builds the two Rust converters and runs
each pair on the three band outputs shipped in `work/input_example` and on
variants of them. The variants reach the optional lattice, unit and
temperature forms of each spin branch, the odd last index of the
noncollinear branch and the rejection of an invalid name.

```sh
python3 -IB tools/regression.py trap-probes "$OUTPUT_PARENT/trap" --workers "$N"
```

Each script runs with `/bin/bash` in its own directory with a fixed
environment. The products, messages and diagnostics must be identical. Only
the order of the progress lines of the eight background workers may differ.
In the spin-polarized branch of `MX_TRAP.sh`, one `rm` warning about a
missing energy file of each spin is removed from both diagnostics before
they are compared.
`MX_TRAP2.sh` can fail when its asynchronous `rm` and `touch` of one file
run in the other order. The runner records this as `original_race` and
repeats the unchanged script with the `touch` finished first.

After a case agrees, the runner repeats the original script with `-x` and
`BASH_XTRACEFD`. The traced run must reproduce the compared run. Its trace
names the script rows whose commands were executed. `coverage.json` then
reports for each script the number of command rows, the number reached by
agreeing cases and the `missing` and `unexpected` rows. The classification
accepts a script only if each row holds one pipeline, one `if` or `for`
head or one block keyword, so that a traced row means that all of its
commands ran.

## Repeat a comparison after a Rust change

Keep the first pair and batch in private, read-only use. On the same
machine type with unchanged compilers, MPI, numerical libraries and data,
reuse the independent OpenMX artifacts in fresh output directories.
Use the same trusted, self-contained inputs in the same order.

```sh
python3 -IB tools/regression.py build "$OUTPUT_PARENT/next-pair" \
  --cc="$CC" --fc="$FC" --libs="$LIB" --reuse-upstream "$OUTPUT_PARENT/pair"
python3 -IB tools/regression.py run "$OUTPUT_PARENT/next-batch" "$OPENMX_REFERENCE/work/Methane.dat" \
  --upstream "$OUTPUT_PARENT/next-pair/upstream" --rust "$OUTPUT_PARENT/next-pair/rust" \
  --steps 1 --atol "$ATOL" --rtol "$RTOL" --reuse-upstream "$OUTPUT_PARENT/batch"
```

- `build` checks the reference sources, build arguments and hashes of
  freshly compiled observers before copying the verified OpenMX binary.
  Cargo builds the current Rust executable. With a saved reference,
  `--parallel` has no second build to start.
- `run` checks the OpenMX binary, data inventory, step count, input names
  and contents, and hashes of the original log and snapshots. It looks up
  each case by its original number, even in an interrupted journal. Duplicate
  numbers invalidate the journal and a missing case fails reuse. It checks
  normal termination and input completeness again, runs Rust and compares
  every SCF event using the current tolerances. A previous Rust failure can
  still leave a usable, complete OpenMX observation.
- Inspect `upstream_reused` in both records. Both commands check the runner,
  source inventory, architecture and selected environment settings.
  They cannot detect all changes to libraries replaced in place or to
  external files outside the recorded inputs. Omit the corresponding
  option for a fresh reference when dependencies change, the record is
  missing or incompatible, or the goal is to verify reproducibility.
