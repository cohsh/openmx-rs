"""Restore the OpenMP regions of Krylov and share the repeated products of the x86 CPU build."""
import re

from command_archive import file_sha
from Divide_Conquer_openmp import restore_remaining
from openmp_regions import without_white_space
from site_environment import upstream_bytes
from source_text import block_end, function_span, operation_text, replaced, replacements, substituted, tokens_pattern
from unit_connection import EXPORTED_STATIC, PACKAGE, STORAGE_MODULE, adapted_frontend, sha

PRODUCTS = 'runtime/source/port_krylov.rs'
PRODUCTS_SHA256 = '3f1a0d1e7381838a8111e443b1bfed79ba269b90842c7c46cbd5da31f277ecc8'
CLOCKS = [f'time{number}' for number in range(2, 12)]
NEVER = ('Original measure_time==1 && OMPID==0 branch (Krylov.c:886-1244); measure_time is 0. Even if enabled, worker 0 is '
         'the only writer of the shared accumulators.')
SERIAL = 'Commented-out pragma in Krylov_Col_trd; the original block is serial.'
REGIONS = {773: dict(views=CLOCKS, dead_views=dict.fromkeys(CLOCKS, NEVER)),
           **dict.fromkeys((1343, 1530, 7720, 8137, 9081, 9347), {})}


def restore(unit):
    return restore_remaining(
        unit, REGIONS, 'DFT.c:771/941 Solver 8 "scf" and DFT.c:1967/1970 "dos"; Krylov_Col_trd when '
                       'atomnum<=NUMPROCS_MPI_COMM_WORLD and openmp_threads_num>1.',
        commented={5958: SERIAL, 6536: SERIAL, 6729: SERIAL})


def prepare_frontend(name, data, folder, reference):
    """Give C2Rust the SSE2 declarations used here without unrelated MMX definitions from emmintrin.h."""
    assert name == 'Krylov'
    header = upstream_bytes(reference, 'source/mimic_sse.h')
    # The release supplies prototypes for exactly these operations. Use the vector type of the native build.
    prototypes = [line for line in header.decode().splitlines() if line.startswith('extern ')]
    assert len(prototypes) == 7
    declarations = '\n'.join(['typedef double __m128d __attribute__((vector_size(16)));', *prototypes])
    active = replaced(data, b'#include <emmintrin.h>', b'')
    return adapted_frontend(name, data, folder, dict(prototypes_sha256=sha(header)), declarations, active)


