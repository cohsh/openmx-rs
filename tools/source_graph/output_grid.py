"""Share scalar cube output after XC binding and rustfmt, before communicator binding."""
import re

from command_archive import file_sha, require_assertions, sha
from source_text import (block_end, finish_declaration, forwarding_parameters, function_span, matches,
                         operation_text, replacements, scope_ids, substituted, tokens_pattern)
from identifier_audit import rust_tokens
from unit_connection import PACKAGE
from xc_grid_arguments import energy_channels


OWNER = 'OutData'
VARIANT = 'OutData_Binary'
UNITS = (OWNER, VARIANT)
HELPER = 'runtime/source/port_output_grid.rs'
PARTIAL = 'Set_Partial_Density_Grid'
PARTIAL_OPERATIONS = '06563619cd100f9989cc4a471ab4bf00155ef7c12beabd379e42fb9fe3ee6c4e'
SHARED_STORAGE = '706cb2f6d5b3f3c51696a6aa93ab4ddc3ef8119777095156936f12d5cb7d06f9'
MODULE = 'pub(super) mod Port_output_grid { include!("../port_output_grid.rs"); }'
IMPORT = 'use super::OutData::Port_output_grid;'

# Complete definitions, including rank setup and the noncollinear continuation.
OUTPUTS = {
    'out_density': ('Density',
                    '40e15b1ac86cf67abc187d631a9a5b6f2545d289c465e5f376d2e42d9a07d7f8',
                    '3a512f0d06d0e6fddc8f5dc6c098156f4248645d73df4d4bd4291ae0ecd0f106'),
    'out_Partial_Charge_Density': ('Partial',
                                   'a485ac8e301a3dbc3f841c905daf60af37260f9565953143cc556780ae21f4ce',
                                   '555d3298a4205b86c2100104f6129c3e134f3c9f108a53b6793baeb2bfb04ed9'),
    'out_Vhart': ('Hartree',
                  '58987f469f68b49a076b382db50d70665ff4fc60ebda82b847b19d17d1cfd49f',
                  '3d8e8347ddeffa6587f8aa47eb916232d1a42dc0115b64c93e5cf2e6a833db3b'),
    'out_Vna': ('Neutral',
                '6ff0081bbc87ca76ed6f4ba7b887764a360c1b7956c2630de5cfd8ce6565d1bb',
                'b40ab3d2f3dd4ea0e8109f48e0015bda3adae2cce501de1a34e1ed4a497c53f8'),
    'out_Vxc': ('Xc',
                '1277fed39ea743796fbb2a82b4e5ee1373a239529fda789ff6169398839357ed',
                '61f8ec02c262b1405826b2eeab188952498ff9cef189f3f8c895fa08c760dc6e'),
    'out_Veff': ('Effective',
                 'a1e1bbe52186f29b07729b05c5b8ecdc9755ba40483c26ecdec536db24c7f8a0',
                 'd09617969642590a3b603983ed195b1415c6dca19ea8b831111ebd8123c9e0ee'),
}


def operations(body, temporaries=0):
    """Preserve literals and use order, allowing only generated labels and local numbering to differ."""
    labels = scope_ids(body)
    locals_ = [m[1] for m in matches(r'\blet (fresh\d+) =', body, temporaries)]
    names = {key: f'temp{i}' for i, key in enumerate(locals_)}
    assert len(names) == temporaries and not re.search(r'\b(?:scope|temp\d+)\b', body)
    words = ['scope' if w in labels else names.get(w, w) for w in rust_tokens(body, literals=True)]
    return sha(' '.join(words).encode())


def diagonal(body, count):
    """Only the diagonal bounds use the XC energy-channel rule."""
    matches(r'\blet mut spinmax:', body, count)
    matches(r'\bspinmax = ', body, 3 * count)
    result = energy_channels(body)
    matches(r'\bspinmax = ', result, count)
    matches(r'\bspinmax = super::Set_XC_Grid::Port_xc_grid::spin_limit\(CGlobals::SpinP_switch\);', result, count)
    return result


