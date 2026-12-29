"""Header type projection for source declarations."""
from collections import Counter, defaultdict
from types import SimpleNamespace
from abc_col_identifiers import called
from exx_identifiers import (CACHE_DIR, DECLARATION_ONLY, INTERFACE, PATH_FIELDS, header_constants,
                             openmx_switches, path_arrays)
from exx_units import STEP_FUNCTIONS
from identifier_audit import Ctx, RustScan, bracket_pairs, c_parse, cpp_active, parameter_check, rust_tokens, strip_c
from source_text import function_span, original_tokens
STEP_ENTRIES = {unit: names[0] for unit, names in STEP_FUNCTIONS.items()}
VARIADIC = {'EXX_Log_StdOut', 'EXX_Log_StdErr', 'EXX_Log_Print'}


def c_type(words):
    """Project only the generated EXX types back into GCC's type system."""
    if words[:1] == ['['] and words[-3] == ';' and words[-2].isdigit() and words[-1] == ']':
        return f'{c_type(words[1:-3])}[{words[-2]}]'
    if words[:2] in (['*', 'mut'], ['*', 'const']):
        base = c_type(words[2:])
        assert words[1] == 'mut' or '*' not in base, words
        return ('const ' if words[1] == 'const' else '') + base + ' *'
    if words[:-1] == ['::', 'core', '::', 'ffi', '::'] and words[-1] in ('c_int', 'c_char', 'c_double'):
        return words[-1][2:]
    assert len(words) == 1 and words[0] in ('EXX_t', 'MPI_Comm', 'dcomplex', '...'), words
    return words[0]


def type_check(expression, expected):
    return f'_Static_assert(__builtin_types_compatible_p(__typeof__({expression}), {expected}), "{expression}");'


def bind_type(entry, expression, kind, checks):
    """One GCC check per symbol. All Rust views must have exactly that signature."""
    if 'type' not in entry:
        checks.append(type_check(expression, kind))
        entry['type'] = kind
    assert entry['type'] == kind, (expression, entry['type'], kind)


def init_arguments(words, scan, name):
    """OpenMX Init passes bare C names, including spec_n for Step1's spec_mul."""
    opening = words.index(name) + 1
    args = words[opening+1:bracket_pairs(words)[opening]]
    names = args[::2]
    assert args[1::2] == [','] * (len(names)-1), (name, args)
    t = scan.t
    start, = [i+1 for i, w in enumerate(t) if w == name and t[i-1] != 'fn' and t[i+1] == '(']
    spans = scan.split_top(start+1, scan.pair[start])
    for key, (a, b) in zip(names, spans, strict=True):
        expected = ['CGlobals', '::', key] if key.startswith('g_exx') else [key]
        if key in ('pvec', 'g_exx_cachedir'):
            expected = ['&', 'raw', 'mut', *expected, 'as', '*', 'mut', '::', 'core', '::', 'ffi', '::',
                        'c_double' if key == 'pvec' else 'c_char']
        assert t[a:b] == expected, (name, key, t[a:b])
    return names


def foreign_blocks(scan):
    t = scan.t
    return [(i, scan.pair[i]) for i, word in enumerate(t) if word == '{' and t[i-2:i] == ['extern', '"C"']]


