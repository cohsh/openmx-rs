"""Let an input select a CPU source unit that OpenMX itself never runs, in both programs of a pair.

No rule of the original makefile builds the alternative units, so a pair compiles them besides the others. The former units
are built, but nothing calls them any more.
"""
from concurrent.futures import ThreadPoolExecutor
import re

from exx_units import PROGRAM_UNITS as EXCHANGE, STEP_FUNCTIONS
import input_cases
import regression
from source_variants_connect import PROGRAM_UNITS
from source_variants_identifiers import prepare_frontend
from unit_connection import PROGRAM, module_name


# The function-level cases call the twelfth unit.
NAMES = tuple(unit for unit in PROGRAM_UNITS if unit != 'TRAN_Calc_SurfGreen_Sanvito')
FORMER = ('Cluster_DFT_Dosout', 'Cluster_DFT_Optical', 'Divide_Conquer_Dosout', 'Hamiltonian_Cluster_SO', 'Initial_CntCoes',
          'Population_Analysis_Wannier', 'Set_ContMat_Cluster_LNO')
# The observer that passes the calls of these built functions to the unit that a run selects.
OBSERVER = ('Port_source_variants_observer.c', 'Band_DFT_Col', 'Cluster_DFT_Col', 'Cluster_DFT_Col_LNO',
            'Cluster_DFT_NonCol', 'Cluster_DFT_Optical_ScaLAPACK', 'Divide_Conquer', 'Hamiltonian_Cluster_NC_Hs2',
            'Initial_CntCoes2', 'MPI_Finalize', 'Occupation_Number_LDA_U', 'OutData', 'Population_Analysis_Wannier2',
            'TRAN_Input_std_Atoms', 'Unfolding_Bands')
FEATURES = ('source-test-probes', 'openmx-source/source-variants', 'openmx-source/port-test-tran-band')
# The states behind the colon of a unit, which the observer explains where it makes them.
PARTS = ('constraint', 'coupling', 'exchange', 'orbitals', 'simplified', 'special')
# The keyword that selects a unit. OpenMX passes over a keyword that it does not know.
KEYWORD = 'Port.Source.Variant'


def exported(unit):
    """Every external function of a unit with the name under which the Rust library exports it to the tests."""
    text = (regression.PACKAGE / PROGRAM / f'{unit}.rs').read_text()
    return {name: regression.export_name(unit, name)
            for name in re.findall(rf'\bfn Port_{re.escape(module_name(unit))}_(\w+)\(', text)}


def compile_originals(source, compiler, env):
    """Compile the units beside the others of an original tree, under the names that the Rust library exports.

    The C compiler takes a copy of those that lack a declaration or a callee in the release. It keeps every line, and
    its messages and counters name the original. Two of the units call the exact exchange, which no rule builds either.
    Its two steps need a library that is not in the release. Nothing calls them, so the linker gives them no address.
    """
    prepared = source / 'Port_prepared'
    prepared.mkdir(mode=0o700)

    def compile_unit(unit):
        path = source / f'{unit}.c'
        made = prepare_frontend(unit, path.read_bytes(), prepared, hide=False)
        copy = made['translation_source']
        if copy:
            copy.write_bytes(f'#line 1 "{path}"\n'.encode() + made['active_data'])
        regression.execute([*compiler, *made['flags'], '-I.', '-c', copy or path, '-o', f'{unit}.o'], cwd=source,
                           env=env)
        regression.rename_functions(source, unit, exported(unit), env)
        return str(source / f'{unit}.o')

    def compile_exchange(unit):
        regression.execute([*compiler, '-c', f'{unit}.c'], cwd=source, env=env)
        return str(source / f'{unit}.o')

    with ThreadPoolExecutor() as pool:
        objects = [*pool.map(compile_unit, NAMES), *pool.map(compile_exchange, EXCHANGE)]
    return [*objects, *(f'-Wl,--defsym={step}=0' for step, *_ in STEP_FUNCTIONS.values())]


def rust_flags():
    """Link options that keep the same functions of the Rust library."""
    return [f'-Wl,--undefined={name}' for name in (*FORMER, *(name for unit in NAMES for name in exported(unit).values()))]


def selected(content):
    """The unit that an input selects, with its parts after a colon, or None."""
    name = input_cases.keywords(content).get(KEYWORD.lower())
    if name:
        unit, _, parts = name.partition(':')
        if unit not in NAMES + FORMER or parts and not {*parts.split(',')} <= {*PARTS}:
            raise ValueError(f'Unknown source variant {name}')
    return name


def variants(output, inputs, names=NAMES + FORMER):
    """Write one copy of each input for each of these units, with the keyword that selects the unit at the top."""
    cases = {re.sub('[:,]', '-', f'{name}-{path.stem}.dat'): f'{KEYWORD} {name}\n'.encode() + path.read_bytes()
             for name in names for path in inputs}
    for content in cases.values():
        selected(content)
    input_cases.write_inputs(output, cases)
