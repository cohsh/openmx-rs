"""Share the four private Stress routines after OpenMP restoration.

Each unit can be generated first. Compare against the sibling sources of the
program crate, never a previous generator invocation's in-memory state. Once
Stress imports a routine, its import records the checked definition and bindings
so that a provider-only regeneration can still check the deleted copy.
"""
import json
import re

import cluster_matrices
from command_archive import require_assertions, sha
from source_text import block_end, forwarding_parameters, function_span, matches, replacements, scope_ids
from unit_connection import PACKAGE, PROGRAM, STORAGE_MODULE
from identifier_audit import bracket_pairs, rust_tokens


CONSUMER = 'Stress'
PROVIDERS = {'dHNL_SO': 'Force', 'MPI_OLP': 'Force',
             'EH0_TwoCenter': 'Total_Energy', 'EH0_TwoCenter_at_Cutoff': 'Total_Energy'}
UNITS = frozenset((CONSUMER, *PROVIDERS.values()))
CALLS = {'dHNL_SO': 6, 'MPI_OLP': 1, 'EH0_TwoCenter': 2, 'EH0_TwoCenter_at_Cutoff': 1}
PUBLIC = 'pub(super) '
EXTERNAL = ['unsafe', 'extern', '"C"', '{', 'pub', '(', 'super', ')']


def providers(name):
    """Additional program units needed when selecting the consumer."""
    from occupation_providers import OWNER, VARIANTS
    if name in VARIANTS:
        return (OWNER,)
    import mixing_weights
    if name in mixing_weights.FUNCTIONS and name != mixing_weights.OWNER:
        required = ('Set_XC_Grid',) if name == 'Mixing_V' else ()
        return (*required, mixing_weights.OWNER)
    if name == 'TRAN_Main_Analysis_NC':
        return ('TRAN_Main_Analysis',)
    return tuple(dict.fromkeys(PROVIDERS.values())) if name == CONSUMER else ()


def declarations(text, entry='#[no_mangle]'):
    """Index the generated imports, ABI declarations and storage outside the numerical bodies."""
    from header_cases import item_end

    head, marker, storage = text.partition(STORAGE_MODULE)
    assert marker and marker not in storage, 'expected one CGlobals module'
    header, marker, _ = head.partition(entry)
    assert marker, 'expected the public program entry'
    matches(r'^extern "C" \{', header)
    words = rust_tokens(header + STORAGE_MODULE + storage, literals=True)
    pair = bracket_pairs(words)
    items, globals_ = {}, {}
    first = words.index('CGlobals', words.index('mod'))
    last = pair[first + 1]
    assert last is not None
    # MPI_Comm and the predefined handle type in the extern declarations
    # must resolve to this module's ABI types. Unrelated imports can differ.
    assert words[first + 2:first + 6] == ['use', 'super', '::', '{']
    imports = words[first + 6:pair[first + 5]]
    assert 'as' not in imports and all(w == ',' or w.isidentifier() for w in imports)
    assert 'use' not in words[pair[first + 5] + 1:last]
    foreign = words.index('extern') + 2
    assert words[foreign] == '{' and pair[foreign] < first
    for i, word in enumerate(words):
        if first < i < last:
            if word == 'static' and words[i + 1] == 'mut':
                name = words[i + 2]
                assert name not in globals_, f'duplicate storage for {name}'
                # Only an external declaration with the same C linkage is
                # shareable. A same-named local static has different storage.
                start = i - len(EXTERNAL)
                if words[start:i] == EXTERNAL and words[start - 1] in (';', '}'):
                    end = item_end(words, pair, i)
                    if words[end + 1] == '}' and '=' not in words[i:end]:
                        globals_[name] = words[i:end + 1]
            continue
        if word == 'use' and words[i + 1] == 'std':
            statement = words[i:item_end(words, pair, i) + 1]
            for alias in ('Port_AtomicI32', 'Port_Ordering'):
                if alias in statement:
                    items[alias] = statement
        if word == 'fn':
            if not foreign < i < pair[foreign]:
                continue
        elif word not in ('struct', 'type', 'const') or words[i - 1] != 'pub':
            continue
        name = words[i + 1]
        if not name.isidentifier():
            continue
        start = i - int(words[i - 1] == 'pub')
        while start and words[start - 1].startswith('#['):
            start -= 1
        assert name not in items, f'duplicate declaration of {name}'
        items[name] = words[start:item_end(words, pair, i) + 1]
    return items, globals_, set(imports)


