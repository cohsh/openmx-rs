"""Compare the declarations of the Rust units with the original headers in the C compiler.

Every item of a Rust unit that has a C counterpart becomes a C declaration. It is compiled behind the preprocessor
lines of the original unit, so the C compiler itself decides whether both declarations agree. The functions that the
unit defines are compared by name, number of parameters and parameter names.
"""
from collections import Counter, defaultdict
from functools import partial
from concurrent.futures import ProcessPoolExecutor
import csv
import json
from pathlib import Path
import re
import shlex
import subprocess
import sysconfig
from typing import NamedTuple

from identifier_audit import (bracket_pairs, c_parse, check_c_entries, cpp_active, rust_tokens, strip_c,
                              without_comments)

BASE_TYPES = dict(
    c_void='void', c_char='char', c_schar='signed char', c_uchar='unsigned char', c_short='short', c_int='int',
    c_ushort='unsigned short', c_uint='unsigned int', c_long='long', c_ulong='unsigned long', c_longlong='long long',
    c_ulonglong='unsigned long long', c_float='float', c_double='double', i8='signed char', u8='unsigned char',
    i16='short', u16='unsigned short', i32='int', u32='unsigned int', i64='long', u64='unsigned long', isize='long',
    usize='unsigned long', f32='float', f64='double', bool='_Bool')
KINDS = ('function', 'variable', 'type', 'record', 'macro')
# Options of single units: the macros that select the translated branch, and the headers of the running Python.
SWITCHES = {'source/mimic_sse.c': ('-Dnosse',), 'source/kSpin.c': ('-DSIGMAEK',),
            'source/pyopenmx_api.c': (f'-I{sysconfig.get_path("include")}',)}
# Headers that declare a function of these units, which do not include them.
FURTHER = {'source/Inputtools.c': ('Inputtools.h',), 'source/openmx_api.c': ('openmx_api.h',),
           'source/Make_Comm_Worlds.c': ('openmx_common.h',),
           'source/TRAN_Distribute_Node.c': ('openmx_common.h', 'tran_prototypes.h')}
# Definitions of the original that disagree with the header. The makefile leaves the second file out. The first one
# compiles because it does not include its header, which lacks a const.
CONTRADICTED = {'source/Inputtools.c': {'input_cmpstring'}, 'source/Unfolding_Bands.c.c': {'Unfolding_Bands'}}
# The lines that select and define what a unit sees. Statements and OpenMP pragmas are left out.
KEPT = re.compile(r'^[ \t]*#[ \t]*(?:include|define|undef|if|ifdef|ifndef|elif|else|endif)\b(?:[^\n]*\\\n)*[^\n]*',
                  re.M)
# Left out: a second unit that the unit includes, and the headers of LIBERI, which the release does not contain.
OMITTED = re.compile(r'include\s*"(?:[^"]*\.c|eri\w*\.h)"')
MARKER = re.compile(r'# (\d+) "([^"]*)".*')
WORD = re.compile(r'[A-Za-z_]\w*')


class Item(NamedTuple):
    kind: str
    name: str
    parts: tuple


class Unrendered(ValueError):
    """A Rust type or value without a C form."""


# Rust items -----------------------------------------------------------------

def plain(part):
    return part.removeprefix('r#')