def paired_channels(body):
    """Keep the original two stores or additions once, under the existing diagonal bound."""
    branches = matches(r'else if CGlobals::SpinP_switch == ([13]) as ::core::ffi::c_int \{', body, 4)
    edits = []
    for one, three in zip(branches[::2], branches[1::2]):
        assert (one[1], three[1]) == ('1', '3')
        end = block_end(body, one.end() - 1)
        stop = block_end(body, three.end() - 1)
        first = body[one.end() - 1:end]
        assert end < three.start() and not body[end:three.start()].strip()
        assert operation_text(first) == operation_text(body[three.end() - 1:stop])
        edits.append((one.start(), stop, body[one.start():stop], 'else if spinmax == 1 ' + first))
    return replacements(body, edits)


def verify_storage(text, shared, digest):
    declarations = re.findall(r'unsafe extern "C" \{\s*pub\(super\) static mut (\w+): ([^\n]+);\s*\}', text)
    storage = sorted(k + ':' + operation_text(v) for k, v in declarations if k in shared)
    assert len(storage) == len(shared) and sha(' '.join(storage).encode()) == digest


def partial_grid(text, body, binary):
    """Both C units have the same CDM calculation, worker join, exchange and cleanup."""
    assert operations(body, 8) == PARTIAL_OPERATIONS, 'Review the partial density calculation'
    density = text[slice(*function_span(text, 'out_density'))]
    shared = set(re.findall(r'CGlobals::(\w+)', body + density))
    shared.update(('dVHart_Grid_B', 'VNA_Grid_B', 'Vxc_Grid_B', 'Vpot_Grid_B'))
    shared.difference_update(('CUBE_EXTENSION', 'write_mode', 'OutData_bin_flag'))
    verify_storage(text, shared, SHARED_STORAGE)
    checked = paired_channels(diagonal(body, 2))
    if not binary:
        return 'pub(super) ' + checked
    signature = forwarding_parameters(body[:body.index('{')])
    return signature + '{ super::OutData::Set_Partial_Density_Grid(CDM) }'


def writer(binary):
    """Keep each module's private writers and FILE type. Select vector encoding at the original call."""
    vector = 'Some(Print_VectorData)' if binary else '''unsafe {
        match CGlobals::OutData_bin_flag {
            0 => Some(Print_VectorData),
            1 => Some(Print_VectorData_bin),
            _ => None,
        }
    }'''
    return (IMPORT if binary else MODULE) + f'''
const Port_cube_writer: Port_output_grid::Writer<FILE> = Port_output_grid::Writer {{
    extension: {'CUBE_EXTENSION.as_ptr()' if binary else '(&raw const CGlobals::CUBE_EXTENSION).cast()'},
    title: |fp| unsafe {{ Print_CubeTitle(fp, 0, 0.0{'' if binary else ', 0.0'}); }},
    data: Print_CubeData,
    vector: || {vector},
}};
'''


def suffix(body, file):
    decl, = matches(rf'^    let mut {file}:', body)
    init = body[decl.start():finish_declaration(body, decl.start())]
    literal, = matches(r'\*b"(\.[.a-z0-9]+)(?:\\0)+"', init)
    return f'c"{literal[1]}"'