def bindings(context, operations):
    """Follow CGlobals references and their types, including MPI handles and linked functions."""
    items, globals_, imports = context
    selected, state = {}, {}
    pending = [operations]
    while pending:
        words = pending.pop()
        for i, word in enumerate(words):
            if word == 'CGlobals':
                assert words[i + 1] == '::'
                name = words[i + 2]
                assert name in globals_, f'expected shared C storage for {name}'
                if name not in state:
                    state[name] = globals_[name]
                    assert set(state[name][4:]).intersection(items) <= imports, name
                    pending.append(state[name])
            elif word in items and word not in selected:
                selected[word] = items[word]
                pending.append(selected[word])
    return dict(globals=state, declarations=selected)


def two_center_parameters(signature):
    """Shared internal parameters on the CPU ABI. Preserve mutability of the output pointer."""
    return forwarding_parameters(signature).replace('::core::ffi::c_int', 'i32').replace('::core::ffi::c_double', 'f64')


def worker_locals(text, name):
    """Remove only zero-initialized outer copies shadowed in every use by an OpenMP private binding."""
    if name not in ('EH0_TwoCenter_at_Cutoff', 'Calc_EXC_EH1'):
        return text
    start, end = function_span(text, name)
    body = text[start:end]
    names = ['OMPID', 'Nthrds', 'Nprocs']
    if name == 'EH0_TwoCenter_at_Cutoff':
        names.append('n1')
    edits = []
    for local in names:
        declaration = f'let mut {local}: ::core::ffi::c_int = 0;'
        found = list(re.finditer(declaration, body))
        assert len(found) in (1, 2), (name, local)
        worker = found[-1]
        scope = body.rindex('{', 0, worker.start())
        limit = block_end(body, scope)
        words = rf'\b{local}\b'
        assert len(re.findall(words, body[scope:limit])) == len(re.findall(words, body)) - len(found) + 1
        if len(found) == 2:
            outer = found[0]
            assert outer.end() < scope
            edits.append((*outer.span(), outer[0], ''))
    body = replacements(body, edits)
    if name == 'EH0_TwoCenter_at_Cutoff' and edits:
        # Both parameters are already present at entry. The only preceding
        # local initializers are scalar zeroes, a null pointer and an atomic zero.
        lookup = 'ban = *CGlobals::Spe_Spe2Ban.offset(wan1 as isize);'
        declaration = 'let mut ban: ::core::ffi::c_int = 0;'
        assert body.count(lookup) == body.count(declaration) == 1
        assert body.index(declaration) < body.index(lookup)
        assert len(re.findall(r'\bban\b', body[:body.index(lookup)])) == 1
        body = body.replace(lookup, '').replace(declaration, 'let ' + lookup)
    return text[:start] + body + text[end:]


def routine(text, name):
    """Keep every token, including literals and ABI, except the numbers of unreferenced C labels."""
    start, end = function_span(text, name)
    prefix = text[text.rfind('\n', 0, start) + 1:start]
    assert prefix in ('', PUBLIC) and text.startswith(f'unsafe extern "C" fn {name}(', start), name
    start -= len(prefix)
    assert not text[:start].rstrip().endswith(']'), f'review attributes on {name}'
    definition = worker_locals(text[start + len(prefix):end], name)
    signature, body = definition.split('{', 1)
    # The shared two-center entries take fixed scalar indices and a
    # mutable destination. Binding mutability is local to the function.
    if PROVIDERS[name] == 'Total_Energy':
        signature = two_center_parameters(signature)
    declaration = rust_tokens(signature, literals=True)
    # A visibility change can make rustfmt wrap the argument list.
    if declaration[-2:] == [',', ')']:
        del declaration[-2]
    labels = scope_ids(body)
    operations = ["'port_c_scope" if word in labels else word for word in rust_tokens(body, literals=True)]
    assert 'static' not in operations, f'review local storage in {name}'
    return start, end, prefix, declaration, operations


def checked(function, owner, stress, *, published=False):
    """Check the provider and the local definition or its previously issued import."""
    name = PROVIDERS[function]
    source, context = owner
    text, other = stress
    a, b, visibility, signature, operations = routine(source, function)
    if published:
        assert visibility == PUBLIC, f'{name}::{function} is not visible to Stress'
    for module in (source, text):
        matches(rf'^[ \t]*{function}\s*\(', module, CALLS[function])
        # Reject shadowing, another import or a qualified bypass. The only
        # remaining occurrence is the definition or its replacement import.
        matches(rf'\b{function}\b', module, CALLS[function] + 1)
    shared = bindings(context, signature + operations)
    assert shared == bindings(other, signature + operations), f'review shared declarations for {function}'
    data = dict(signature=signature, operations=operations, **shared)
    digest = sha(json.dumps(data, sort_keys=True, separators=(',', ':')).encode())
    imported = f'// Shared definition SHA-256 {digest}\nuse super::{name}::{function};'
    if re.search(rf'\bfn\s+{function}\b', text):
        assert not published, f'unshared definition in Stress for {function}'
        start, end, prefix, declaration, body = routine(text, function)
        assert not prefix and signature == declaration, f'review declaration of {function}'
        assert operations == body, f'review operations in {function}'
    else:
        found, = matches('^' + re.escape(imported) + '$', text)
        start, end = found.span()
    note = dict(provider=name, sha256=digest, globals=sorted(shared['globals']),
                declarations=sorted(shared['declarations']))
    return (a, b, visibility), (start, end, imported), note


