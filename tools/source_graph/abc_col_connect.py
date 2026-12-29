"""Connect the six original abc_col programs into their Rust target.

The steps of unit_connection.py. source/abc_col-v1.c ... abc_col-v6.c each have their own main and share the names of
functions and globals, so each keeps them in a module of its own. The globals of read_scfout.h belong to the reused
reader, as an original program links read_scfout.o. The files keep the stems of the originals, which are no Rust
identifiers; runtime/abc_col/lib.rs names their modules abc_col_v1 ... abc_col_v6.
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from abc_col_identifiers import restore
from unit_connection import Crate, arguments, generated_units, reused_unit, write_connection

UNITS = tuple(f'abc_col-v{version}' for version in range(1, 7))


def main():
    args = arguments(__doc__)
    # abc_col_identifiers.py restores the one scope that the frontend leaves out in v5 and in v6.
    rows = generated_units(args.generation, UNITS, gaps=UNITS[4:])
    crate, reader = Crate(args, 'runtime/abc_col', UNITS), reused_unit('read_scfout')
    records = dict(crate.executables(
        rows, lambda name, *texts: restore(name, *texts, rows[name]['details']['unrestored']), reader, UNITS, ()))
    write_connection(args.output, units=records, reused=dict(read_scfout=reader), numerical_acceptance=False)


if __name__ == '__main__':
    main()
