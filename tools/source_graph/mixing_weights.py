"""One checked edit plan per unit, after OpenMP restoration and the XC inverse check."""
import json
import re

from command_archive import file_sha, require_assertions, sha
from identifier_audit import rust_tokens
from source_text import (block_end, finish_declaration, function_span, matches,
                         operation_text, replaced, replacements, scope_ids, substituted)
from stress_providers import bindings, declarations, two_center_parameters
from unit_connection import NULL_DEFINITION, PACKAGE, STORAGE, STORAGE_MODULE


OWNER = 'DIIS_Mixing_Rhok'
HELPER = 'runtime/source/port_mixing.rs'
# Each reference includes the signature, call arguments, literals, locals, loop
# order and every statement of the named input function, before any mixer edit.
FUNCTIONS = {
    'DIIS_Mixing_Rhok': {
        'DIIS_Mixing_Rhok': '0ecb881808ef8656b2bd741c0ee197e6318cf51b4832cb89238c75b3657facde',
        'DIIS_Mixing_Rhok_Normal': 'd22d96065ab555543d409dfe7e8499797a9c4dcd67ab42b91c05230513482605',
        'DIIS_Mixing_Rhok_NEGF': '274070b7884b8703b39cf78e819d6a5ccffb441cd6dee10549e3a82d95828f97',
        'Inverse': 'ec6272519264436214bf2024f49376b743d531f198d60b99b8576a62df54a4bf',
        'Complex_Inverse': '782b3f320081c913a0d757efe4de8fde8083afe6583c8d70d13b5b6e8d4c7044',
    },
    'Mixing_V': {
        'Mixing_V': '013c8c5c1d68841065c51a8f9328a99f16a3dd4313b3befc1380917e641c1dd1',
        'DIIS_Mixing_VKSk': 'dd922cfc5c9dd5c0e6c30e479b38ad99b8dd2030d8dc1e6b74d3742e2355593e',
        'Kerker_Mixing_VKSk': '35a73974206f21143e48bb22446638bd2d1d320eb716e46f8cee26a9dc4f55d1',
        'Inverse': 'e5cc1f6eb3ae83fffe5923cbf3daa13c7af04f1faf7de7cc2bed8da5144398b0',
        'Complex_Inverse': '5b825707863f46185347b1ded378b2db264d46e51b807648317da8645889382f',
    },
    'Kerker_Mixing_Rhok': {
        'Kerker_Mixing_Rhok': 'a56a10a026ae6730cf1260712ceaef4bf09649eeb358aa5028a1f45a08dd57b7',
        'Kerker_Mixing_Rhok_Normal': '422f4904297a2b381cb980cf3e759ece6806e388fc79b96cefc24487dc02acad',
        'Kerker_Mixing_Rhok_NEGF': '182087f17e3258519657ad2e1460e09bf8de66dcef0c8cded41fe574612bdea3',
    },
    'Simple_Mixing_DM': {
        'Simple_Mixing_DM': '0487f946281ac66a756e1b13435aacb54e302bf3c8dcf86112409162c9abeb54',
    },
    'Mixing_H': {
        'Simple_Mixing_H': '187b5bddb5865d6145b6f12b5345e7cc7678f9b68b6e0e979116bb3da2486e05',
    },
}
# Original foreign declarations and types, then the sorted referenced C storage.
ABI = {
    'DIIS_Mixing_Rhok': (
        'd63a4f8cf9afeb398350d5fe9ab9521132bddc1f7efbd74e548f502a4ef193a0',
        '288dbba64e1b60ffbc6016cb9fb2beca028e58fcd030dd7dc1dc336c746f1222'),
    'Mixing_V': (
        'd9fb26a58b1ffc814bedc14b455bde6e096aac044158027a9fe1f83f0f7505aa',
        '4c68170ccb03a4a8577c6329b12d4800daf2f22865f3dff1cad06f263aa26653'),
    'Kerker_Mixing_Rhok': (
        'c0d0a766d84020657511eff9eb3bd70ee3a441f41615eefd86c1bb1bc5e3150c',
        'c2913c983c183c097765ae3b65a32d7229c306cf64020442b53aa7b76fb275b7'),
    'Simple_Mixing_DM': (
        '18ddf328050e7e764f1d6d5887bda6b916bc1508cf5efc85d37db3b14aa5ced4',
        '4edbc3b2ca2b9b70106249a36a3fe9a237213400336a4b767a3ed476a3c569ad'),
    'Mixing_H': (
        '5f08a9f464765d8b0d9a9f370cad620cec1602d2350ac684e0f067c80105c08d',
        'a9f53166f050e2bbcaa72e987cf636ca2b2a2a0f93618b5f215e728a514d71d4'),
}