def share_products(text):
    """Replace each unrolled loop and its tail together, after the work-sharing clauses have been restored."""

    # Pin all translated operations, including outer bounds, initialization and stores.
    # Scope numbers and formatting are outside this comparison. The declarations of shared
    # variables are checked separately against their owners.
    body = text.partition(STORAGE_MODULE)[0]
    operations = operation_text(body)
    assert sha(operations.encode()) == '95e2579513041c8117b120a7b5ab48803edbb92e2b9934dc17cdc1da6c368c4b', 'Review changed Krylov operations before sharing them'

    assert file_sha(PACKAGE / PRODUCTS) == PRODUCTS_SHA256, 'Review changed Krylov products'
    # The entry records the operand layout of the four-row loop and the destination of its last scalar row.
    def patch(block, rows, dest):
        return f'patch(Mc_AN, ct_AN, MP, can, {{shell}}, {block}, {rows}, {dest}, {{clock}})'

    def orbitals(layer):
        return f'Port_products::orbital(Krylov_U, spin, Mc_AN, {layer}, KU_d1, KU_d2)'

    def embedded(start, end):
        return (f'embedding(Mc_AN, rl0, rl, {start}, {end}, {orbitals("rl0")}, tmpvec1, '
                '*(*EC_matrix.offset(spin as isize)).offset(Mc_AN as isize))')

    h = '*Hks.offset(spin as isize)'
    layer = '*U0.offset(rl0 as isize)'
    rows = 'Port_products::Input::Rows'
    packed = patch(h, orbitals('rl'), 'tmpvec1')
    products = (
        patch(h, f'{rows}(tmpvec0)', 'tmpvec1'),
        'inverse(Mc_AN, Msize2, invS, tmpvec1, tmpvec0)',
        patch('OLP0', f'{rows}(tmpvec0)', 'tmpvec2'),
        f'project(Mc_AN, Msize2, {layer}, tmpvec2, tmpmat0, None, false)',
        patch('OLP0', f'{rows}(*U0.offset(rl as isize))', 'tmpvec1'),
        f'project(Mc_AN, Msize2, {layer}, tmpvec1, FS, Some((rl0, rl)), false)',
        'rotate(Mc_AN, i, Utmp, FS, U0)',
        packed, embedded('None', 'Msize'), packed, embedded('Some(Msize)', 'Msize2'),
        patch('OLP0', f'{rows}(vec)', 'workvec'),
        'project(Mc_AN, Msize2, vec, workvec, tmpmat0, Some((0, 0)), true)',
    )
    # Serial and threaded functions share these products. The serial version of the second rotation
    # is under if (0) and the frontend omits it.
    order = [0, 1, 2, 3, 4, 5, 6, 4, 5, 7, 8, 9, 10, 11, 12]
    order += [*order[:9], 6, *order[9:]]
    starts = list(re.finditer(r"'port_c_scope_\d+:\s*\{\s*(m1|m|i)\s*=\s*[01]\s+as[^;]+;\s*while\s+\1\s*<", text))
    sites = list(re.finditer(r"'port_c_scope_\d+:\s*\{\s*i\s*=[^;]+;\s*while\s+i\s*<=\s*(?:fan|can)\s*\{", text))
    edits = []
    marks = re.finditer(r'\bmmSum00\s*=\s*_mm_setzero_pd\(\);', text)
    for mark, index in zip(marks, order, strict=True):
        start = next(m.start() for m in reversed(starts) if m.start() < mark.start())
        split = block_end(text, text.index('{', start))
        end = block_end(text, text.index('{', text.index("'port_c_scope_", split)))
        original = text[start:end]
        assert original.count('_mm_mul_pd') == 8
        call = products[index]
        if call.startswith('patch('):
            start = next(m.start() for m in reversed(sites) if m.start() < start)
            end = block_end(text, text.index('{', start))
            original = text[start:end]
            assert original.count('CGlobals::RMI1') == 1 and original.count('_mm_mul_pd') == 8
            outer = index in (7, 9)
            shell = f'Some((fan, {str(index == 9).lower()}))' if outer else 'None'
            clock = 'None'
            if 'measure_time' in original:
                timer, = re.findall(r'\b(time[13])\s*\+=\s*etime\s*-\s*stime', original)
                clock = f'(measure_time == 1).then_some(&raw mut {timer})'
            call = call.format(shell=shell, clock=clock)
        edits.append((start, end, original, f'Port_products::{call};'))
    text = replacements(text, edits)
    # These unrolled temporaries are now the lanes and row indices of the shared product.
    temporary = r'\b(?:mm(?:Sum|Tmp)\d+|mmArr|mm[0-7]|rl0[0-7]|sum[0-7]|m1s)\b'
    text = re.sub(r'let mut ' + temporary + r'\s*:\s*(?:\[[^\]]+\]|[\w:]+)\s*=\s*(?:\[[^\]]+\]|[^;]+);', '', text)
    assert not re.search(temporary, text)
    text = workspace(text)
    text = paired_functions(text)
    text = join_patches(text)
    text = workers(text)
    text = basis_operations(text)
    text = spectral_weights(text)
    text = common_operations(text)
    text = share_embedding_entries(embedding_and_basis(text))
    text = spectrum_arrays(shared_arrays(text))
    text = bind_neighbors(text)
    text = common_layout(used_declarations(text))
    return text + '\nmod Port_products { include!("../port_krylov.rs"); }\n'


def workspace(text):
    """Share the saved inputs of the rotation and leave every bound with its original owner."""

    parallel = text.index('Original C8137 private bindings')
    start = text.rindex('crate::port_openmp::parallel(', 0, parallel)
    end = text.index(';', block_end(text, text.index('{', start))) + 1
    assert text[start:end].count('Port_products::rotate(') == 1
    text = text[:start] + 'Port_products::parallel_rotation(Mc_AN, Msize2, FS, U0);' + text[end:]
    label = r"'port_c_scope_\d+:\s*\{"
    allocation = r'\bUtmp\s*=\s*malloc\([^;]+;\s*' + label
    edits = []
    for found in re.finditer(allocation, text):
        start, end = found.start(), block_end(text, found.end() - 1)
        body = text[start:end]
        assert body.count('rlmax_EC') == 2 and body.count('EKC_core_size') == 1 and body.count('malloc') == 2
        edits.append((start, end, body, 'Utmp = Port_products::allocate(Mc_AN);'))
    assert len(edits) == 4
    for found in re.finditer(r'free\(Utmp as [^;]+;', text):
        start = text.rindex("'port_c_scope_", 0, text.rindex("'port_c_scope_", 0, found.start()))
        body = text[start:found.end()]
        assert body.count('free(') == 2 and 'rlmax_EC' in body and '*Utmp.offset(' in body
        edits.append((start, found.end(), body, 'Port_products::release(Mc_AN, Utmp);'))
    assert len(edits) == 8
    for found in re.finditer(r'Port_products::rotate\(', text):
        mark = text.rindex('*Utmp.offset(rl as isize)', 0, found.start())
        start = list(re.finditer(label, text[:mark]))[-4].start()
        body = text[start:found.start()]
        assert 'rlmax_EC' in body and 'EKC_core_size' in body and '*U0.offset' in body
        assert block_end(text, text.index('{', start)) == len(text[:found.start()].rstrip())
        edits.append((start, found.start(), body, ''))
    assert len(edits) == 10
    return replacements(text, edits)