def scalar_output(body, function, binary):
    """Keep the original entry points, suffix order and the noncollinear continuation."""
    grid, regular, variant = OUTPUTS[function]
    assert operations(body) == (variant if binary else regular), function
    assert body.count('MPI_Comm_size(') == body.count('MPI_Comm_rank(') == 1
    scalar = body
    if grid == 'Density':
        tail, = matches(r'^    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int \{', body)
        scalar = body[:tail.start()]
    files = re.findall(r'strcat\(\s*&raw mut (file\d+) as ', scalar)
    assert files and len(files) == scalar.count('sprintf(')
    if grid == 'Density':
        args = suffix(body, 'file10')
    elif grid == 'Partial':
        args = '|| unsafe { Set_Partial_Density_Grid(CGlobals::Partial_DM) }'
    else:
        args = '[' + ', '.join(suffix(body, file) for file in files) + ']'
    mode = 'None'
    if binary:
        modes = set(re.findall(r'b"(wb?)\\0"', scalar))
        assert len(modes) == 1
        mode = f'Some(c"{modes.pop()}")'
    buffer = 'Some(&mut [0; fp_bsize as usize])' if 'setvbuf(' in scalar else 'None'
    return (body[:body.index('{') + 1] +
            f'\n    Port_cube_writer.write(Port_output_grid::Grid::{grid}({args}), {mode}, {buffer});\n}}')


ORBITALS = {
    'Print_CubeData_MO': 'db1b3e031b299636b3c38eb787154bb82918c7b6c00b8a105e8c2f2394f533f0',
    'Print_CubeData_MO2': 'b359e2127650c759da349b7c63352ee58769a4a30d543825b6685f00c49e1c6f',
    'Print_CubeCData_MO': 'ea73cbe5a14c57ca8311b92e561726f4c317bfe3a25d6fedd17d8dea45051a41',
    'Print_CubeData_CWF': '1f00ed33c6eed0316a53774b60c131489f2cf0226bf5e5be18582474aae22d40',
}
BINARY_ORBITALS = {'Print_CubeData_MO': '897749b19f0c398e46ef873f280273c47116778ca42909ba3930c74e5ba90afa'}


OPT_OPERATIONS = 'f76c74b1d06dba6360c2b55f08368ef27ebb5d148ddee712114edbc3caf1452a'
OPT_STORAGE = 'da021c4ecc4d4517f40d6063db1a1169921ca5a7e00e87c9b1e01b2ad53c8764'


def optimized_orbitals(text, binary):
    """The two optimized-orbital exporters differ only at three file synchronization points."""
    start, end = function_span(text, 'out_OrbOpt')
    body = text[start:end]
    verify_storage(text, set(re.findall(r'CGlobals::(\w+)', body)), OPT_STORAGE)
    common = body
    if not binary:
        common = substituted(tokens_pattern('let mut fd: ::core::ffi::c_int = 0;'), '', common)
        for file, count in (('fp', 2), ('fp2', 1)):
            pattern = tokens_pattern(f'fd = fileno({file}); fsync(fd);')
            common = substituted(pattern, '', common, count)
            body = substituted(pattern, r'if synchronize { \g<0> }', body, count)
    assert operations(common, 4) == OPT_OPERATIONS
    head = forwarding_parameters(body[:body.index('{')])
    result = head + '{ super::OutData::Port_optimized_orbitals(inputfile, ' + str(not binary).lower() + '); }'
    if not binary:
        result += '\npub(super) unsafe fn Port_optimized_orbitals(inputfile: *mut ::core::ffi::c_char, synchronize: bool) '
        result += body[body.index('{'):]
    return start, end, text[start:end], result


BINARY_MERGE = '73e60adca07975de6e61b9e4917a4e9e35fcbf9c979d984e4f389cd858dbb276'