# Field and stage are attached to the declaration, never a call ordinal.
RECIPROCAL = {
    'DIIS_Mixing_Rhok_Normal': ('Density', 'diis'),
    'DIIS_Mixing_Rhok_NEGF': ('Transport', 'diis'),
    'Kerker_Mixing_Rhok_Normal': ('Density', 'kerker'),
    'Kerker_Mixing_Rhok_NEGF': ('Transport', 'kerker'),
    'DIIS_Mixing_VKSk': ('Potential', 'diis'),
    'Kerker_Mixing_VKSk': ('Potential', 'kerker'),
}
COMPLEX = '9259c0338ec9648582badba4b486a5e20496cf72dbae39c08aa4af1a810eeb5d'
OPAQUE = '1ea9484f8ddfbeba91973b299beb78cbd041733896a5ed09e6a58131f258329c'
SCALE = {
    'DIIS_Mixing_VKSk': '21fcec88652c0624c20a21574b60db63df72aa9da73b3c263720506ccf23e4fb',
    'Kerker_Mixing_VKSk': 'b5763feb144b8789a1d4e5aeff8e8731414e7e3f328ff87a838415ac295cb8de',
}
CHARGE = ('Mix_wgt', 'ReRhok', 'ImRhok', 'Residual_ReRhok', 'Residual_ImRhok',
          'ReVk', 'ImVk', 'ReRhoAtomk', 'ImRhoAtomk')
IMPORTERS = ('Kerker_Mixing_Rhok', 'Mixing_V')
IMPORT = f'use super::{OWNER}::{{Port_mixer, Port_mixing}};'


def fingerprint(text):
    # operation_text normalizes labels and formatting. Also bind the exact
    # spelling inside literals, in particular the format and memory labels.
    strings = re.findall(r'"(?:[^"\\]|\\.)*"', text)
    return sha((operation_text(text) + '\n' + '\n'.join(strings)).encode())


def inspect_unit(name, text, helper):
    spans, sections = {}, []
    for fn, digest in FUNCTIONS[name].items():
        a, b = function_span(text, fn)
        original = text[a:b]
        scope_ids(original)
        actual = fingerprint(original)
        assert actual == digest, (name, fn, 'review original signature and operations', actual)
        assert text[:a].rstrip().endswith('#[no_mangle]') == (fn == name), (name, fn)
        if fn in SCALE:
            # Preserve the original XC connector's narrower checks as well.
            start = original.index('G12 = CGlobals::rtv')
            stop = original.index('}', original.index('spinmax = 3 as', start)) + 1
            assert sha(operation_text(original[start:stop]).encode()) == SCALE[fn]
            assert not re.search(r'\b(?:G12|G22|G32|G0)\b', original[stop:])
        spans[fn] = (a, b)
        sections.append(original)
    return spans, check_bindings(name, text, '\n'.join(sections), helper)


def check_bindings(name, text, operations, helper):
    context = declarations(text)
    head = text[text.index('extern "C" {'):text.index('#[no_mangle]')]
    assert fingerprint(head) == ABI[name][0], (name, 'foreign declarations', fingerprint(head))
    storage_end = block_end(text, text.index(STORAGE_MODULE) + len(STORAGE_MODULE) - 1)
    assert fingerprint(text[storage_end:]) == OPAQUE, (name, 'opaque types')
    if name in (OWNER, *IMPORTERS, 'Mixing_H') or re.search(r'\bNULL\b', operations):
        matches('^' + re.escape(NULL_DEFINITION) + '$', text)
    names = set(re.findall(r'\bCGlobals::(\w+)', head + operations))
    if name == OWNER:
        # Moved accesses in the only include resolve in this unit's CGlobals.
        names.update(re.findall(r'\bG::(\w+)', helper))
    symbols = rust_tokens(operations, literals=True)
    for symbol in sorted(names):
        symbols.extend(('CGlobals', '::', symbol))
    reached = bindings(context, symbols)
    state = reached['globals']
    assert set(state) == names, (name, set(state) ^ names)
    storage = operation_text(''.join(''.join(state[key]) for key in sorted(state)))
    assert sha(storage.encode()) == ABI[name][1], (name, 'storage ABI', sha(storage.encode()))
    return sha(json.dumps(reached, sort_keys=True).encode())


def arguments(body, fn, potential=False):
    signature = body[:body.index('{')]
    first = 'SCF_iter' if fn.startswith('DIIS_') else 'Change_switch'
    names = (first, *(CHARGE[:1] if potential else CHARGE))
    assert tuple(re.findall(r'\b(\w+)\s*:(?!:)', signature)) == names, fn
    return signature, names


def dispatcher(body, fn, prefix):
    signature, names = arguments(body, fn)
    return (signature + '{\n'
            f'    let run = if {prefix}ordinary() {{ {fn}_Normal }} else {{ {fn}_NEGF }};\n'
            f'    run({", ".join(names)});\n' + '}')


