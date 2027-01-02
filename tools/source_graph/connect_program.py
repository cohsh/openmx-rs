"""Connect generated original-name bodies to the existing raw Rust package.

Unported original callees get typed, immediately failing boundaries. They never
return numerical values or success, and are never counted as implementations.
The original Methane path must eventually finish without reaching any of them.
"""
from importlib import import_module
from pathlib import Path
import re
import sys
from textwrap import dedent, indent

sys.path.insert(0, str(Path(__file__).resolve().parent))
import openmp_regions
import xc_grid_arguments
import occupation_providers
import statement_numbers
from source_text import (block_end, function_span, matches, operation_text, replaced, replacements, substituted, tokens,
                         tokens_pattern)
from unit_connection import (ARRAY_MACROS, FOREIGN_FUNCTION, HELPER, PACKAGE, PROGRAM, Crate, arguments, connect_native,
                             common_extents, failing_boundaries, first_owner, generated_units,
                             original_source, owners_in, program_files, program_functions, provided_functions,
                             require_single_worker, restore_array_macros, rustfmt, sha, typed_tree, write_connection)

# Units whose OpenMP regions run with every thread again: openmp_regions puts the regions back, by <unit>_openmp.
MULTIWORKER_UNITS = (
    'Set_Orbitals_Grid', 'Set_dOrbitals_Grid', 'Set_Density_Grid', 'FT_ProExpn_VNA', 'FT_ProductPAO', 'truncation',
    'Set_Nonlocal', 'Set_ProExpn_VNA', 'Set_Aden_Grid', 'Set_Hamiltonian', 'Set_Vpot', 'Set_XC_Grid', 'DIIS_Mixing_DM',
    'DIIS_Mixing_Rhok', 'Mixing_V', 'Force', 'Stress', 'Total_Energy', 'OutData', 'Band_DFT_kpath',
    'Band_DFT_kpath_LNO', 'Band_DFT_MO', 'Band_DFT_Dosout', 'Band_DFT_NonCol_Optical', 'Cluster_DFT_Optical',
    'Cluster_DFT_Optical_ScaLAPACK', 'Set_CoreHoleMatrix', 'Set_XMCD_penalty', 'Voronoi_Charge', 'Band_DFT_NonCol_GB',
    'Cluster_DFT_ON2', 'Divide_Conquer', 'Generate_Wannier', 'Krylov', 'NBO_Krylov', 'Unfolding_Bands')


def bind_scalar_fermi(text):
    """Route only the original calls with two scalar addresses to the bounded Rust entry."""
    name = 'FermiFunc'
    if not re.search(r'\bFermiFunc\b', text):
        return text
    words = list(tokens(text))
    declarations, calls = [], []
    for i, (at, word) in enumerate(words):
        if word != name:
            continue
        assert words[i+1][1] == '(', 'unexpected indirect FermiFunc use'
        if words[i-1][1] == 'fn':
            declarations.append(at)
            continue
        end = text.index(')', at)
        assert re.fullmatch(r'FermiFunc\(\s*\w+,\s*spin,\s*\w+,\s*&raw mut \w+,\s*&raw mut \w+,?\s*',
                            text[at:end]), 'expected scalar FermiFunc arguments'
        calls.append(at)
    if not calls:
        return text
    assert len(declarations) == 1
    return replacements(text, [(at, at + len(name), name, 'port_FermiFunc_scalar') for at in declarations + calls])


def initialize_restart_padding(text):
    """Eigen_lapack backs up row and column zero of the one-based restart matrix."""
    start, end = function_span(text, 'Inverse')
    row = tokens_pattern('&raw mut *a0.offset(i as isize);')
    element = tokens_pattern('as *mut ::core::ffi::c_double;')
    allocation = rf'let\s+(fresh[0-9]+)\s*=\s*{row}\s*\*\1\s*=\s*malloc\([^;]+?\)\s*{element}'
    body = substituted(allocation, r'\g<0> (*\1).write_bytes(0, if i == 0 { (n + 2) as usize } else { 1 });',
                       text[start:end])
    return text[:start] + body + text[end:]


