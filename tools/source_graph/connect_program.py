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
import mixing_weights
import wannier_providers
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


def eigen_active_block(text):
    """Share the save and restore of the one-based symmetric solver's working matrix."""
    start, end = function_span(text, 'Eigen_lapack')
    body = text[start:end]
    edits = []
    for src, dest in (('a', 'b'), ('b', 'a')):
        assignment = tokens_pattern(f'*(*{dest}.offset(i as isize)).offset(j as isize) = '
                                    f'*(*{src}.offset(i as isize)).offset(j as isize);')
        copy, = matches(assignment, body)
        pattern = r"'port_c_scope_\d+:\s*\{\s*" + tokens_pattern('i = 0 as ::core::ffi::c_int; while i < n + 1 as ::core::ffi::c_int {')
        loop = list(re.finditer(pattern, body[:copy.start()]))[-1]
        i = loop.start()
        j = block_end(body, body.index('{', i))
        assert i < copy.start() < j
        compact = operation_text(body[i:j])
        expected = """{ i = 0 as ::core::ffi::c_int; while i < n + 1 as ::core::ffi::c_int {
            { { j = 0 as ::core::ffi::c_int; while j < n + 1 as ::core::ffi::c_int {
                { COPY } j += 1;
            } } } i += 1;
        } }"""
        assert compact == operation_text(replaced(expected, 'COPY', copy[0]))
        call = f'crate::native::port_copy_square({src}, {dest}, n);'
        edits.append((start+i, start+j, body[i:j], call))
    return replacements(text, edits)


HOUSEHOLDER_STORAGE = '29396e0c8d06bd88dfd1a6772b066bcd923c066b04dd5ee340c945a580fb89dc'
WORK_MATRICES = {
    'RestartFileDFT': (
        ('Inverse', 'a0', 'CGlobals::Extrapolated_Charge_History + 3',
         'c5379f9d8b527a36b0632bde517bb3d701ad488d4219882684e689b56996164c'),
    ),
    'Eigen_lapack': (
        ('Eigen_lapack', 'b', 'n + 1', '936bf59c981d86893060aa844179e4dca4536de5f8d34408e86d1ab3454fd8e1'),
        ('Eigen_HH', 'ad', 'n2', HOUSEHOLDER_STORAGE),
        ('Eigen_HHQR', 'ad', 'n2', HOUSEHOLDER_STORAGE),
        ('Eigen_HHQR', 'aq', 'n2', HOUSEHOLDER_STORAGE),
        ('Eigen_HHQR', 'b', 'n2', HOUSEHOLDER_STORAGE),
    ),
}


def householder_vectors(text):
    """Group contiguous equal-size allocations without reordering any release."""
    common = ('b1', 'u', 'uu', 'p', 'q', 's', 'c')
    groups = (('Eigen_HH', 'double', (*common, 'D', 'E')),
              ('Eigen_HHQR', 'int', ('jun', 'shuku', 'po')),
              ('Eigen_HHQR', 'double', (*common, 'ko1')))
    edits = []
    for function, kind, names in groups:
        a, b = function_span(text, function)
        ty = f'::core::ffi::c_{kind}'
        order = names[::-1] if function == 'Eigen_HH' else names
        alloc = ''.join(f'{var} = malloc((::core::mem::size_of::<{ty}>() as size_t)'
                        f'.wrapping_mul(n2 as size_t)) as *mut {ty};' for var in names)
        release = ''.join(f'free({var} as *mut ::core::ffi::c_void);' for var in order)
        calls = ((alloc, f"[{', '.join(names)}] = crate::native::port_arrays::<_, {len(names)}>(n2 as usize);"),
                 (release, f"crate::native::port_free_arrays([{', '.join(order)}]);"))
        for expected, call in calls:
            first, = matches(r'\b' + tokens_pattern(expected), text[a:b])
            edits.append((a + first.start(), a + first.end(), first[0], call))
    text = replacements(text, edits)
    # Split off the common zero fill. The QR path also initializes the eigenvalue work vector.
    scope = r"'port_c_scope_\d+:\s*"
    init = scope + tokens_pattern('{ i = 1 as ::core::ffi::c_int; while i <= n + 2 as ::core::ffi::c_int {')
    init += r'\s*' + scope + tokens_pattern('{ *uu.offset(i as isize) = 0.0f64;')
    for extra in ('', '*ko1.offset(i as isize) = 1.0e+10f64;'):
        loop = init + r'\s*' + tokens_pattern(extra + ' } i += 1; } }')
        fill = 'for port_work in [uu, b1] { port_work.add(1).write_bytes(0, (n + 2) as usize); }'
        if extra:
            fill += ' for i in 1..=n + 2 { ' + extra + ' }'
        text = substituted(loop, fill, text)
    # The last two temporary values are dead after the in-place transpose.
    left = '(*ac.offset(i as isize)).offset(j as isize)'
    right = '(*ac.offset(j as isize)).offset(i as isize)'
    swap = tokens_pattern(f'tmp1 = *{left}; tmp2 = *{right}; *{left} = tmp2; *{right} = tmp1;')
    return substituted(swap, f'::core::ptr::swap({left}, {right});', text)


