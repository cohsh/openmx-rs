"""Connect the six original analysis-utility bodies into their Rust target.

The steps of unit_connection.py. polB, calB and Z2FH resolve the original
read_scfout.h globals to the reused reader's single C symbol owner, as the
original executables link read_scfout.o. Every other original global and
function of these six separate executables keeps its original name with Rust
module linkage, so the programs can share one crate without unrelated C export
aliases. No original OpenMX numerical object is linked by the resulting package.
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from analysis_identifiers import restore
from unit_connection import Crate, arguments, generated_units, reused_unit, write_connection

UNITS = ('polB', 'calB', 'Z2FH', 'esp', 'analysis_cwf_col', 'analysis_cwf_noncol')
READER_UNITS = ('polB', 'calB', 'Z2FH')
# Units with original functions that no original main reaches; their optional
# forwarding probes live in runtime/analysis/<unit>/port_test_probe.rs.
PROBED_UNITS = ('polB', 'calB', 'Z2FH', 'esp')


def main():
    args = arguments(__doc__)
    rows = generated_units(args.generation, UNITS)
    crate = Crate(args, 'runtime/analysis', UNITS)
    reused = dict(read_scfout=reused_unit('read_scfout'), Inputtools=reused_unit('Inputtools'))
    assert not reused['Inputtools']['owned_globals']
    records = dict(crate.executables(rows, restore, reused['read_scfout'], READER_UNITS, PROBED_UNITS))
    write_connection(args.output, units=records, reused=reused, numerical_acceptance=False)


if __name__ == '__main__':
    main()