def lno_rows(loop):
    """Walk the packed index once, including elements that belong to another rank."""
    loop = substituted(tokens_pattern('GA_AN = 1 as ::core::ffi::c_int; while GA_AN <= CGlobals::atomnum {'),
                       'for GA_AN in 1..=CGlobals::atomnum {', loop)
    loop = substituted(r'^ +GA_AN \+= 1;\n', '', loop)
    # Keep the original pair of assignments and both transformation loops.
    branch = loop.index('if myid0 == ID {')
    end = block_end(loop, loop.index('{', branch))
    stop = block_end(loop, loop.index('{', end))
    assert loop[end:loop.index('{', end)] == ' else '
    copy = loop.index('*CDM_LNO.offset(', branch)
    stores = dedent(loop[loop.rindex('\n', branch, copy)+1:loop.index('p += 1;', copy)]).rstrip()
    loops = matches(r"^ +'port_c_scope_\d+: \{(?=\s+i = [^;]+;\s+while i < tnoA0 \{)", loop[branch:end], 2)
    products = dedent(loop[branch + loops[0].start():block_end(loop, branch + loops[1].end() - 1)])
    # Each pass starts its own i, j and k at zero. Keep the loop bounds and
    # the sequence of scalar products while sharing the traversal rule.
    for index in ('i', 'j', 'k'):
        products = substituted(rf'{index} = 0 as ::core::ffi::c_int;\s+while {index} < (tno[AB]0?) \{{',
                               rf'for {index} in 0..\1 {{', products, 2)
        products = substituted(rf'^ +{index} \+= 1;\n', '', products, 2)
    packed = ('let Port_owned = myid0 == ID;\n'
              'for i in 0..tnoA {\n'
              '    for j in 0..tnoB {\n'
              '        if Port_owned {\n' + indent(stores, '            ') + '\n'
              '        }\n'
              '        p += 1;\n'
              '    }\n'
              '}\n'
              'if Port_owned {\n' + indent(products, '    ') + '\n'
              '}')
    margin = loop[loop.rindex('\n', 0, branch)+1:branch]
    return replaced(loop, margin + loop[branch:stop], indent(packed, margin))


def share_lno_density(text):
    """Use the owner-checked back transformation for the local and exchanged spin.

    In Calc_DM_Cluster_collinear_LNO the second copy advances p on every rank
    but transforms and stores nonlocal rows outside the ownership check.
    The first copy has the same products, offsets and increments, with both
    stores and the coefficient reads inside that check.
    """
    start, end = function_span(text, 'Calc_DM_Cluster_collinear_LNO')
    body = text[start:end]
    # Check both copies and the spin exchange before sharing the first one.
    assert sha(operation_text(body).encode()) == '858cb96ca51c30d86a13644900ef4f29b208cd53f939368836f1f6058686b8cc', (
        'Review changed cluster LNO density operations')
    _, local, received = matches(r"\bp = 0 as ::core::ffi::c_int;\s+'port_c_scope_\d+: \{", body, 3)
    definition = body.index('spin = myworld1;')
    edits = []
    for site in (local, received):
        stop = block_end(body, site.end() - 1)
        loop = body[site.start():stop]
        if site is local:
            shared = ('// Transform and write only owned atom rows, including after the spin exchange.\n'
                      '    macro_rules! Port_store_LNO_density {\n'
                      '        () => {{\n' + indent('        ' + lno_rows(loop), '    ') + '\n'
                      '        }};\n'
                      '    }\n    ')
            edits.append((definition, definition, '', shared))
        edits.append((site.start(), stop, loop, 'Port_store_LNO_density!();'))
    return text[:start] + replacements(body, edits) + text[end:]