def functions(unit, original, scan, headers, checks, rust):
    """Use declaration parameter names for imports, definition names for bodies."""
    t = scan.t
    source = c_parse(original)
    definitions = SimpleNamespace(fortran=False, functions=source.functions)
    foreign = foreign_blocks(scan)
    words = original_tokens(original)

    def counts(tokens, excluded):
        return Counter({k: v for k, v in called(tokens, (), excluded).items() if k in headers.declarations})

    c_calls = counts(words, ())
    c_calls.subtract(source.functions.keys() & headers.declarations.keys())
    calls = counts(t, ('fn',))
    assert calls == c_calls, (unit, 'EXX calls', calls - c_calls, c_calls - calls)
    if DECLARATION_ONLY in headers.declarations:
        assert DECLARATION_ONLY not in source.functions and not calls[DECLARATION_ONLY], unit
        assert t.count(DECLARATION_ONLY) == int(unit == INTERFACE), (unit, DECLARATION_ONLY)
        if unit == INTERFACE:
            i = t.index(DECLARATION_ONLY)
            assert t[i-2:i] == ['pub', 'fn'] and t[i-3] in (';', '{'), (unit, DECLARATION_ONLY)
            assert any(a < i < b for a, b in foreign), (unit, DECLARATION_ONLY)
    reads = Counter(w for i, w in enumerate(t) if w in headers.objects and t[i-2:i] == ['CGlobals', '::'])
    declared = source.globals & headers.objects.keys()
    expected = Counter(w for w in words if w in headers.objects)
    expected.subtract(declared)
    assert reads == expected, (unit, 'global references', reads - expected, expected - reads)
    bodies, imports = {}, {}
    for i, name in enumerate(t):
        if name not in headers.declarations or t[i-1] != 'fn':
            continue
        first, end = i + 2, scan.pair[i+1]
        external = any(a < i < b for a, b in foreign)
        stop = next(k for k in range(end+1, len(t)) if t[k] in (';', '{'))
        if not external and t[stop] == ';':  # the receiver trait, checked by rustc against its impl
            continue
        kind = 'extern_fn' if external else 'fn'
        params = scan.params(first, end, Ctx(fn=name), 'param')
        assert parameter_check(definitions, headers, name, kind, params) is None, (unit, name, kind, params)
        types, path = [], name
        for a, b in scan.split_top(first, end):
            if t[a:b] == ['self']:
                mutable = name == 'EXX_Free'
                receiver = ['*', 'mut' if mutable else 'const', 'EXX_t']
                trait = 'Port_EXX_mut_self' if mutable else 'Port_EXX_self'
                path = f'<{" ".join(receiver)} as {trait}>::{name}'
                types.append(receiver)
            else:
                types.append(t[a:b] if t[a] == '...' else t[t.index(':', a, b)+1:b])
        result = t[end+2:stop] if t[end+1] == '->' else []
        args = [c_type(arg) for arg in types]
        if not external or name == DECLARATION_ONLY:
            signature = ', '.join(' '.join(arg) for arg in types)
            returns = ' -> ' + ' '.join(result) if result else ''
            # A type-only const checks the declaration without a link reference.
            binding = 'const' if external else 'let'
            rust.append(f'{binding} _: unsafe extern "C" fn({signature}){returns} = {path};')
        if name == DECLARATION_ONLY:
            assert stop == end+1 and t[stop] == ';', (unit, name)
            headers.rows[name]['declaration_only'] = unit
        elif not external:
            assert name in source.functions and name not in bodies, (unit, name)
            assert t[i-4:i-1] == ['unsafe', 'extern', '"C"'], (unit, name, 'ABI')
            if unit in STEP_ENTRIES:
                assert name == STEP_ENTRIES[unit] and params == headers.rows[name]['prototype'], (unit, name, params)
                # Keep the provider in the final driver even when it is never called by the layout check.
                rust.append(f'std::hint::black_box({path} as *const ());')
            if name in VARIADIC:
                # The naked entries expose only fmt in stable Rust. The calling
                # convention of the trailing arguments is checked separately.
                args.append('...')
            bodies[name] = params
        else:
            assert name not in imports and calls[name], (unit, name, 'unused or duplicate import')
            assert not t[i-2].startswith('#[link_name'), (unit, name, 'redirected import')
            imports[name] = params
        abi = f'{c_type(result) if result else "void"} (*)({", ".join(args) or "void"})'
        bind_type(headers.rows[name], '&' + name, abi, checks)
    assert set(bodies) == source.functions.keys() & headers.declarations.keys(), (unit, 'missing Rust body')
    assert calls.keys() - bodies.keys() <= imports.keys(), (unit, 'missing import')
    for name, params in bodies.items():
        assert headers.rows[name]['header'] == unit + '.h', (unit, name)
        headers.rows[name].update(definition=params, provider=unit)
    for name, params in imports.items():
        headers.rows[name].setdefault('imports', {})[unit] = params
    row = dict(calls=calls, globals=reads, definitions=sorted(bodies), imports=sorted(imports))
    if unit == INTERFACE and 'EXX_New' in headers.declarations:
        row['init_arguments'] = {name: init_arguments(words, scan, name)
                                 for name in sorted({*STEP_ENTRIES.values(), 'EXX_New'})}
    return row


def storage(unit, scan, objects, checks, rust, measure):
    """Check each storage declaration, including the extern views in the consumers."""
    t = scan.t
    for i, name in enumerate(t):
        if name not in objects or t[i-2:i] != ['static', 'mut']:
            continue
        end = scan.skip(i+2) if t[i+2] == '[' else i+2
        while t[end] not in (';', '='):
            end += 1
        words, entry = t[i+2:end], objects[name]
        kind = c_type(words)
        bind_type(entry, name, kind, checks)
        if t[end] == ';':
            entry.setdefault('imports', []).append(unit)
            continue
        assert 'provider' not in entry, (unit, name, 'duplicate global')
        entry['provider'] = unit
        address = 'CGlobals::port_globals().g_exx' if name == 'g_exx' else '&raw mut CGlobals::' + name
        rust.append(f'let p: *mut {" ".join(words)} = {address};')
        if name == 'g_exx_mpicomm':
            measure(name, name + ' == MPI_COMM_NULL', '*p == (&raw mut ompi_mpi_comm_null).cast()')
        elif '*' in kind:
            measure(name, name + ' == NULL', '(*p).is_null()')
        else:
            # Only initialized arithmetic objects and arrays, never padding or pointer addresses.
            checks.append(f'Port_bytes("{name}", &{name}, sizeof({name}));')
            rust.append(f'Port_bytes("{name}", p);')