def householder_copies(text):
    """Both solvers save the reduced matrix before constructing eigenvectors."""
    start = r"'port_c_scope_\d+:\s*" + tokens_pattern('{ i = 1 as ::core::ffi::c_int; while i <= n {')
    prefix = '{ i = 1 as ::core::ffi::c_int; while i <= n { { { j = 1 as ::core::ffi::c_int; while j <= n { {'
    suffix = '} j += 1; } } } i += 1; } }'
    reduced = '*(*port_reflectors.offset(i as isize)).offset(j as isize)'
    input_cell = '*(*ac.offset(i as isize)).offset(j as isize)'
    save = f'{reduced} = {input_cell};'
    backup = f'*(*aq.offset(i as isize)).offset(j as isize) = {input_cell};'
    cases = ((save, 'port_reflectors', None), (f'{reduced} = 0.0f64; {backup}', 'aq', 'port_reflectors'),
             (f'{save} {input_cell} = 0.0f64;', 'port_reflectors', 'ac'))
    expected = {operation_text(prefix + body + suffix): (dest, clear) for body, dest, clear in cases}
    edits = []
    for loop in re.finditer(start, text):
        a = loop.start()
        b = block_end(text, text.index('{', a))
        key = operation_text(text[a:b])
        if key in expected:
            dest, clear = expected.pop(key)
            call = f'crate::native::port_copy_square(ac, {dest}, n);'
            if clear:
                call += f' for i in 1..=n {{ (*{clear}.offset(i as isize)).add(1).write_bytes(0, n as usize); }}'
            edits.append((a, b, text[a:b], call))
    assert not expected
    return replacements(text, edits)


HOUSEHOLDER_HELPER = 'runtime/source/port_householder.rs'


def householder_rows(text):
    """Keep the distinct sums for r. Share the vector and symmetric matrix updates."""
    edits = []
    for scale, rows, digest in (
            ('r = (r0 + r1 + r2 + r3) / u2;', 4, 'a01fbb1b4df1b274b39cc070e1b5c63c71b28f6b24a8b5167085463a727bb2cd'),
            ('r = r / u2;', 1, '21d4988829d85351b1b08f994afe86f8acbb775ec94fe4ad77842fe1af47cdb0')):
        match, = matches(tokens_pattern(scale), text)
        a = match.end()
        row = text.index('tmp1 = *u.offset(i1 as isize);', a)
        outer = text.rindex("'port_c_scope_", a, text.rindex("'port_c_scope_", a, row))
        b = block_end(text, text.index('{', outer))
        assert sha(operation_text(text[a:b]).encode()) == digest
        edits.append((a, b, text[a:b], f'\nPort_householder::port_reduce::<{rows}>(ac, u, p, q, r, i, n);'))
    text = replacements(text, edits)
    restore = 'Port_householder::port_{}_band(port_reflectors, ac, n);'
    blocks = {
        '723c94f15137382371d8cc01ccf105dd35bb32645b9c962578dba6c63fb0a9e7': (1, restore.format('initialize')),
        '0c969d3a3c9571264e1a26ed2a1fb368128b8ae8348c88f1ef4bd7df357cb7d6': (1, restore.format('restore')),
    }
    edits = []
    for match in re.finditer(r"'port_c_scope_\d+:\s*\{\s*i = 1 as ", text):
        a = match.start()
        b = block_end(text, text.index('{', a))
        key = sha(operation_text(text[a:b]).encode())
        if key in blocks:
            left, call = blocks[key]
            blocks[key] = (left - 1, call)
            edits.append((a, b, text[a:b], call))
    assert all(left == 0 for left, _ in blocks.values())
    text = replacements(text, edits)
    offdiag = tokens_pattern('*(*port_reflectors.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize);')
    text = substituted(offdiag, 'if i < n { (*port_reflectors.offset(i as isize)).add(i as usize + 1).read() }'
                               ' else { 0.0 };', text)
    pos, _ = function_span(text, 'Eigen_HH')
    return text[:pos] + 'mod Port_householder { include!("../port_householder.rs"); }\n' + text[pos:]