def used_declarations(text):
    """Keep the shared storage with its owner. Import only the symbols this unit uses."""

    head, marker, tail = text.partition(STORAGE_MODULE)
    assert marker
    # Port_link already requires x86-64. Keep only that target's SSE2 imports.
    head = substituted(r'#\[cfg\(target_arch = "x86"\)\]\s*pub use ::core::arch::x86::\{[^}]+\};\s*'
                       r'#\[cfg\(target_arch = "x86_64"\)\]\s*(?=pub use ::core::arch::x86_64::)', '', head)
    needed = set(re.findall(r'\bCGlobals::(\w+)', head))
    declaration = r'unsafe extern "C"\s*\{\s*pub\(super\) static mut (\w+)\s*:[^{}=]+;\s*\}'
    tail = re.sub(declaration, lambda m: m[0] if m[1] in needed else '', tail)
    # The vector header also brings in unused inline definitions from the system headers.
    for match in reversed(list(re.finditer(r'#\[inline\]\s*unsafe extern "C" fn (__(?:bswap_\d+|uint\d+_identity))\(', head))):
        assert head.count(match[1]) == 1
        head = head[:match.start()] + head[block_end(head, head.index('{', match.end())):]
    return head + marker + tail


def paired_functions(text):
    """Share the bodies of the serial and threaded entry points, checking every difference first."""

    def rust_type(value):
        return (value.replace('::core::ffi::c_double', 'f64').replace('::core::ffi::c_int', 'i32')
                .replace('*mut *mut f64', 'Port_products::Matrix'))

    def normalized(body):
        return operation_text(re.sub(r'\bfresh\d+\b', 'fresh', body))

    def scope(body, marker, var):
        begin = body.index(marker)
        start = list(re.finditer(rf"'port_c_scope_\d+:\s*\{{\s*{var}\s*=\s*0\s+as[^;]+;\s*while\s+{var}\s*<", body[:begin]))[-1].start()
        end = block_end(body, body.index('{', start))
        assert start < begin < end
        return body[start:end]

    def extract(body, serial, threaded):
        assert body.count(serial) == 1
        return body.replace(serial, 'if Port_threaded { ' + threaded + ' } else { ' + serial + ' }')

    edits = []
    for name in ('Krylov_IOLP', 'S_orthonormalize_vec', 'Generate_pMatrix', 'Generate_pMatrix2'):
        signature = None
        common = 'Port_' + name
        bodies = []
        for threaded in (False, True):
            entry = name + '_trd' * threaded
            start, end = function_span(text, entry)
            brace = text.index('{', start)
            header = text[start:brace]
            params = re.findall(r'\bmut\s+(\w+)\s*:\s*([^,)]+)', header)
            assert params and (signature is None or params == signature)
            signature = params
            wrapper = ''
            if not threaded:
                declared = ', '.join(k + ': ' + rust_type(v) for k, v in params)
                wrapper = f'Port_entries!({name}, {name}_trd, {common}, {declared});'
            edits.append((start, end, text[start:end], wrapper))
            body = text[brace+1:end-1]
            if threaded:
                body = substituted(r'let mut info\s*:[^;]+;', '', body)
                for m in reversed(list(re.finditer(r'info\s*=\s*Eigen_lapack_d\(([^;]+)\);', body))):
                    stop = block_end(body, body.index('{', m.end()))
                    seq = body[m.start():stop]
                    calls = re.findall(r'Eigen_lapack_([dxr])\(([^;]+)\);', seq)
                    assert [(key, normalized(args)) for key, args in calls] == [(key, normalized(m[1])) for key in 'dxr']
                    assert seq.count('if info != 0') == 2
                    body = body[:m.start()] + 'Eigen_lapack(' + m[1] + ');' + body[stop:]
            bodies.append(body)
        serial, threaded = bodies
        distinct = []
        if name == 'Generate_pMatrix':
            threaded = threaded.replace('S_orthonormalize_vec_trd(', 'S_orthonormalize_vec(')
            # The workers own a private temporary matrix. Keep the allocation and original work distribution.
            a = threaded.index('crate::port_openmp::parallel(')
            b = threaded.index(';', block_end(threaded, threaded.index('{', a))) + 1
            team = threaded[a:b]
            for var in ('OMPID', 'Nthrds', 'Nprocs'):
                threaded = re.sub(rf'let mut {var}\s*:[^;]+;', '', threaded, count=1)
            old = scope(serial, 'rl0 = rl;', 'rl')
            distinct.append((old, team))
            distinct.append((scope(serial, 'Port_products::rotate(', 'i'),
                             'Port_products::parallel_rotation(Mc_AN, Msize2, FS, U0);'))
        if name == 'Generate_pMatrix2':
            after = serial.index('Eigen_lapack(')
            pos = serial.index('m1 = rl0', after)
            old = scope(serial[after:], serial[pos:pos+14], 'i')
            distinct.append((old,scope(threaded, 'Port_products::rotate(', 'i')))
        for old, new in distinct:
            assert new in threaded
            threaded = threaded.replace(new, old)
        assert normalized(serial) == normalized(threaded), name
        for old, new in distinct:
            serial = extract(serial, old, new)
        serial = serial.replace('Eigen_lapack(', 'Port_products::diagonalize(Port_threaded, ')
        if 'S_orthonormalize_vec(' in serial:
            at = serial.index('let mut Gh_AN:')
            choose = 'let Port_orthonormalize = if Port_threaded { S_orthonormalize_vec_trd } else { S_orthonormalize_vec };'
            serial = serial[:at] + choose + serial[at:].replace('S_orthonormalize_vec(', 'Port_orthonormalize(')
        def parameter(k):
            # Parameters are mutable only when the generated body writes or borrows them.
            mutable = re.search(rf'(&raw mut |&mut ){k}\b|\b{k}\s*[-+*/%]?=(?!=)', serial)
            return ('mut ' if mutable else '') + k

        names = ', '.join(parameter(k) for k, _ in signature)
        types = ', '.join(rust_type(v) for _, v in signature)
        start, end, before, wrapper = edits[-1]
        implementation = (f'\nunsafe fn {common}(Port_threaded: bool, ({names}): ({types})) {{\n'
                          f'{serial}\n}}\n')
        edits[-1] = start, end, before, wrapper + implementation
    # The original names and arguments stay at both private entries. One signature supplies both forwarders.
    entries = """macro_rules! Port_indices {
    ($($index:ident),+) => { $(let mut $index: ::core::ffi::c_int = 0;)+ };
}
macro_rules! Port_entries {
    ($serial:ident, $threaded:ident, $body:ident, $($arg:ident: $ty:ty),+) => {
        unsafe extern "C" fn $serial($($arg: $ty),+) { $body(false, ($($arg),+)); }
        unsafe extern "C" fn $threaded($($arg: $ty),+) { $body(true, ($($arg),+)); }
    };
}
"""
    text = replacements(text, edits)
    at = text.index('Port_entries!')
    return text[:at] + entries + text[at:]


