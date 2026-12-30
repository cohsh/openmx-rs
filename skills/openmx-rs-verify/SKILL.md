---
name: openmx-rs-verify
description: Run openmx-rs regressions for input readers, local ELPA kernels and C99 complex arithmetic, build observed OpenMX and Rust executables, compare SCF iterations and forces, or diagnose a numerical discrepancy.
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
  computed. Solver 12 has no final event in this observer format.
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
to run up to N cases concurrently. Choose N to fit the CPU and memory
available on that node. The default is one case at a time. Each case still
runs OpenMX and Rust in sequence with one MPI process and one thread each.
The numbered directories and results follow the input order.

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
  and contents, and hashes of the original log and snapshots. It checks
  normal termination and input completeness again, runs Rust and compares
  every SCF event using the current tolerances. A previous Rust failure can
  still leave a usable, complete OpenMX observation.
- Inspect `upstream_reused` in both records. Both commands check the runner,
  source inventory, architecture and selected environment settings.
  They cannot detect all changes to libraries replaced in place or to
  external files outside the recorded inputs. Omit the corresponding
  option for a fresh reference when dependencies change, the record is
  missing or incompatible, or the goal is to verify reproducibility.