def solver_storage(name, text):
    """Preserve each scratch extent and the original row allocation and release order."""
    edits = []
    for function, matrix, extent, digest in WORK_MATRICES.get(name, ()):
        a, b = function_span(text, function)
        start = text.index(f'{matrix} = malloc(', a, b)
        end = block_end(text, text.index('{', start, b))
        outer = text.index(f'free({matrix} as', end, b)
        first = text.rindex("'port_c_scope_", end, text.rindex('i = 0 as', end, outer))
        last = text.index(';', outer, b) + 1
        source = text[start:end] + text[first:last]
        temporary, = matches(r'let (fresh\d+) = ', source)
        source = replaced(source, temporary[1], 'fresh', 2)
        source = substituted(rf'\b{matrix}\b', 'matrix', source, 4)
        assert sha(operation_text(source).encode()) == digest, (function, matrix)
        cols = extent if extent.isidentifier() else f'({extent})'
        allocate = f'{matrix} = crate::native::port_matrix({extent}, |_| {cols} as usize);'
        release = f'crate::native::port_free_matrix({matrix}, {extent});'
        edits.extend([(start, end, text[start:end], allocate), (first, last, text[first:last], release)])
    text = replacements(text, edits)
    if name == 'Eigen_lapack':
        # Both Householder routines retain the reflector matrix for back transformation.
        text = substituted(r'\bad\b', 'port_reflectors', text, 27)
        text = householder_copies(householder_vectors(text))
        text = householder_rows(text)
    return text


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


def transmission_gather(text, noncollinear):
    """Check both CPU bodies and share the energy loop and padded distribution."""
    layout = '''#[repr(C)] pub struct dcomplex {
        pub r: ::core::ffi::c_double, pub i: ::core::ffi::c_double,
    }'''
    matches(tokens_pattern(layout), text)
    begin, end = function_span(text, 'MTRAN_Transmission')
    body = text[begin:end]
    loop = r"'port_c_scope_\d+:\s*\{\s*" + tokens_pattern(
        'k = 0 as ::core::ffi::c_int; while k <= 1 as ::core::ffi::c_int')
    _, gather = matches(loop, body, 2)
    stop = block_end(body, body.index('{', gather.start()))
    operations = operation_text(body[gather.start():stop])
    assert sha(operations.encode()) == '22772da85decac75ea052e0cfbc05dd42ec618cdc928761237bf17ceb0135420', (
        'Review changed transmission transfers')
    call = 'crate::native::port_gather_transmission(comm1.cast(), numprocs, Miwmax, iwIdx, tran_transmission.cast());'
    body = body[:gather.start()] + call + body[stop:]
    body = substituted(r'(?m)^[ \t]*let mut ID: ::core::ffi::c_int = 0;\n', '', body)
    assert not re.search(r'\bID\b', body)
    return text[:begin] + transmission_provider(body, noncollinear) + text[end:]