def join_patches(text):
    """Combine clearing, neighborhood products and their projections at each original call site."""

    edits = []
    loops = list(re.finditer(r"'port_c_scope_\d+:\s*\{\s*n\s*=\s*0\s+as[^;]+;\s*while\s+n\s*<", text))
    for site in re.finditer(r'Port_products::patch\(', text):
        start = next(m.start() for m in reversed(loops) if m.start() < site.start())
        end = text.index(';', site.start()) + 1
        clear, call = text[start:site.start()], text[site.start():end]
        assert 'Msize2' in clear and 'EKC_core_size' in clear and '0.0f64' in clear
        assert block_end(text, text.index('{', start)) == len(text[:site.start()].rstrip())
        if 'U0.offset(rl ' in call:
            end = block_end(text, text.index('{', end))
            assert 'Port_products::project(' in text[start:end] and 'Some((rl0, rl))' in text[start:end]
            call = 'Port_products::basis(Mc_AN, ct_AN, MP, can, Msize2, OLP0, U0, tmpvec1, FS, rl);'
        elif 'Some((fan,' in call:
            last = text.index('Port_products::embedding(', end)
            loop = text.rindex("'port_c_scope_", end, text.rindex("'port_c_scope_", end, last))
            end = block_end(text, text.index('{', loop))
            outer = 'true' if 'Some((fan, true))' in call else 'false'
            clocks = 'None'
            if 'measure_time' in call:
                after = text.index('if measure_time', end)
                end = block_end(text, text.index('{', after))
                timer, = re.findall(r'\b(time[24])\s*\+=\s*etime\s*-\s*stime', text[after:end])
                first, = re.findall(r'&raw mut (time[13])', call)
                clocks = f'(measure_time == 1).then_some((&raw mut {first}, &raw mut {timer}))'
            call = (f'Port_products::shell(Mc_AN, ct_AN, MP, fan, can, {outer}, spin, rl, KU_d1, KU_d2, '
                    f'Hks, Krylov_U, Msize, Msize2, tmpvec1, EC_matrix, {clocks});')
        else:
            call = call.replace('MP, can,', 'MP, can, Msize2,')
        edits.append((start, end, text[start:end], call))
    assert len(edits) == 10
    return replacements(text, edits)


def workers(text):
    """Hand the column and layer loops to the shared worker with the original scratch dimensions."""

    edits = []
    for region in (7720, 9081, 9347):
        marker = text.index(f'Original C{region} private bindings')
        start = text.rindex('crate::port_openmp::parallel(', 0, marker)
        end = text.index(';', block_end(text, text.index('{', start))) + 1
        body = text[start:end]
        call, = re.findall(r'Port_products::(?:basis|shell)\([^;]+;', body)
        assert 'rl += Nthrds' in body and 'Msize2_max' in body and 'tmpvec1' in body
        rows = 'CGlobals::EKC_core_size_max' if region == 7720 else 'EKC_core_size_max'
        assert rows in body
        replacement = (f'Port_products::parallel({rows}, Msize2_max, *CGlobals::rlmax_EC.offset(Mc_AN as isize), '
                       f'|rl, tmpvec1| {{ {call} }});')
        edits.append((start, end, body, replacement))
    text = replacements(text, edits)
    edits = []
    for mark in re.finditer(r'Port_products::diagonalize\(Port_threaded, \s*tmpmat0,', text):
        start = text.rindex('if *CGlobals::EKC_core_size', 0, mark.start())
        end = block_end(text, text.index('{', text.index('else', start)))
        body = text[start:end]
        assert '== 1 as' in body and '1.0f64;' in body and 'ko.offset' in body
        edits.append((start, end, body, 'Port_products::solve_core(Port_threaded, Mc_AN, tmpmat0, ko);'))
    assert len(edits) == 2
    return replacements(text, edits)


