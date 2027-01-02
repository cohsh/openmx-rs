"""Let an input select a CPU source unit or function that OpenMX itself never runs, in both programs of a pair.

No rule of the original makefile builds the alternative units, so a pair compiles them besides the others. The former units
and the uncalled functions are built, but nothing calls them any more.
"""
from concurrent.futures import ThreadPoolExecutor
import re

from exx_units import PROGRAM_UNITS as EXCHANGE, STEP_FUNCTIONS
import input_cases
import regression
from source_variants_connect import PROGRAM_UNITS
from source_variants_identifiers import prepare_frontend
from unit_connection import PROGRAM


# The function-level cases call the twelfth unit.
NAMES = tuple(unit for unit in PROGRAM_UNITS if unit != 'TRAN_Calc_SurfGreen_Sanvito')
FORMER = ('Cluster_DFT_Dosout', 'Cluster_DFT_Optical', 'Divide_Conquer_Dosout', 'Hamiltonian_Cluster_SO', 'Initial_CntCoes',
          'Population_Analysis_Wannier', 'Set_ContMat_Cluster_LNO')
# Functions that nothing calls in units that are otherwise in use. MTRAN_Free_All_NC of TRAN_Main_Analysis_NC.c is not among
# them, because it reads arrays that it has already freed (line 4500).
UNCALLED = {
    'Cluster_DFT_Col': ('Calc_HF_Vx_single', 'Calc_KS_orbitals_on_grid_single', 'Patch2Full_Cluster'),
    'DFT': ('Output_Energies_Forces',), 'Generate_Wannier': ('Calc_SpinDirection_WF',),
    'LNO': ('LNO_Col_Projection', 'LNO_Col_Schur'),
    'Mixing_H': ('Pulay_Mixing_H_MultiSecant', 'Pulay_Mixing_H_with_One_Shot_Hessian'),
    'Occupation_Number_LDA_U': ('Calc_dSxyz', 'mixing_occupation'), 'Opt_Contraction': ('Species_Opt_Contraction_EDIIS',),
    'Orbital_Moment': ('OM_onsite',), 'OutData': ('out_atomxsf',), 'init': ('HGF', 'MM', 'Matsubara')}
CHOICES = (*NAMES, *FORMER, *(f'{unit}:{name}' for unit, names in UNCALLED.items() for name in names))
# The observer that passes the calls of these built functions to the unit or function that a run selects.
OBSERVER = ('Port_source_variants_observer.c', 'Band_DFT_Col', 'Cluster_DFT_Col', 'Cluster_DFT_Col_LNO',
            'Cluster_DFT_NonCol', 'Cluster_DFT_Optical_ScaLAPACK', 'Divide_Conquer', 'Generate_Wannier',
            'Hamiltonian_Cluster_NC_Hs2', 'Initial_CntCoes2', 'LNO', 'MPI_Finalize', 'Mixing_H',
            'Occupation_Number_LDA_U', 'Opt_Contraction', 'Orbital_Moment', 'OutData', 'Population_Analysis_Wannier2',
            'TRAN_Input_std_Atoms', 'Unfolding_Bands', 'init')
FEATURES = ('source-test-probes', 'openmx-source/source-variants', 'openmx-source/port-test-tran-band')
# The states behind the colon of a whole unit, which the observer explains where it makes them.
PARTS = ('constraint', 'coupling', 'exchange', 'orbitals', 'simplified', 'special')
# The keyword that selects a unit. OpenMX passes over a keyword that it does not know.
KEYWORD = 'Port.Source.Variant'


def exported(unit):
    """Every external function of a unit with the name under which the Rust library exports it to the tests."""
    text = (regression.PACKAGE / PROGRAM / f'{unit}.rs').read_text()
    prefix = re.escape(regression.export_name(unit, ''))
    return {name: regression.export_name(unit, name)
            for name in re.findall(rf'(?:\bfn |export_name\s*=\s*"){prefix}(\w+)(?=\(|")', text)}


def compile_originals(source, compiler, env):
    """Compile the units beside the others of an original tree, under the names that the Rust library exports.

    The C compiler takes a copy of those that lack a declaration or a callee in the release. It keeps every line, and
    its messages and counters name the original. Two of the units call the exact exchange, which no rule builds either.
    Its two steps need a library that is not in the release. Nothing calls them, so the linker gives them no address.
    The units with uncalled functions are compiled here, too. Return the options that link the objects of the others.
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
        exposed = pool.submit(regression.expose_entries, source, UNCALLED, compiler, env)
        objects = [*pool.map(compile_unit, NAMES), *pool.map(compile_exchange, EXCHANGE)]
        exposed.result()
    return [*objects, *(f'-Wl,--defsym={step}=0' for step, *_ in STEP_FUNCTIONS.values())]


def rust_flags():
    """Link options that keep the same functions of the Rust library."""
    return [f'-Wl,--undefined={name}' for name in (*FORMER, *(name for unit in NAMES for name in exported(unit).values()))]


def selected(content):
    """The unit that an input selects, with its parts or functions after a colon, or None."""
    name = input_cases.keywords(content).get(KEYWORD.lower())
    if name:
        unit, _, chosen = name.partition(':')
        chosen = {*chosen.split(',')} if chosen else set()
        # The two LNO functions replace the same call and return different matrices.
        if unit == 'LNO' and len(chosen) > 1:
            raise ValueError('Select only one LNO function per run')
        if not (unit in NAMES + FORMER and chosen <= {*PARTS} or chosen and chosen <= {*UNCALLED.get(unit, ())}):
            raise ValueError(f'Unknown source variant {name}')
    return name


def variants(output, inputs, names=CHOICES):
    """Write one copy of each input for each of these choices, with the keyword that selects it at the top."""
    cases = {re.sub('[:,]', '-', f'{name}-{path.stem}.dat'): f'{KEYWORD} {name}\n'.encode() + path.read_bytes()
             for name in names for path in inputs}
    for content in cases.values():
        selected(content)
    input_cases.write_inputs(output, cases)