def transmission_provider(body, noncollinear):
    """Expose the spinor matrices as one channel per side without copying the matrices."""
    from stress_providers import two_center_parameters
    hashes = ('a15eb157d4921672f5c27dd84b89ce6da156a7a6e70cad15de0a9f93fefc8a29',
              '94ac410f345d1c51920b19fd41395f3e2b96aa8b7dc487380acc4b6b5817a56b')
    assert sha(operation_text(body).encode()) == hashes[noncollinear], 'Review transport channel operations'
    signature, _, code = body.partition('{')
    params = re.findall(r'\bmut (\w+):', signature)
    assert len(params) == 22
    args = dict.fromkeys(params)
    adapter = ''
    owner = ''
    if noncollinear:
        owner = 'super::TRAN_Main_Analysis::'
        for name in ('H00_e', 'H01_e'):
            adapter += f'let mut {name} = [{name}, {name}.add(1)];\n'
            args[name] = f'{name}.as_mut_ptr().cast()'
        for name in ('HCC', 'HCL', 'HCR'):
            args[name] = f'(&raw mut {name}).cast()'
        for name in ('comm1', 'S00_e', 'S01_e', 'SCC', 'SCL', 'SCR', 'tran_transmission'):
            args[name] = name + '.cast()'
    args['SpinP_switch'] = '0, SpinP_switch == 3' if noncollinear else 'SpinP_switch, SpinP_switch == 0'
    def value(name):
        return args[name] or name

    groups = (('H00_e', 'H01_e'), ('S00_e', 'S01_e'), ('HCC', 'HCL', 'HCR'), ('SCC', 'SCL', 'SCR'))
    assert set(params[7:17]) == {name for group in groups for name in group}
    matrices = [f"[{', '.join(map(value, group))}]" for group in groups]
    actual = ', '.join([*map(value, params[:7]), *matrices, *map(value, params[17:])])
    entry = signature + '{\n' + adapter + owner + 'Port_transmission(' + actual + ');\n}'
    if noncollinear:
        return entry
    shared = replaced(two_center_parameters(signature), 'unsafe extern "C" fn MTRAN_Transmission',
                      'pub(super) unsafe fn Port_transmission')
    shared = replaced(shared, 'SpinP_switch: i32', 'last_channel: i32, mirror: bool')
    grouped = []
    for group in groups:
        types = [matches(rf'\b{name}:\s*([^,]+),', shared)[0][1] for name in group]
        assert len(set(types)) == 1
        grouped.append(f"[{', '.join(group)}]: [{types[0]}; {len(group)}],")
    shared = shared[:shared.index('H00_e:')] + '\n'.join(grouped) + '\n' + shared[shared.index('tran_surfgreen_iteration_max:'):]
    code = replaced(code, 'while k <= SpinP_switch', 'while k <= last_channel')
    code = replaced(code, 'if SpinP_switch == 0 as ::core::ffi::c_int', 'if mirror')
    return entry + '\n\n' + shared + '{' + code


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
        if name in ('TRAN_Main_Analysis', 'TRAN_Main_Analysis_NC'):
            text = transmission_gather(text, name.endswith('_NC'))
        if name == 'Eigen_lapack':
            text = eigen_active_block(text)
            record.update(helper_source=HOUSEHOLDER_HELPER, helper_sha256=sha((PACKAGE / HOUSEHOLDER_HELPER).read_bytes()))
        text = solver_storage(name, text)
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
        if name in mixing_weights.FUNCTIONS or name in wannier_providers.UNITS:
            path.write_text(text)
            rustfmt(path)
            text = path.read_text()
        text = mixing_weights.connect(name, text, record)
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
    wannier_providers.connect(files, notes)
    original_names = program_functions(args.runs)
    provided = provided_functions([*(path.read_text() for path in existing), *files.values()], rows)
    unported = {}
    for name, text in files.items():
        missing = (set(FOREIGN_FUNCTION.findall(text)) & original_names) - provided
        provided |= missing
        unported.update(dict.fromkeys(sorted(missing), name))
        path = crate.path(name)
        path.write_text(failing_boundaries(text, missing))
        if name in ('Cluster_DFT_Col_LNO', 'Krylov') or name in mixing_weights.FUNCTIONS:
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