def basis_operations(text):
    """Join allocations, releases, core solves and complete sweeps over the levels of the basis."""

    edits = []
    for m in re.finditer(r'Utmp = Port_products::allocate\(Mc_AN\);', text):
        start = text.rindex('KU_d1 =', 0, m.start())
        end = block_end(text, text.index('{', m.end()))
        body = text[start:end]
        assert body.count('malloc(') == 3 and '0.0f64' in body
        edits.append((start, end, body, '(KU_d1, KU_d2, Utmp, U0) = Port_products::workspace(Mc_AN, Msize2);'))
    for m in re.finditer(r'Port_products::release\(Mc_AN, Utmp\);', text):
        end = text.index(';', text.index('free(U0 as', m.end())) + 1
        body = text[m.start():end]
        assert body.count('free(') == 3
        edits.append((m.start(), end, body, 'Port_products::finish(Mc_AN, Utmp, U0);'))
    for m in re.finditer(r'Port_products::solve_core\(', text):
        end = block_end(text, text.index('{', m.end()))
        body = text[m.start():end]
        assert 'cutoff_value' in body and 'iko.offset' in body and 'ZeroNum += 1' in body
        debug = '(error_check == 1).then_some(rl)' if 'printf(' in body else 'None'
        edits.append((m.start(), end, body,
                      f'ZeroNum = Port_products::solve_core(Port_threaded, Mc_AN, tmpmat0, ko, iko, cutoff_value, {debug});'))
    for m in re.finditer(r'Port_products::rotate\(', text):
        start = text.rindex("'port_c_scope_", 0, text.rindex("'port_c_scope_", 0, m.start()))
        end = block_end(text, text.index('{', start))
        assert 'Msize2' in text[start:end] and 'i += 1' in text[start:end]
        edits.append((start, end, text[start:end], 'Port_products::rotate_columns(Mc_AN, Msize2, Utmp, FS, U0);'))
    serial = 'Port_products::basis(Mc_AN, ct_AN, MP, can, Msize2, OLP0, U0, tmpvec1, FS, rl);'
    for m in re.finditer(re.escape(serial), text):
        if text[m.start()-4:m.start()] == '| { ':
            continue
        start = text.rindex("'port_c_scope_", 0, text.rindex("'port_c_scope_", 0, m.start()))
        end = block_end(text, text.index('{', start))
        assert 'rl += 1' in text[start:end]
        scratch = 'None'
        prior = text.rfind('if Port_threaded {', 0, start)
        if prior >= 0 and text[prior:start].count(serial) == 1:
            start = prior
            end = text.index('}', end) + 1
            scratch = 'Port_threaded.then_some(Msize2_max)'
        call = f'Port_products::build_basis(Mc_AN, ct_AN, MP, can, Msize2, OLP0, U0, tmpvec1, FS, {scratch});'
        edits.append((start, end, text[start:end], call))
    assert len(edits) == 10
    text = replacements(text, edits)
    for fragment in re.findall(r'Port_products::diagonalize\(Port_threaded, \s*FS,[^;]+;',text):
        bound, repeated = re.findall(r'\*(Msize[34])\.offset',fragment)
        assert bound == repeated
        text = text.replace(fragment, f'Port_products::solve_basis(Port_threaded, FS, ko, Mc_AN, {bound});')
    sites = list(re.finditer(r'if \*Msize\.offset\(Mc_AN as isize\) < \*Msize3\.offset\(Mc_AN as isize\)', text))
    edits = []
    for site in sites:
        end = text.index(';', block_end(text, text.index('{', text.index('else', site.end())))) + 1
        body = text[site.start():end]
        if 'Port_products::workspace(' in body:
            assert body.count('csize =') == 2 and body.count('40 as') == 2
            edits.append((site.start(), end, body,
                          '(csize, KU_d1, KU_d2, Utmp, U0) = Port_products::workspace(Mc_AN, Msize, Msize2, Msize3);'))
    assert len(edits) == 2
    return replacements(text, edits)


def shared_types(source):
    """Use the types before the initializers, including array lengths and pointer levels."""
    extents = dict(re.findall(r'pub const (\w+): ::core::ffi::c_int = (\d+);', source))
    owners = {}
    for entry in EXPORTED_STATIC.finditer(source):
        assert entry[1] not in owners
        declared = source[entry.end():source.index('=', entry.end())]
        declared = re.sub(r'super::(\w+)\s+as usize\b', lambda m: extents.get(m[1], m[0]), declared)
        owners[entry[1]] = without_white_space(declared)
    return owners


