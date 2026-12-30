---
name: openmx-rs-regenerate
description: Translate OpenMX C to Rust, diagnose unsupported C constructs or mismatched generated files, and test changes to the openmx-rs translator and connectors.
---

# Translate OpenMX C to Rust

Use the [Port2Rust tool environment and shared guide](../../README.md#port2rust-development-dependency) with these project-specific checks.

Keep each translation rule in the generator so that a fresh run reproduces the
reviewed Rust files. Ordinary Cargo builds use the checked-in Rust sources.

## Identify the responsible rule

Use the exact upstream path from `$openmx-rs-plan`. Run from the repository
root with Python 3.12 or later. For example, inspect the force calculation with

```sh
python3 -IB tools/source_graph/port_plan.py source/Force.c
python3 -IB tools/source_graph/regenerate.py --list
```

Use `regeneration.selectors` from the first command. Check every expanded
request, including its preprocessor options, connector and shared outputs.
If there are no requests, trace the file's consumers and build rules before
editing. Handwritten sources and indirectly included headers can lack a
direct generation target.

For a new C construct, a failed translation or a change in behavior, use the
[translation rules and examples](references/translation-rules.md) to locate
the first incorrect stage, choose the existing implementation to change and
design a regression. Keep the pinned reference unchanged.

## Reproduce and correct a translation

Follow the [generation guide](../../tools/source_graph/README.md) for the
reference, tools, allocation and private output locations. Use fresh output
directories and the same inputs and settings for each comparison.
Reuse the [checked tool build](../../tools/source_graph/generator_toolchain/README.md#reuse-a-build)
across review status updates. Pass the combined selectors from a single plan
to one command so that each connector runs once when its inputs are ready.

```sh
python3 -IB tools/source_graph/regenerate.py --verify-inputs
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/before" Force
```

1. Save the first failure or difference. Resolve input and toolchain mismatches
   before changing a rule. Keep intermediate files, logs and raw diffs private.
2. Add a small reproducer to the relevant test suite. Correct the rule that
   produced the difference. Express any necessary manual correction there
   so regeneration preserves it. Retain original attribution, identifiers,
   declaration order, scopes, indexing and arithmetic order.
3. Run the [generator tests](../../tools/source_graph/README.md#tests) and
   repeat the comparison in a fresh directory. Expand the selection to all
   affected consumers of a shared rule. Review each changed output.

When all outputs match, skip the write. For an intentional change, follow
the guide's clean-tree and recovery precautions before using `--write`.
For example, after reviewing the force calculation diff, install the update
and repeat the comparison with

```sh
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/update" Force --write
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/after" Force
```

## Decide what passed

Require a successful comparison without `--write`, no failed connectors and
byte equality for every distinct selected output. A write can succeed while
reporting differences against the old checkout. Use `$openmx-rs-verify` for
builds and independent comparisons with OpenMX. Report the tested
configurations, remaining gaps and first unresolved difference separately.
Only a whole-unit comparison supports verified coverage in `$openmx-rs-progress`.
