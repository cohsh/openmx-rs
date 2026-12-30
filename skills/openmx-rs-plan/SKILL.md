---
name: openmx-rs-plan
description: Select the next openmx-rs porting task or trace an upstream file to its Rust implementations, callers, shared state and regeneration scope.
---

# Plan an OpenMX porting task

Use the [shared Port2Rust workflow](../../README.md#port2rust-development-dependency) for work selection and the project planner for source ownership and selector expansion.

Run the read-only planner from the repository root with Python 3.12 or later.
It uses the checked-in sources and needs no OpenMX installation.

```sh
python3 -IB tools/source_graph/port_plan.py --status partially_ported
python3 -IB tools/source_graph/port_plan.py --status ported_unverified
python3 -IB tools/source_graph/port_plan.py source/DFT.c
python3 -IB tools/source_graph/port_plan.py source/DFT.c source/Force.c source/OutData.c
```

Plan related changes together. With several distinct input paths, the report
lists their metadata in `units` in first-request order. It scans the mapped
Rust files once for the combined `dependency_candidates` and computes one
`regeneration` plan. Review `additional_inputs` and pass the combined
`selectors` to a single regeneration run. A shared Rust output can still
require separate comparisons against each upstream input. A single distinct
path keeps its metadata at the top level.

1. Start with the requested behavior. If the choice is open, prioritize a blocker on a real input path or a shared dependency. Use [TARGETS.md](../../TARGETS.md) to find the entry point and Cargo features. For example, trace an SCF calculation from `openmx` through `DFT` to the energy and forces.
2. Select the exact `upstream_file` from [SOURCES.tsv](../../SOURCES.tsv). The planner's `--status` output groups repeated rows by upstream path. The JSON report lists all `local_files` and other `shared_inputs` mapped to them. Check the source digest and applicable [notices](../../NOTICE.md) before adapting code.
3. Follow `dependency_candidates` in the Rust sources. Call lines show the first matching direct call. Check conditional compilation, linkage and indirect calls in the target. Inspect `shared_globals` and `overlapping_exports` for common implementations. Confirm that the operations and state agree before consolidating copies, and keep independent reference checks separate.
4. Review every output in `regeneration.requests`. A selector can affect several inputs. For example, `mpao` selects both `source/mpao.c` and `DFT_DATA19/PAO/mpao.c` along with other utilities. An empty list means the plan has no direct output for those files. Check how the target builds them and whether they affect other generated units.

Report the blocking behavior, affected paths, shared implementation to reuse,
and a comparison that exercises the change. Identify the input, configuration,
observable and acceptance criterion. Use `$openmx-rs-regenerate` for changes
to generated units and `$openmx-rs-verify` for comparison work.