def common_layout(text):
    """Use the common header types and a single foreign block for shared storage."""

    head, sep, tail = text.partition(STORAGE_MODULE)
    assert sep
    # The program already has the OpenMX definitions of these header-only types.
    aliases = ('Type_DS_VNA', 'Type_Orbs_Grid', 'EXX_t', 'INTEGER', 'MPI_Comm', 'MPI_Datatype', 'MPI_Op', 'FILE', '_IO_lock_t', '__off_t', '__off64_t', 'size_t', '__uint16_t', '__uint32_t', '__uint64_t')
    for name in aliases:
        head = substituted(r'pub type ' + name + r'\s*=[^;]+;', '', head)
    head = substituted(r'#\[derive\(Copy,\s*Clone\)\]\s*#\[repr\(C\)\]\s*pub struct _IO_FILE\s*\{[^}]*\}',
                       'pub use crate::openmx_common::{size_t, __uint16_t, __uint32_t, __uint64_t, __off_t, __off64_t, _IO_FILE, _IO_lock_t, FILE};', head)
    head = substituted(r'#\[derive\(Copy,\s*Clone\)\]\s*#\[repr\(C\)\]\s*pub struct dcomplex\s*\{[^}]*\}',
                       'pub use crate::openmx_common::{Type_DS_VNA, Type_Orbs_Grid, EXX_t, EXX_Struct, dcomplex, INTEGER, _IO_wide_data, _IO_codecvt, _IO_marker, MPI_Comm, MPI_Datatype, MPI_Op, ompi_communicator_t, ompi_datatype_t, ompi_op_t, ompi_predefined_datatype_t, ompi_predefined_op_t};', head)
    for opaque in ('EXX_Struct', '_IO_wide_data', '_IO_codecvt', '_IO_marker', 'ompi_communicator_t', 'ompi_datatype_t',
                   'ompi_op_t', 'ompi_predefined_datatype_t', 'ompi_predefined_op_t'):
        tail = substituted(r'#\[repr\(C\)\]\s*pub struct ' + opaque + r'\s*\{[^}]*\}', '', tail)
    imports = re.compile(r'unsafe extern "C"\s*\{\s*(pub\(super\) static mut \w+\s*:[^{}=]+;)\s*\}')
    owners = shared_types((PACKAGE / 'runtime/source/src/openmx_common.rs').read_text())
    # Only the three MPI library symbols need external declarations.
    bindings = []
    def shared(match):
        name = re.search(r'\bstatic mut (\w+)', match[1])[1]
        if name.startswith('ompi_'):
            return match[0]
        actual = without_white_space(match[1].split(':', 1)[1][:-1])
        assert owners.get(name) == actual, (name, owners.get(name), actual)
        bindings.append(name)
        return ''
    tail = imports.sub(shared, tail)
    handles = set(re.findall(r'\bstatic mut (\w+)', tail))
    tail = re.sub(r'\}\s*unsafe extern "C"\s*\{(?=\s*pub\(super\) static mut)', '', tail)
    assert handles == {'ompi_mpi_op_sum', 'ompi_mpi_int', 'ompi_mpi_double'}
    for name in handles:
        head = re.sub(r'\bCGlobals::' + name + r'\b', 'Port_mpi::' + name, head)
    assert set(re.findall(r'\bCGlobals::(\w+)', head)) == set(bindings)
    tail = substituted(r'use super::\{[^}]+\};',
                       'use super::{ompi_predefined_datatype_t, ompi_predefined_op_t};', tail)
    return head + 'use crate::openmx_common::CGlobals;\nmod Port_mpi {' + tail


def spectral_weights(text):
    """Scale the eigenvalues of the basis and overlap with the original two numerators."""

    edits = []
    for call in re.finditer(r'Port_products::solve_basis\(Port_threaded, FS, ko, Mc_AN, (Msize[34])\);', text):
        start = text.index('ZeroNum =', call.end())
        end = block_end(text, text.index('{', start))
        body = text[start:end]
        assert 'if cutoff_value' in body and '1.0f64 / *ko.offset' in body and 'error_check' in body
        spin = 'Some(spin)' if 'sqrt(fabs(' in body else 'None'
        edits.append((start, end, body,
                      f'ZeroNum = Port_products::weights(ko, iko, *{call[1]}.offset(Mc_AN as isize), '
                      f'cutoff_value, Port_products::Report::Basis(Mc_AN, {spin}));'))
    assert len(edits) == 3
    return replacements(text, edits)