def mixer_macro(body, fn):
    """Use the checked CPU signature for both stages and the two-argument potential subset."""
    signature, names = arguments(body, fn)
    head = replaced(two_center_parameters(signature), 'fn ' + fn + '(', 'fn $entry(')
    for name, slot in zip(names[:4], ('$step', '$weight', '$re', '$im'), strict=True):
        head = substituted(r'\b' + name + ':', slot + ':', head)
    # One optional group covers the eight pointer arguments and their only use.
    head = replaced(head, '$re:', '$( $re:')
    head = replaced(head, ')', ')? )').replace('\n', '\n        ')
    first = first_use(body)
    return """macro_rules! Port_mixer {
    ($entry:ident, $step:ident, $weight:ident, $view:ident($($field:ident, $re:ident, $im:ident)?),
     $stage:ident($($tail:expr),+ $(,)?) $(,)?) => {
        """ + head + """{
            """ + first + """
            Port_mixing::Waves::$view($(Port_mixing::Field::$field, [$re, $im],
                [Residual_ReRhok, Residual_ImRhok], [ReVk, ImVk], [ReRhoAtomk, ImRhoAtomk])?)
                .$stage(&raw mut firsttime, $step, $($tail),+);
        }
    };
}
pub(super) use Port_mixer;
"""


def timing_report(body):
    """Retain the provider's original diagnostic, including the format and promotion rules."""
    call, = matches(r'^ +printf\(', body)
    end = body.index(';', call.end()) + 1
    statement = body[call.start():end]
    assert re.findall(r'\btime[1-5]\b', statement[statement.index(',') + 1:]) == [
        'time1', 'time2', 'time3', 'time4', 'time5']
    return ('\nfn Port_report_mixing_times(enabled: bool, [time1,time2,time3,time4,time5]: [f64; 5]) {\n'
            '    if enabled {\n        unsafe {\n' + statement + '\n        }\n    }\n}\n')


def first_use(body):
    first, = matches(r'\bstatic mut firsttime\s*:[^;]+;', body)
    start = body.index('{') + 1
    assert start <= first.start() and not body[start:first.start()].strip()
    assert operation_text(first[0]) == operation_text(
        'static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;')
    return first[0]


def wrapper(body, fn):
    field, stage = RECIPROCAL[fn]
    potential = field == 'Potential'
    _, names = arguments(body, fn, potential)
    first_use(body)
    view = 'potential()' if potential else f'charge({field}, {names[2]}, {names[3]})'
    if stage == 'kerker':
        tail = names[1] + ', maxima_step'
    else:
        starter = 'Some(Kerker_Mixing_VKSk)' if potential else 'None'
        tail = f'maxima_step, measure_time == 1, Inverse, {starter}'
    return f'Port_mixer!({fn}, {names[0]}, {names[1]}, {view}, {stage}({tail}));'


def definitions(path, text):
    """Resolve the exact imported macro for the existing single-module C entry scan."""
    if path.stem not in IMPORTERS:
        return text
    require_assertions()
    try:
        source = path.with_name(OWNER + '.rs').read_text(encoding='utf-8')
        start, = matches(r'^macro_rules! Port_mixer \{', source)
        end = block_end(source, start.end() - 1)
        assert source[end:].lstrip().startswith('pub(super) use Port_mixer;')
        assert 'macro_rules! Port_mixer' not in text
        return replaced(text, IMPORT, source[start.start():end])
    except (AssertionError, OSError, ValueError) as error:
        raise ValueError(f'Cannot resolve mixer entries in {path.name}: {error}') from error


def local(body, density, prefix):
    """Keep the two distinct real-space residual and update kernels verbatim."""
    first = body.index('MPI_Comm_size(')
    before = body[:first]
    residual = 'My_Norm = 0.0f64;' if density else 'if SCF_iter < CGlobals::Num_Mixing_pDM'
    start, = matches(re.escape(residual), body)
    reduce, = matches(r'MPI_Allreduce\(', body)
    end = body.index('if Change_switch ==' if density else 'if (1 as ::core::ffi::c_int) < SCF_iter',
                     reduce.end())
    branch = block_end(body, body.index('{', end))
    keep = body[start.start():reduce.start()]
    tail = body[branch:]
    if density:
        # The checked zero assignment is the first use after the limit query.
        # Bind the accumulator there and drop its redundant inert initializer.
        keep = replaced(keep, residual, 'let mut ' + residual)
        last, = matches(r'^\s*nc_weight\[3 as ::core::ffi::c_int as usize\] = 1.0f64;', tail)
        tail = '\n    let nc_weight = [1.0_f64; 4];' + tail[last.end():]
    # Only inert initializers with no remaining reference outside the
    # checked replacement spans can be dropped. Keep all other bindings.
    live = set(rust_tokens(keep + tail))
    edits = []
    for match in re.finditer(r'^    let mut (\w+): ', before, re.M):
        key = match[1]
        if key in live and key != 'nc_weight' and not (density and key == 'My_Norm'):
            continue
        a = match.start()
        b = finish_declaration(before, a)
        assert before[a:b].endswith((' = 0;', ' = 0.;', ' = [0.; 4];')), key
        edits.append((a, b + 1, before[a:b + 1], ''))
    gate = 'Change_switch == 1' if density else '1 < SCF_iter'
    divisor = '' if density else ' / CGlobals::atomnum as f64'
    reload = '\n        Mix_wgt = CGlobals::Mixing_weight;' if density else ''
    return (replacements(before, edits) + f'let limits = {prefix}local_limits();\n    ' + keep +
            f'{prefix}remember({prefix}sum(My_Norm){divisor});\n'
            f'    if {gate} {{\n        {prefix}update(limits, {prefix}Rule::Ratio);{reload}\n    }}' + tail)


