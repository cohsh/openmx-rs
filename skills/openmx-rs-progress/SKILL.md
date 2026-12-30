---
name: openmx-rs-progress
description: Check OpenMX Rust source coverage, record reviewed unit statuses in SOURCES.tsv, and refresh the README and progress chart.
---

# OpenMX Rust progress

Use the [Port2Rust tool environment and shared guide](../../README.md#port2rust-development-dependency) with these project-specific checks.

## Inspect coverage

Run from the repository root with Python 3.12 or later. For a status request, use read-only commands.

```sh
python3 -IB tools/update_progress.py --check
python3 -IB tools/source_graph/port_plan.py --status ported_unverified
```

Report the inventory date, verified lines over total upstream lines, and the share with a Rust counterpart including partial ports. Each exact `upstream_file` counts once, even when it maps to several Rust files. Report tested features and configurations separately. The chart cannot predict remaining effort.

## Record a review

Use only the public port and the patched CPU release identified in `BUILD.md`. Write public records in English and exclude raw comparison artifacts from commits.

- Keep `unported` for a missing implementation and `partially_ported` for an incomplete unit.
- Use `ported_unverified` for a complete implementation awaiting whole-unit comparison.
- Require recorded agreement with OpenMX for the whole unit on the stated inputs and configuration before assigning `differential_verified`. A successful build, regeneration, or individual calculation alone cannot establish that status.

Set `review_date` to the review date in `YYYY-MM-DD` format, `upstream_file` to the exact path in `SOURCES.tsv`, and `status` to the reviewed decision.

```sh
python3 -IB tools/update_progress.py --write "$review_date" --set-status "$upstream_file" "$status"
python3 -IB tools/update_progress.py --check
```

Repeat `--set-status` in the same command for additional decisions. Omit it to refresh only the figures and date. Inspect the changes to `SOURCES.tsv`, `README.md`, and `porting-progress.svg`. Confirm that all mappings of each reviewed path agree and that unrelated rows, source hashes, and line counts remain unchanged.