def common_operations(text):
    """Group the neighbor counts, timing around a single operation and the basis diagnostics."""

    counts = tokens_pattern('''
        ct_AN = *CGlobals::M2G.offset(Mc_AN as isize);
        fan = *CGlobals::FNAN.offset(ct_AN as isize);
        san = *CGlobals::SNAN.offset(ct_AN as isize);
        can = fan + san;
        wan = *CGlobals::WhatSpecies.offset(ct_AN as isize);
        ct_on = *CGlobals::Spe_Total_CNO.offset(wan as isize);
    ''')
    text, count = re.subn(counts, '(ct_AN, fan, san, can, wan, ct_on) = Port_products::neighbors(Mc_AN);', text)
    assert count >= 2
    begin = tokens_pattern('if measure_time == 1 as ::core::ffi::c_int { dtime(&raw mut Stime1); }')
    edits = []
    for marker in re.finditer(begin + r'\s*(Port_products::\w+\([^;]+;)', text):
        end = block_end(text, text.index('{',marker.end()))
        after = text[marker.end():end]
        if 'if measure_time' not in after:
            continue
        timer, = re.findall(r'(time\d+)\s*\+=\s*Etime1\s*-\s*Stime1;',after)
        edits.append((marker.start(), end, text[marker.start():end],
                      f'Port_products::timed(&raw mut {timer}, || {{ {marker[1]} }});'))
    assert len(edits) >= 3
    text = replacements(text, edits)
    edits = []
    for m in re.finditer(r'ZeroNum = Port_products::weights\([^;]+Some\(spin\)\)\);', text):
        end = block_end(text, text.index('{',m.end()))
        assert 'spin=%2d Mc_AN=%2d ZeroNum=%2d' in text[m.end():end]
        edits.append((m.start(), end, text[m.start():end], m[0]))
    assert len(edits) == 2
    return replacements(text, edits)


def embedding_and_basis(text):
    """A worker uses the same embedding blocks, with its own temporary row array."""

    edits = []
    for suffix, scratch in [('', 'tmpvec1, None'), ('_trd', 'tmpvec, Some((EKC_core_size_max, Msize2_max))')]:
        start, end = function_span(text, 'Embedding_Matrix' + suffix)
        brace = text.index('{', start)
        body = text[brace:end]
        assert body.count('Port_products::shell(') == 2 and body.count('tmp3 = tmp1 + tmp2;') == 1
        header = text[start:brace].replace('*mut *mut ::core::ffi::c_double', 'Port_products::Matrix')
        call = f'Port_products::embed(spin, Mc_AN, Hks, Krylov_U, EC_matrix, MP, Msize, Msize2, Msize3, {scratch});'
        edits.append((start,end,text[start:end],header + '{ ' + call + ' }'))
    for m in re.finditer(r'ZeroNum = Port_products::weights\([^;]+Some\(spin\)\)\);', text):
        end = m.end()
        for _ in range(2):
            end = block_end(text, text.index('{', end))
        old = text[m.start():end]
        assert 'iko.offset(j as isize)' in old and 'tmp1 =' in old and 'tmp2 =' in old
        edits.append((m.start(), end, old, 'ZeroNum = Port_products::scale_basis(Mc_AN, Msize3, spin, FS, ko, iko);'))
    assert len(edits) == 4
    return replacements(text, edits)


def share_embedding_entries(text):
    """The two entry points differ by their final workspace arguments."""
    entries = []
    for name in ('Embedding_Matrix', 'Embedding_Matrix_trd'):
        a, b = function_span(text, name)
        entries.append((a, b, text[a:b], ''))
    a, b, original, _ = entries[0]
    common = original[original.index('(') + 1:original.index('mut tmpvec1:')]
    assert common in entries[1][2]
    common = common.replace('::core::ffi::c_int', 'i32')
    common = re.sub(r'\bmut (\w+)\s*:(?!:)', r'\1:', common).strip().rstrip(',')
    entries[0] = (a, b, original, """
macro_rules! Port_embedding {
    ($serial:ident, $threaded:ident, $($arg:ident: $ty:ty),+) => {
        unsafe extern "C" fn $serial($($arg: $ty,)+ tmpvec1: Port_products::Matrix) {
            Port_products::embed($($arg,)+ tmpvec1, None);
        }
        unsafe extern "C" fn $threaded($($arg: $ty,)+ tmpvec: Port_products::Matrix,
                EKC_core_size_max: i32, Msize2_max: i32) {
            Port_products::embed($($arg,)+ tmpvec, Some((EKC_core_size_max, Msize2_max)));
        }
    };
}
Port_embedding!(Embedding_Matrix, Embedding_Matrix_trd, """ + common + ');')
    return replacements(text, entries)


def shared_arrays(text):
    """Reuse the same row allocation and deallocation for the basis, overlap and projection matrices."""
    edits = []
    for mark in re.finditer(r'\b(FS|tmpmat0)\s*=\s*malloc\(', text):
        name = mark[1]
        end = block_end(text, text.index('{',mark.end()))
        part = text[mark.start():end]
        assert part.count('malloc(') == 2 and 'EKC_core_size' in part
        levels = 'rlmax_EC2' if 'rlmax_EC2' in part else 'rlmax_EC'
        dimension = ('Port_products::size(Mc_AN) + 4' if name == 'tmpmat0' else
                     f'(*CGlobals::{levels}.offset(Mc_AN as isize) + 2) * Port_products::size(Mc_AN)')
        edits.append((mark.start(),end,part,f'{name} = Port_products::square({dimension});'))
        free = text.index(f'free({name} as',end)
        start = text.rindex("'port_c_scope_",end,text.rindex("'port_c_scope_",end,free))
        end = text.index(';',free)+1
        part = text[start:end]
        assert part.count('free(') == 2 and 'EKC_core_size' in part
        edits.append((start,end,part,f'Port_products::free_matrix({name}, {dimension});'))
    assert len(edits) == 10
    return replacements(text, edits)


