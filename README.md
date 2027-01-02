# openmx-rs

An unofficial Rust port of the [OpenMX](https://www.openmx-square.org/) 4.0 CPU code with the [4.0.1 patch](https://www.openmx-square.org/bugfixed/26May08/README.txt). The `openmx` executable runs electronic structure calculations. This independent project also provides analysis tools, file converters and the source translator.

**Pre-release.** Some features remain incomplete. Unsupported code paths can terminate a calculation. Check results against the upstream program before relying on them.

## Porting progress

<!-- porting-progress:start -->

**499 of 499 units implemented (100.00%).** Of these, 378 have passed whole-unit comparisons with OpenMX. 0 units are partially ported.

**48.80%** of upstream lines (271,117 of 555,529) belong to source units recorded as fully checked against OpenMX.

| Source status | Units | Upstream lines | Share of lines |
| --- | ---: | ---: | ---: |
| Verified against OpenMX | 378 | 271,117 | 48.80% |
| Ported, awaiting checks | 121 | 284,412 | 51.20% |
| Partially ported | 0 | 0 | 0.00% |
| Not started | 0 | 0 | 0.00% |

A Rust counterpart exists for all 499 tracked units (100.00% by upstream line count).

Inventory as of 2027-01-02.

<!-- porting-progress:end -->

Each [upstream file](SOURCES.tsv) counts once, including headers and scripts. Its weight is its original line count, including comments, blank lines and data tables. A file counts as verified only if the porting record shows a whole-unit comparison against OpenMX for the tested inputs and configuration.

The implementation count combines verified units and completed ports awaiting comparison. A completed port covers the original operations in the CPU build. It can still contain numerical errors. See the [implementation review](BUILD.md#cpu-implementation-review) for the scope of these checks. The figures do not predict the fraction of supported calculations or the effort remaining.

## Which calculations have been checked?

All areas below have Rust implementations. The linked comparisons cover specific inputs and configurations. Check the limits before choosing a workflow. For the [ordinary release builds](BUILD.md#release-build-reproducibility), all 12 single-thread comparisons matched at printed precision. With four threads, 7 of 12 SCF histories differed. Both programs showed variation between runs. Start with one thread per rank.

| Area | Agreement with OpenMX | Limits |
| --- | --- | --- |
| Molecular and crystal SCF | [Methane, methyl and diamond](BUILD.md#five-cpu-cases) | Selected cluster and band inputs |
| Magnetism and spin–orbit coupling | [Spin-polarized methyl](BUILD.md#five-cpu-cases), [spinor Hamiltonian and noncollinear lead data](BUILD.md#distributed-grid-and-energy-files) | No general noncollinear SCF or SOC validation |
| Bands and DOS | [Diamond band energies, DOS and Fermi-surface files](BUILD.md#five-cpu-cases) | One crystal and grid |
| Geometry optimization | [Displaced methane to the force criterion](BUILD.md#geometry-optimization-and-dynamics) | One optimizer, one rank |
| Molecular dynamics | [NVE and five NVT methods](BUILD.md#geometry-optimization-and-dynamics) | Four steps per trajectory |
| Transport | [Lead input, grid and restart files](BUILD.md#distributed-grid-and-energy-files) | Transmission remains open |
| Wannier functions | [Population analysis on one and three ranks](BUILD.md#distributed-wannier-population-analysis) | [Discrepancies in localized Wannier runs](BUILD.md#cluster-and-band-matrix-distribution) |
| Restarts | [Mixing history](BUILD.md#density-mixing) and [lead readback](BUILD.md#distributed-grid-and-energy-files) | Continuation of arbitrary trajectories remains open |
| MPI and OpenMP | [SCF on two and four ranks](BUILD.md#cpu-stress-tensor), [atomic density with up to four threads](BUILD.md#atomic-density-grid) | Full hybrid runs and race freedom remain open |

## Build and check

Use Linux on x86-64 with a Rust toolchain supporting edition 2024. The main program requires Open MPI with Fortran 2008 bindings, FFTW3, ScaLAPACK with BLACS, LAPACK, BLAS and the GNU Fortran and OpenMP runtimes. Check the [link settings and prerequisites](BUILD.md) before building.

```sh
cargo build --locked --offline --features source-program --bin openmx
cargo test --locked --offline --test Port_link
cargo test --locked --offline --features source-program --test source_public -- --test-threads=1
```

The first command builds `target/debug/openmx` directly from the supplied Rust sources. For a first run, use `work/Methane.dat` from the upstream CPU distribution. Obtain the matching basis sets and pseudopotentials separately, check the input's data path and run the executable with `Methane.dat -nt 1` in a fresh directory. Start with one MPI process and one OpenMP thread.

For a numerical comparison, use the same input and atomic data in two separate directories. Check SCF convergence before comparing total energies and the force on each atom. Parallel configurations require separate validation.

## Repository guide

- [Build and verification](BUILD.md) covers optimized builds, test scope and optional dependencies.
- [Executable targets](TARGETS.md) lists each program, Cargo feature and entry point.
- [Source regeneration](tools/source_graph/README.md) describes the conversion rules, C2Rust patch and Rust parsers. The generation plan covers part of the port. A full regeneration of this snapshot has not been verified.
- [Changes from upstream](CHANGES.md) records modifications and dates. The numerical code retains raw interfaces, shared state and original indexing conventions.

## Port2Rust development dependency

Use Python 3.12 or later in a dedicated tool environment for SCF comparisons, progress summaries and scheduling generated targets. Follow the [offline setup](https://github.com/cohsh/port2rust/blob/316d8a96e5660cfdcdd318785407ed4bfa09ec71/docs/dependency.md) using [Port2Rust 0.3.7](https://github.com/cohsh/port2rust/tree/316d8a96e5660cfdcdd318785407ed4bfa09ec71) and the archive SHA-256 in [the pin](tools/port2rust_pin.py). Activate the prepared environment before running the Python tools. A missing or mismatched archive stops the affected check. Ordinary Cargo builds and program execution do not need this dependency.

Use the [shared porting guide](https://github.com/cohsh/port2rust/blob/main/skills/port2rust/SKILL.md) with the project guides below. Follow the [feedback and release procedure](https://github.com/cohsh/port2rust/blob/main/docs/feedback.md) for reusable improvements. Check for updates at release checkpoints. Keep active runs on their verified pins.

## Porting workflow

Use [Port2Rust investigation priorities](https://github.com/cohsh/port2rust/blob/main/docs/planning.md#prioritize-investigations) with confirmed dependencies. Check shared state and callers before deferring a local discrepancy. Keep the failed comparison and its dependent groups open while independent checks proceed.

Run the tools from the repository root with Python 3.12 or later. The guides work independently of any agent.

| Guide | Starting point |
| --- | --- |
| [Choose a unit and inspect dependencies](skills/openmx-rs-plan/SKILL.md) | `python3 -IB tools/source_graph/port_plan.py source/DFT.c` |
| [Translate C to Rust and diagnose generation errors](skills/openmx-rs-regenerate/SKILL.md) | `python3 -IB tools/source_graph/regenerate.py --list` |
| [Test and compare with OpenMX](skills/openmx-rs-verify/SKILL.md) | `python3 -IB tools/regression.py check` |
| [Record reviews and refresh the table](skills/openmx-rs-progress/SKILL.md) | `python3 -IB tools/update_progress.py --check` |

To enable the four skills in Codex, create checkout-local links and verify them with

```sh
python3 -IB tools/register_skills.py
python3 -IB tools/register_skills.py --check
```

Keep the local links under `.agents/skills/` out of commits. Base changes on this public port and the identified upstream sources. Preserve third-party notices, document changes in English and keep external data and raw test results outside the repository.

## License

The openmx-rs project as a whole and its original contributions are licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`).

Third-party components retain their own copyright notices and license terms. See [NOTICE.md](NOTICE.md) for those terms and [CHANGES.md](CHANGES.md) for the modifications and their dates.