def binary_parts(text):
    """Extract the identical host-side merge after the scalar wait or vector barrier."""
    edits = []
    for name in ('Print_CubeData', 'Print_VectorData'):
        begin, end = function_span(text, name)
        start = text.index('            sprintf(\n                &raw mut operate1', begin, end)
        stop = finish_declaration(text, text.index('system(&raw mut operate as', start, end))
        part = text[start:stop]
        assert sha(operation_text(part).encode()) == BINARY_MERGE
        call = 'Port_finish_parts(fext, numprocs, digit, &mut operate, &mut operate1, &mut operate2);'
        edits.append((start, stop, part, call))
        if name == 'Print_CubeData':
            command = text.rindex('sprintf(', start, stop)
            cleanup = text[command:stop].replace('&raw mut operate as *mut ::core::ffi::c_char', 'operate.as_mut_ptr()')
            head = """unsafe fn Port_finish_parts(fext: *mut ::core::ffi::c_char, numprocs: i32, digit: i32,
    operate: &mut [::core::ffi::c_char; 300], operate1: &mut [::core::ffi::c_char; 300],
    operate2: &mut [::core::ffi::c_char; 300]) {
    if Port_output_grid::merge_parts(fext, numprocs, digit, operate1, operate2) {
"""
            edits.append((begin, begin, '', head + cleanup + '\n}\n}\n'))
    return replacements(text, edits)


def orbital_fields(text, binary):
    """Check complete generated methods before sharing text rows and borrowing the open stream."""
    from stress_providers import two_center_parameters

    assert "Port_finish_parts(" not in text and "Port_optimized_orbitals(" not in text

    if binary:
        text = binary_parts(text)
    edits = [optimized_orbitals(text, binary)]
    for name, digest in (BINARY_ORBITALS if binary else ORBITALS).items():
        start, end = function_span(text, name)
        body = text[start:end]
        assert sha(operation_text(body).encode()) == digest, name
        if name == 'Print_CubeData_CWF':
            call = 'wannier(fp, data)'
        elif name == 'Print_CubeCData_MO':
            call = 'complex_part(fp, data, op)'
        else:
            # The optional binary source has a text-only MO helper.
            shape = '[N1, N2, N3]' if name.endswith('MO2') else 'Port_output_grid::dimensions()'
            flag = 'CGlobals::OutData_bin_flag' if not binary and name.endswith('_MO') else '0'
            stream = 'fp.cast()' if binary else 'fp'
            call = f'orbital({stream}, data, data1, op, {shape}, {flag})'
        signature = two_center_parameters(body[:body.index('{')])
        result = signature + '{ Port_output_grid::' + call + '; }'
        edits.append((start, end, body, result))
    return replacements(text, edits)


def connect(name, text, record):
    if name not in UNITS:
        return text
    require_assertions()
    assert 'Port_output_grid' not in text and 'Port_cube_writer' not in text
    binary = name == VARIANT
    orbitals = ('out_Bulk_MO',) if binary else ('out_Bulk_MO', 'out_LNAO', 'out_LNBO')
    matches(r'\blet mut spinmax:', text, len(orbitals) + 2)
    matches(r'\bSet_Partial_Density_Grid\(', text, 2)
    edits, entries = [], []
    for function in (*OUTPUTS, *orbitals, PARTIAL):
        start, end = function_span(text, function)
        body = text[start:end]
        assert body.startswith('unsafe extern "C" fn ') and text[start - 1] == '\n', function
        if function == PARTIAL:
            result = partial_grid(text, body, binary)
        elif function in orbitals:
            result = diagonal(body, 1)
        else:
            entries.append(scalar_output(body, function, binary))
            result = ''
            if function == 'out_density':
                insertion = start
        edits.append((start, end, body, result))
    # Keep the private grid entries with their writer, including the partial
    # charge entry originally placed between orbital output and the CDM code.
    edits.append((insertion, insertion, '', writer(binary) + '\n'.join(entries)))
    result = replacements(text, edits)
    result = orbital_fields(result, binary)
    record['output_grid'] = dict(provider=OWNER, helper_source=HELPER, helper_sha256=file_sha(PACKAGE / HELPER),
                                 orbital_fields=BINARY_ORBITALS if binary else ORBITALS,
                                 optimized_operations=OPT_OPERATIONS, optimized_storage=OPT_STORAGE,
                                 writers=list(OUTPUTS), diagonal_bounds=(*orbitals, PARTIAL),
                                 partial_operations=PARTIAL_OPERATIONS)
    return result