def parse_type(tokens, i):
    """Return the type at tokens[i] as nested tuples and the position after it."""
    part = tokens[i]
    if part == '*':
        inner, end = parse_type(tokens, i + 2)
        return ('pointer', tokens[i + 1] == 'const', inner), end
    if part == '[':
        inner, k = parse_type(tokens, i + 1)
        end = bracket_pairs(tokens[i:])[0] + i
        size = [plain(t) for t in tokens[k + 1:end] if t not in ('as', 'usize', '::', 'self', 'super')]
        return ('array', ' '.join(size), inner), end + 1
    if part == '(' and tokens[i + 1] == ')':
        return ('name', 'c_void'), i + 2
    if part == '!':
        return ('name', 'c_void'), i + 1
    if part in ('unsafe', 'extern', 'fn'):
        k = tokens.index('fn', i) + 1
        parameters, result, end = parse_signature(tokens, k)
        return ('function', parameters, result), end
    names = []
    while i < len(tokens) and (tokens[i] == '::' or WORD.fullmatch(plain(tokens[i]))):
        if tokens[i] != '::':
            names.append(plain(tokens[i]))
        i += 1
    if names and names[-1] == 'Option' and tokens[i] == '<':
        inner, end = parse_type(tokens, i + 1)
        return ('pointer', False, inner), end + 1
    if not names or (i < len(tokens) and tokens[i] == '<'):
        raise Unrendered(' '.join(tokens[i:i + 4]))
    return ('name', names[-1]), i


def parse_signature(tokens, k):
    """Parse the parameters from the parenthesis at tokens[k] and the result type."""
    close = bracket_pairs(tokens[k:])[0] + k
    parameters, i = [], k + 1
    while i < close:
        if tokens[i].startswith('#['):
            i += 1
            continue
        if tokens[i] == '...':
            parameters.append(('name', '...'))
            i += 1
        else:
            named = i + tokens[i:close].index(':') if ':' in tokens[i:i + 3] else i - 1
            if tokens[named + 1] == '...':
                kind, i = ('name', '...'), named + 2
            else:
                kind, i = parse_type(tokens, named + 1)
            parameters.append(kind)
        i += tokens[i] == ','
    if close + 1 < len(tokens) and tokens[close + 1] == '->':
        result, end = parse_type(tokens, close + 2)
    else:
        result, end = ('name', 'c_void'), close + 1
    return tuple(parameters), result, end


def item_end(tokens, pair, i):
    """An item ends at its semicolon, or at its body when it has no value."""
    value = tokens[i] in ('static', 'const', 'type', 'use')
    while tokens[i] != ';':
        if tokens[i] == '{' and not value:
            return pair[i]
        i = pair[i] + 1 if pair[i] is not None and pair[i] > i else i + 1
    return i


def rust_items(text):
    """Yield the file-scope items that a C declaration can describe, in modules and foreign blocks too."""
    tokens = rust_tokens(text, literals=True)
    pair = bracket_pairs(tokens)
    i, attributes, foreign = 0, [], []
    while i < len(tokens):
        part = tokens[i]
        if part.startswith('#['):
            attributes.append(part)
            i += 1
            continue
        if part in ('pub', 'unsafe', 'mut', 'inline', '}'):
            if part == '}' and foreign and foreign[-1] == i:
                foreign.pop()
            i = pair[i + 1] + 1 if part == 'pub' and tokens[i + 1] == '(' else i + 1
            continue
        if part == 'mod' and tokens[i + 2] == '{':
            i, attributes = i + 3, []
            continue
        if part == 'extern' and tokens[i + 2] == '{':
            foreign.append(pair[i + 2])
            i, attributes = i + 3, []
            continue
        if part == 'extern' and tokens[i + 2] == 'fn':
            i += 2
            continue
        end = item_end(tokens, pair, i)
        try:
            shared = foreign or any(a in ('#[no_mangle]', '#[unsafe ( no_mangle )]') for a in attributes)
            item = rust_item(tokens, i, end, shared)
            if item and item.kind == 'function' and '#[unsafe ( naked )]' in attributes:
                # Stable Rust defines no variadic function. A naked entry reads the further arguments.
                item = item._replace(parts=((*item.parts[0], ('name', '...')), item.parts[1]))
        except (Unrendered, ValueError, IndexError) as error:
            item = Item('unrendered', plain(tokens[i + 1]), (str(error),))
        if item:
            yield item
        i, attributes = end + 1, []