def complex_inverse(body, owner):
    fresh, = matches(r'let (fresh\d+) = &raw mut \*da\.offset', body)
    assert re.findall(r'\bfresh\d+\b', body) == [fresh[1]] * 2
    assert fingerprint(replaced(body, fresh[1], 'fresh', count=2)) == COMPLEX
    if owner:
        return 'pub(super) ' + body
    signature = two_center_parameters(body[:body.index('{')])
    return signature + '{\n    unsafe { super::' + OWNER + '::Complex_Inverse(n, a, ia, b, ib) }\n}'


def potential_entry(body):
    # Only the iteration dispatch, NormRD override and the clock interval survive.
    opening = body.index('{')
    enter, leave = matches(r'MPI_Barrier\(CGlobals::mpi_comm_level1\);', body, 2)
    start, end = enter.start(), leave.start()
    return (body[:opening] + '{\n'
            '    let mut TStime = 0.0;\n'
            '    crate::native::port_comm_info(CGlobals::mpi_comm_level1.cast());\n    ' +
            body[start:end] + 'crate::native::port_elapsed_after_barrier('
            'CGlobals::mpi_comm_level1.cast(), TStime)\n}')


def connect(name, text, record):
    if name not in FUNCTIONS:
        return text
    require_assertions()
    helper = PACKAGE / HELPER
    spans, linked = inspect_unit(name, text, helper.read_text(encoding='utf-8'))
    owner = name == OWNER
    prefix = 'Port_mixing::' if owner else f'super::{OWNER}::Port_mixing::'
    edits = []
    for fn, (a, b) in spans.items():
        body = text[a:b]
        if fn in RECIPROCAL:
            target = wrapper(body, fn)
        elif fn in ('Simple_Mixing_DM', 'Simple_Mixing_H'):
            target = local(body, fn == 'Simple_Mixing_DM', prefix)
        elif fn == 'Complex_Inverse':
            target = complex_inverse(body, owner)
        elif fn == 'Mixing_V':
            target = potential_entry(body)
        elif fn in (OWNER, 'Kerker_Mixing_Rhok'):
            target = dispatcher(body, fn, prefix)
        else:
            # Preserve the distinct real inverses.
            continue
        edits.append((a, b, body, target))
    if owner or name in IMPORTERS:
        # Definitions may trade places. Install the shared template before its first use.
        at = min(a for fn, (a, _) in spans.items() if fn in RECIPROCAL)
        if owner:
            fn = OWNER + '_Normal'
            normal = text[slice(*spans[fn])]
            adapter = mixer_macro(normal, fn) + timing_report(normal)
            adapter += '\npub(super) mod Port_mixing {\n    include!("../port_mixing.rs");\n}\n'
        else:
            adapter = IMPORT + '\n'
        edits.append((at, at, '', adapter))
    if name == 'Mixing_H':
        a = text.index(NULL_DEFINITION)
        b = a + len(NULL_DEFINITION)
        # Restore the program layout after checking the complete input preamble.
        last = function_span(text, 'Inverse0')[1]
        assert b < text.index('#[no_mangle]') < last <= text.index(STORAGE)
        assert not text[last:text.index(STORAGE)].strip()
        edits.extend([(a, b, NULL_DEFINITION, ''), (last, last, '', '\n' + NULL_DEFINITION)])
    result = replacements(text, edits)
    record['mixing_weights'] = dict(
        owner=OWNER, source=HELPER, sha256=file_sha(helper), bindings=linked,
        originals=FUNCTIONS[name], abi=ABI[name], opaque=OPAQUE,
        native={p: file_sha(PACKAGE / 'runtime/source' / p)
                for p in ('native.rs', 'port_elpa.rs', 'port_openmp.rs')},
        fields={fn: RECIPROCAL[fn] for fn in spans if fn in RECIPROCAL},
    )
    return result