def module(text):
    return text, declarations(text)


def siblings(path, name, text):
    """Only open the other side of the selected pairs."""
    modules = {name: module(text)}
    for peer in providers(name) or (CONSUMER,):
        modules[peer] = module(path.with_name(peer + '.rs').read_text(encoding='utf-8'))
    return modules


INVERSE = '59f75ff16935cd79d5585a7ae7f4dd64beca35db67bb81c8637a3cd9381404b8'
INVERSE_ABI = '75e23a41b1f50d7b5d54f3f847e5e79d8991a3858501e68a8b9410dd8ab4e67d'


def inverse(name, text, record):
    """Preserve the private Mixing_V entry used by the unit observer."""
    from source_text import operation_text

    start, end = function_span(text, 'Inverse')
    body = text[start:end]
    public = name == 'Set_XC_Grid'
    assert body.startswith('pub ' if public else 'unsafe ')
    assert text[:start].rstrip().endswith('#[no_mangle]') == public
    # The generated row allocator binds one fresh local in each copy.
    unqualified = body.removeprefix('pub ')
    fresh, = re.findall(r'let (fresh[0-9]+) = &raw mut \*da\.offset', unqualified)
    assert re.findall(r'\bfresh[0-9]+\b', unqualified) == [fresh, fresh]
    normalized = operation_text(unqualified.replace(fresh, 'fresh4'))
    assert sha(normalized.encode()) == INVERSE, name
    abi = bindings(declarations(text), rust_tokens(body, literals=True))
    assert sha(json.dumps(abi, sort_keys=True).encode()) == INVERSE_ABI, name
    record['inverse'] = dict(provider='Set_XC_Grid', operations=INVERSE, bindings=INVERSE_ABI)
    if public:
        return text
    signature = forwarding_parameters(body[:body.index('{')])
    return text[:start] + signature + '{ super::Set_XC_Grid::Inverse(n, a, ia) }' + text[end:]


def connect(name, text, record):
    """Called after the individual OpenMP restorers and before writing the program modules."""
    if name not in UNITS:
        return text
    require_assertions()
    units = siblings(PACKAGE / PROGRAM / (name + '.rs'), name, text)
    edits, notes = [], {}
    for function, owner in PROVIDERS.items():
        if name not in (CONSUMER, owner):
            continue
        (a, _, visibility), (start, end, imported), notes[function] = checked(
            function, units[owner], units[CONSUMER])
        if name == CONSUMER:
            # Separate import groups so rustfmt keeps each proof with its import.
            if not text.startswith('\n\n', end):
                imported += '\n'
            edits.append((start, end, text[start:end], imported))
        elif not visibility:
            opening = text.index('{', a)
            before = text[a:opening]
            signature = two_center_parameters(before) if name == 'Total_Energy' else before
            edits.append((a, opening, before, PUBLIC + signature))
    result = replacements(text, edits)
    if name == 'Total_Energy':
        result = worker_locals(result, 'EH0_TwoCenter_at_Cutoff')
        result = worker_locals(result, 'Calc_EXC_EH1')
    record['stress_providers'] = notes
    return result


def definitions(path):
    """Drop-in reader for header_cases.definitions, preserving the matrix provider checks."""
    if path.stem != CONSUMER:
        from mixing_weights import definitions as mixer_definitions
        from wannier_providers import definitions as mesh_definitions
        return mesh_definitions(path, mixer_definitions(path, cluster_matrices.definitions(path)))
    require_assertions()
    text = path.read_text(encoding='utf-8')
    try:
        units = siblings(path, CONSUMER, text)
        edits = []
        for function, owner in PROVIDERS.items():
            (a, b, _), (start, end, imported), _ = checked(function, units[owner], units[CONSUMER], published=True)
            # Give the C entry checker the provider definition at the old
            # private site, without the provider's additional visibility.
            edits.append((start, end, imported, units[owner][0][a + len(PUBLIC):b]))
        return replacements(text, edits)
    except (AssertionError, OSError, IndexError, ValueError) as error:
        raise ValueError(f'Cannot verify shared Stress definitions in {path.name}: {error}') from error