def rust_item(tokens, i, end, shared):
    word, name = tokens[i], plain(tokens[i + 1])
    if word == 'fn':        # also a definition that no other unit calls
        if tokens[i + 2] == '<':
            # A Rust generic has no single C signature. Its name may still
            # collide with a required declaration or an exported symbol.
            return Item('generic', name, (bool(shared),))
        parameters, result, _ = parse_signature(tokens, i + 2)
        return Item('function', name, (parameters, result))
    if word == 'static':
        i += tokens[i + 1] == 'mut'
        name = plain(tokens[i + 1])
        kind, k = parse_type(tokens, i + 3)
        return Item('variable', name, (kind,)) if shared else Item('private', name, (kind, tuple(tokens[k + 1:end])))
    if word == 'type':
        return None if tokens[i + 2] == ';' else Item('type', name, (parse_type(tokens, i + 3)[0],))
    if word in ('struct', 'union') and tokens[i + 2] == '{':
        fields, k = [], i + 3
        while k < end:
            if tokens[k].startswith('#[') or tokens[k] == 'pub':
                k += 1
                continue
            kind, after = parse_type(tokens, k + 2)
            fields.append((plain(tokens[k]), kind))
            k = after + (tokens[after] == ',')
        return Item('record', name, (word, tuple(fields)))
    if word == 'const' and name != '_':
        kind, k = parse_type(tokens, i + 3)
        return Item('macro', name, (kind, tuple(tokens[k + 1:end])))
    return None


# C declarations -------------------------------------------------------------

def declare(kind, name, known, constant=False):
    """Write a C declaration. `known` tells how the C side spells a named type."""
    prefix = 'const ' if constant else ''
    if kind[0] == 'name':
        word = kind[1]
        if word == '...':
            return word
        return f'{prefix}{BASE_TYPES.get(word) or known(word)} {name}'.rstrip()
    if kind[0] == 'pointer':
        _, inner_constant, inner = kind
        target = f'*{"const " if constant else ""}{name}'
        if inner[0] in ('array', 'function'):
            target = f'({target})'
        return declare(inner, target, known, inner_constant)
    if kind[0] == 'array':
        return declare(kind[2], f'{name}[{kind[1]}]', known, constant)
    parameters = ', '.join(declare(parameter, '', known) for parameter in kind[1]) or 'void'
    return declare(kind[2], f'{name}({parameters})', known)


def c_value(tokens):
    """Write a numeric constant. Its type is compared separately."""
    out, i = [], 0
    while i < len(tokens):
        part = tokens[i]
        if part == 'as':
            i = parse_type(tokens, i + 1)[1]
            continue
        if part[0].isdigit():
            if not part.startswith('0x'):
                part = re.sub(r'_?(?:[iu](?:8|16|32|64|size)|f(?:32|64))$', '', part)
        elif part not in ('(', ')', '-', '+', '*', '/', '<<', '|'):
            raise Unrendered(part)
        out.append(part)
        i += 1
    if not out:
        raise Unrendered('no value')
    return ' '.join(out)


def checks(item, spelled, names):
    """Return the C lines that compare this item, or nothing when the original declares no such name."""
    known = partial(spelling, spelled)
    # A typedef and a structure tag can stand for each other.
    if item.name not in (names['type'] | names['record'] if item.kind in ('type', 'record') else names[item.kind]):
        return []
    if item.kind == 'function':
        return [declare(('function', *item.parts), item.name, known) + ';']
    if item.kind == 'variable':
        line = 'extern ' + declare(item.parts[0], item.name, known) + ';'
        if item.name not in names['macro']:
            return [line]
        # The unit defines a macro with the name of a variable of a header.
        return [f'#pragma push_macro("{item.name}")', f'#undef {item.name}', line, f'#pragma pop_macro("{item.name}")']
    if item.kind == 'type':
        return [f'_Static_assert(__builtin_types_compatible_p({known(item.name)}, {declare(item.parts[0], "", known)}),'
                f' "{item.name}");']
    if item.kind == 'record':
        word, fields = item.parts
        original, copy = known(item.name), f'{word} Port_{item.name}'
        members = ' '.join(declare(kind, name, known) + ';' for name, kind in fields)
        lines = [f'{copy} {{ {members} }};',
                 f'_Static_assert(sizeof({original}) == sizeof({copy}), "size of {item.name}");']
        for name, _ in fields:
            here, there = (f'(({side} *)0)->{name}' for side in (original, copy))
            place, copied = (f'__builtin_offsetof({side}, {name})' for side in (original, copy))
            lines.append(f'_Static_assert({place} == {copied} && __builtin_types_compatible_p(__typeof__({here}),'
                         f' __typeof__({there})), "{item.name}.{name}");')
        return lines
    kind, value = item.parts
    return [f'_Static_assert(({item.name}) == ({c_value(value)}) && __builtin_types_compatible_p('
            f'__typeof__({item.name}), {declare(kind, "", known)}), "{item.name}");']