def spectrum_arrays(text):
    """Keep each pair of eigenvalue arrays with the square matrix of the same order."""

    edits = []
    for mark in re.finditer(r'FS = Port_products::square\(\(\*CGlobals::(rlmax_EC2?)\.', text):
        levels = 'CGlobals::' + mark[1]
        end = text.index(';', text.index('iko = malloc(',mark.end())) + 1
        body = text[mark.start():end]
        assert body.count('malloc(') == 2 and body.count(levels) == 3
        edits.append((mark.start(), end, body, f'(FS, ko, iko) = Port_products::spectrum(Mc_AN, {levels});'))
        a = text.index('Port_products::free_matrix(FS,', end)
        b = text.index(';', text.index('free(iko as',a)) + 1
        body = text[a:b]
        assert body.count('free(') == 2 and levels in body
        edits.append((a, b, body, f'Port_products::free_spectrum(Mc_AN, {levels}, FS, ko, iko);'))
    assert len(edits) == 6
    return replacements(text, edits)


def bind_neighbors(text):
    """Bind each immutable neighborhood at the point where the original first fills it."""
    edits = []
    for name in ('Generate_pMatrix', 'Generate_pMatrix2', 'Krylov_IOLP'):
        start, end = function_span(text, 'Port_' + name)
        body = text[start:end]
        for key in ('ct_AN', 'fan', 'san', 'can', 'wan', 'ct_on'):
            body = substituted(rf'let mut {key}\s*:\s*::core::ffi::c_int\s*=\s*0;', '', body)
        # Keep the traversal indices together. rl1 was only declared in the CPU source.
        if name.startswith('Generate_pMatrix'):
            assert len(re.findall(r'\brl1\b', body)) == 1
            body = substituted(r'let mut rl1\s*:\s*::core::ffi::c_int\s*=\s*0;', '', body)
            body = substituted(r'let mut rl\s*:\s*::core::ffi::c_int\s*=\s*0;\s*let mut rl0\s*:\s*::core::ffi::c_int\s*=\s*0;',
                               'let (mut rl, mut rl0) = (0_i32, 0_i32);', body)
            for pointer in ('U0', 'Utmp'):
                body = substituted(rf'let mut {pointer}\s*:[^;]+;', '', body)
            body = replaced(body, '(csize, KU_d1, KU_d2, Utmp, U0) =', 'let (csize, KU_d1, KU_d2, Utmp, U0) =')
            indices = ('i', 'j', 'n', 'Anum', 'Bnum', 'k', 'ian', 'ih', 'kl', 'jg', 'ig', 'jan', 'm', 'm1', 'n1', 'ZeroNum')
            if name == 'Generate_pMatrix2':
                indices += ('rl_half',)
                for key in ('KU_d1', 'KU_d2', 'csize'):
                    body = substituted(rf'let mut {key}\s*:\s*::core::ffi::c_int\s*=\s*0;', '', body)
            else:
                declarations = ('Gh_AN', 'wanB', 'is', 'KU_d1', 'KU_d2', 'csize')
                statement = ' '.join(f'let mut {key}: ::core::ffi::c_int = 0;' for key in declarations)
                body = substituted(tokens_pattern(statement), 'Port_indices!(Gh_AN, wanB);', body)
            lines = ' '.join(f'let mut {key}: ::core::ffi::c_int = 0;' for key in indices)
            live = [key for key in indices if len(re.findall(rf'\b{key}\b', body)) > 1]
            body = substituted(tokens_pattern(lines), f"Port_indices!({', '.join(live)});", body)
        if 'tmpmat0 = Port_products::square(' in body:
            body = substituted(r'let mut tmpmat0\s*:[^;]+;', '', body)
            body = replaced(body, 'tmpmat0 = Port_products::square(', 'let tmpmat0 = Port_products::square(')
        for key in ('FS', 'ko', 'iko'):
            body = substituted(rf'let mut {key}\s*:[^;]+;', '', body)
        body = replaced(body, '(FS, ko, iko) =', 'let (FS, ko, iko) =')
        for key in ('tmp0', 'tmp1', 'tmp2', 'tmp3', 'dum'):
            if len(re.findall(rf'\b{key}\b', body)) == 1:
                body = substituted(rf'let mut {key}\s*:[^;]+;', '', body)
        marker = '(ct_AN, fan, san, can, wan, ct_on) = Port_products::neighbors'
        body = replaced(body, marker, 'let ' + marker)
        edits.append((start, end, text[start:end], body))
    return replacements(text, edits)