def main():
    args = arguments(__doc__, ('--existing-program', dict(
        action='store_true', help='the units that are not given are the committed ones, and stay as they are')))
    rows = generated_units(args.generation, gaps=None)
    common = (args.reference / 'source/openmx_common.h').read_text()
    untranslated, existing = program_files(rows)
    if not args.existing_program:
        existing = []
    owners = owners_in([*untranslated, *existing])
    crate = Crate(args, PROGRAM, rows)
    files, notes = {}, {}
    for name, row in rows.items():
        source, path = original_source(row, args.reference), crate.path(name)
        original_text = source.read_text()
        text, held, record = crate.join(row, original_text, first_owner(owners, 'program/' + path.name))
        text = connect_native(text, name)
        if name == 'RestartFileDFT':
            text = initialize_restart_padding(text)
        if name == 'SetPara_DFT':
            text, count = re.subn(r'(?m)^unsafe extern "C" fn Set_Comp2Real\b', 'pub unsafe extern "C" fn Set_Comp2Real', text)
            assert count == 1
        serial_guard = (name not in MULTIWORKER_UNITS and row.get('serial_openmp_profile', False)
                        and bool(row.get('original_omp_directives')))
        if serial_guard:
            text = require_single_worker(text, name)
        numeric_macros = None
        external_type_macros = None
        if name in ('Inputtools', 'openmx_api'):
            numeric_macros = dict(original_source=str(source), helper_source=HELPER,
                                  helper_sha256=sha((PACKAGE / HELPER).read_bytes()))
            values, header_text = ARRAY_MACROS.get(name), ''
            if name == 'openmx_api':
                header = args.reference / 'source/openmx_common.h'
                numeric_macros.update(header_source=str(header), header_sha256=sha(header.read_bytes()))
                values, header_text = common_extents(original_text), common
            text, numeric_macros['correspondence'] = restore_array_macros(text, original_text, values, header_text)
        if name == 'openmx_api':
            # Open MPI defines MPI_Fint as a type macro. Keep its original
            # spelling in the public API rather than only an expanded C int.
            assert re.search(r'\bopenmx_api_f\s*\(\s*MPI_Fint\s+fcomm\b', original_text)
            text, count = re.subn(
                r'(\bpub unsafe extern "C" fn openmx_api_f\s*\(\s*mut fcomm:\s*)::core::ffi::c_int',
                r'\1MPI_Fint', text)
            assert count == 1
            assert not re.search(r'\b(?:type|struct) MPI_Fint\b', text)
            text += '\npub type MPI_Fint = ::core::ffi::c_int;\n'
            external_type_macros = dict(MPI_Fint='::core::ffi::c_int')
        if name == 'truncation':
            from empty_rank_grid import guard
            text, row['empty_rank_grid_extent_guard'] = guard(text, source.read_bytes())
        connected_scopes = None
        connected_openmp = None
        if name in MULTIWORKER_UNITS:
            text, connected_openmp = openmp_regions.restore(name, text, original_text, common, typed_tree(row))
        text = xc_grid_arguments.connect(name, text, record)
        if name in ('TRAN_Check_Region', 'CWF2W90', 'MD_pac', 'Calc_optical'):
            scopes = import_module(name + '_scopes')
            text, adaptation = statement_numbers.compounds(name, text, source.read_bytes(), typed_tree(row),
                                                          scopes.restore)
            path.write_text(text)
            connected_scopes = dict(adaptation=adaptation,
                proof=scopes.verify(path, row['generated_path'], source, crate.binding_parser))
        text = xc_grid_arguments.formatted(name, path, text, record)
        text = occupation_providers.connect(name, path, text, record)
        files[name] = bind_scalar_fermi(text)
        if files[name] != text:
            record['scalar_arguments'] = dict(original='FermiFunc', entry='port_FermiFunc_scalar',
                                              parameters=['index', 'popn'])
        notes[name] = dict(record, generation=row, shared_globals=held['shared'],
                           explicit_single_worker_guard=serial_guard,
                           connected_numeric_macros=numeric_macros,
                           restored_external_type_macros=external_type_macros,
                           connected_scope_restoration=connected_scopes,
                           connected_openmp=connected_openmp)
    original_names = program_functions(args.runs)
    provided = provided_functions([*(path.read_text() for path in existing), *files.values()], rows)
    unported = {}
    for name, text in files.items():
        missing = (set(FOREIGN_FUNCTION.findall(text)) & original_names) - provided
        provided |= missing
        unported.update(dict.fromkeys(sorted(missing), name))
        path = crate.path(name)
        path.write_text(failing_boundaries(text, missing))
        if name in ('Cluster_DFT_Col_LNO', 'Krylov'):
            rustfmt(path)
        if name == 'Cluster_DFT_Col_LNO':
            path.write_text(share_lno_density(path.read_text()))
            notes[name]['shared_density_store'] = 'Calc_DM_Cluster_collinear_LNO'
        if name == 'Krylov':
            from Krylov_openmp import PRODUCTS, PRODUCTS_SHA256, share_products
            path.write_text(share_products(path.read_text()))
            notes[name].update(helper_source=PRODUCTS, helper_sha256=PRODUCTS_SHA256)
    write_connection(args.output, units=notes, unported=unported, Root_Rust_ABI_providers=[],
                     existing_program_source_sha256={path.name: sha(path.read_bytes()) for path in existing},
                     source_sha256={name: sha(crate.path(name).read_bytes()) for name in files},
                     status='development; requires actual build and unchanged-input comparison')


if __name__ == '__main__':
    main()