def spelling(spelled, name):
    return spelled.get(name, f'struct {name}')


# Original headers -----------------------------------------------------------

def c_statements(text):
    """Split preprocessed C into file-scope statements. A function body ends its statement."""
    tokens = re.findall(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|[A-Za-z_]\w*|[0-9][\w.]*|\S', text)
    pair = bracket_pairs(tokens)
    start = i = 0
    while i < len(tokens):
        if tokens[i] == ';':
            yield tokens[start:i]
            start = i = i + 1
        elif tokens[i] == '{' and i and tokens[i - 1] == ')':
            yield tokens[start:i]
            start = i = pair[i] + 1
        else:
            i = pair[i] + 1 if pair[i] is not None and pair[i] > i else i + 1


def outer(tokens):
    """Drop attributes and the inside of every bracket, but keep the name in a (*name) declarator."""
    pair, out, i = bracket_pairs(tokens), [], 0
    while i < len(tokens):
        if tokens[i] in ('__attribute__', '__asm__', '__declspec') and tokens[i + 1] == '(':
            i = pair[i + 1] + 1
        elif tokens[i] == '(' and tokens[i + 1] == '*' and pair[i] + 1 < len(tokens) and tokens[pair[i] + 1] == '(':
            out += [t for t in tokens[i + 1:pair[i]] if t not in ('const', '*')] + ['()']
            i = pair[pair[i] + 1] + 1
        elif pair[i] is not None and pair[i] > i:
            out.append(tokens[i] + tokens[pair[i]])
            i = pair[i] + 1
        else:
            out.append(tokens[i])
            i += 1
    return out


def declared(statement):
    """Yield the kind and name of everything that one statement declares."""
    words, groups, k = outer(statement), [[]], 0
    if not words or words[0] == '_Static_assert':
        return
    while k < len(words):
        if words[k] in ('struct', 'union', 'enum'):
            tag = words[k + 1:k + 2] if WORD.fullmatch(words[k + 1]) else []
            k += 1 + len(tag)
            if words[k:k + 1] == ['{}']:
                k += 1
                yield from (('record', name) for name in tag)
            groups[-1].append('int')      # any base type
        elif words[k] == ',':
            groups.append([])
            k += 1
        else:
            groups[-1].append(words[k])
            k += 1
    for number, group in enumerate(groups):
        group = group[:group.index('=')] if '=' in group else group
        called = '()' in group[1:]
        names = [word for word in (group[:group.index('()')] if called else group) if WORD.fullmatch(word)]
        if len(names) <= (number == 0 and not called):
            continue
        # outer() keeps a (*name)(...) declarator as its name and a pair of parentheses.
        pointer = called and re.search(rf'\( \* (?:const )?{names[-1]} (?:\[[^]]*\] )*\)', ' '.join(statement))
        kind = 'type' if words[0] == 'typedef' else 'function' if called and not pointer else 'variable'
        yield kind, names[-1]


class Header(NamedTuple):
    names: dict         # kind -> names that the header declares
    functional: set     # macros with parameters
    empty: set          # guards and switches


def preprocessed(text):
    """Split the output of `cc -E -dD` by the file that each line comes from."""
    lines, current = defaultdict(list), ''
    for line in text.splitlines():
        marker = MARKER.fullmatch(line)
        if marker:
            current = marker[2]
        else:
            lines[current].append(line)
    return lines


def inventory(lines):
    """Return what one file declares and defines."""
    names, functional, empty = {kind: set() for kind in KINDS}, set(), set()
    code = []
    for line in lines:
        define = re.match(r'#define (\w+)(\(?)[^)]*\)?(.*)', line)
        if define is None:
            code.append('' if line.startswith('#') else line)
        elif define[2] and re.match(r'#define \w+\(', line):
            functional.add(define[1])
        elif line == f'#define {define[1]}' or not line[len(define[1]) + 8:].strip():
            empty.add(define[1])
        else:
            names['macro'].add(define[1])
    for statement in c_statements('\n'.join(code)):
        for kind, name in declared(statement):
            names[kind].add(name)
    return Header(names, functional, empty)


def unit_context(path):
    """Keep the preprocessor lines of an original unit."""
    # A comment can hold directives, and an included name is a string that must stay.
    text = without_comments(path.read_text(encoding='latin-1'))
    return '\n'.join(line for line in KEPT.findall(text) if not OMITTED.search(line)) + '\n'


def definitions(path, files, foreign):
    """Compare the functions that the unit defines in the configuration of these other preprocessor lines."""
    macros = {}
    cpp_active('\n'.join(foreign), macros)
    active = cpp_active(strip_c(path.read_text(encoding='latin-1')), macros)[0]
    if not c_parse(active).functions:
        return dict(functions=0, arguments=0)
    from occupation_providers import definitions as module_definitions
    return check_c_entries(active, '\n'.join(map(module_definitions, files)))


def compare_unit(folder, source, compiler, task):
    """Compare one original unit with its Rust files. Return the counts, failures and headers that it saw."""
    number, name, files = task
    work = folder / str(number)
    work.mkdir(mode=0o700)
    context = unit_context(source.parent / name) + ''.join(f'#include "{header}"\n' for header in FURTHER.get(name, ()))
    include = [f'-I{(source.parent / name).parent}', f'-I{source}', f'-I{source}/elpa-2018.05.001',
               *SWITCHES.get(name, ())]
    probe = work / 'context.c'
    probe.write_text(context, encoding='latin-1')
    result = subprocess.run([*compiler, *include, '-E', '-dD', probe], cwd=work, encoding='latin-1',
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode:
        return dict(unit=name, compared={kind: [] for kind in KINDS}, defined=None, unrendered=[], private=[],
                    failed=[('preprocessor', result.stderr[:300])]), {}
    parts = preprocessed(result.stdout)
    headers = {path: inventory(lines) for path, lines in parts.items()}
    own = {path: header for path, header in headers.items()
           if path and Path(path).is_file() and Path(path).resolve().is_relative_to(source)}
    # The unit itself and its own headers. The declarations of the system are those of its libraries.
    names = {kind: set().union(*(header.names[kind] for path, header in headers.items()
                                 if path in own or path == str(probe))) for kind in KINDS}
    names['function'] -= CONTRADICTED.get(name, set())
    # A typedef name takes the place of an equal tag. Open MPI also names a type by a macro.
    spelled = {name: name for header in headers.values() for name in header.names['macro']}
    spelled.update((name, f'struct {name}') for header in headers.values() for name in header.names['record'])
    spelled.update((name, name) for header in headers.values() for name in header.names['type'])
    lines, origin, compared, unrendered, private = [], [], defaultdict(set), [], []
    conflicts = set()
    for path in files:
        for item in rust_items(path.read_text(encoding='utf-8')):
            if item.kind == 'generic':
                if item.parts[0] or item.name in names['function']:
                    conflicts.add(('function', item.name))
                else:
                    private.append(item.name)
                continue
            if item.kind in ('unrendered', 'private'):
                (unrendered if item.kind == 'unrendered' else private).append(item.name)
                continue
            try:
                made = checks(item, spelled, names)
            except Unrendered:
                unrendered.append(item.name)
                continue
            lines += made
            origin += [(item.kind, item.name)] * len(made)
            if made:
                compared[item.kind].add(item.name)
    program = work / 'declarations.c'
    program.write_text(context + '#line 1 "Port_declarations"\n' + '\n'.join(lines) + '\n', encoding='latin-1')
    result = subprocess.run([*compiler, *include, '-fsyntax-only', '-w', program], cwd=work, encoding='latin-1',
                            errors='replace', stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work / 'compiler.txt').write_text(result.stdout, encoding='utf-8')
    errors = re.findall(r'^Port_declarations:(\d+):\d+: error:', result.stdout, re.M)
    failed = sorted({origin[int(line) - 1] for line in errors})
    if result.returncode and not failed:
        failed = [('compiler', result.stdout[:200])]
    failed.extend(sorted(conflicts))
    defined = None
    try:
        defined = definitions(source.parent / name, files, [
            *(f'#define {switch[2:]} 1' for switch in SWITCHES.get(name, ()) if switch.startswith('-D')),
            *(line for path, lines in parts.items() if path != str(probe) for line in lines)])
    except ValueError as error:
        failed = [*failed, ('definition', str(error))]
    return dict(unit=name, compared={kind: sorted(compared[kind]) for kind in KINDS}, defined=defined, failed=failed,
                unrendered=sorted(set(unrendered)), private=sorted(set(private))), {
                    Path(path).name: header for path, header in own.items()}


def headers(output, cc, workers=1):
    """Compare every translated C unit and list, for each original header, what no Rust item states."""
    import regression

    regression.require_step()
    original = regression.reference()
    regression.verify_sources(original)
    folder = regression.fresh_directory(output)
    source = (original / 'source').resolve()
    files = defaultdict(list)
    with (regression.PACKAGE / 'SOURCES.tsv').open(encoding='utf-8', newline='') as table:
        for row in csv.DictReader(table, delimiter='\t'):
            if row['upstream_file'].endswith('.c') and row['local_file'].endswith('.rs'):
                files[row['upstream_file']].append(regression.PACKAGE / row['local_file'])
    tasks = [(i, name, paths) for i, (name, paths) in enumerate(files.items(), 1)]
    compared, found = {kind: set() for kind in KINDS}, {}
    counts, defined, failed = Counter(), Counter(), []
    with (folder / 'results.jsonl').open('x', encoding='utf-8') as results, ProcessPoolExecutor(workers) as pool:
        for row, own in pool.map(partial(compare_unit, folder, source, shlex.split(cc)), tasks):
            print(json.dumps(row), file=results, flush=True)
            for kind in KINDS:
                compared[kind].update(row['compared'][kind])
                counts[kind] += len(row['compared'][kind])
            defined.update(row['defined'] or {})
            failed += [(row['unit'], *failure) for failure in row['failed']]
            for name, header in own.items():
                if name in found:
                    header = Header({kind: header.names[kind] | found[name].names[kind] for kind in KINDS},
                                    header.functional | found[name].functional, header.empty | found[name].empty)
                found[name] = header
    compared['type'] |= compared['record']      # a typedef of a structure without a tag is a Rust structure
    summary = dict(units=len(tasks), compared=counts, defined=defined, failed=failed, headers={
        name: dict(declared={kind: len(header.names[kind]) for kind in KINDS},
                   missing={kind: sorted(header.names[kind] - compared[kind]) for kind in KINDS
                            if header.names[kind] - compared[kind]},
                   functional=sorted(header.functional), empty=sorted(header.empty))
        for name, header in sorted(found.items())})
    (folder / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    if failed:
        raise ValueError(f'{len(failed)} declarations differ. See summary.json')
    print(f'{sum(counts.values())} declarations and {defined["functions"]} defined functions of {len(tasks)} units agree')
