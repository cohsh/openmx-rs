"""Put the OpenMP regions of a unit back, with the names and the timing branches that the frontend took away.

connect_program.py calls restore() for every unit whose regions run with all threads. The module <unit>_openmp.py holds
what only its original source says: the regions by the line of the pragma, the shared locals that a region writes, the
data races, the places of the folded branches, the counts of the constants, and the replacements that no other source
needs. The steps that units with regions of any form take are here, once. Those that only a few units with regions of the
same form take stand once in the module of one of them, from which the others import them (Divide_Conquer,
Set_CoreHoleMatrix, Band_DFT_NonCol_Optical, Band_DFT_kpath, FT_ProExpn_VNA). A step stops when the Rust text is not what
the original says: the frontend keeps the statements and the scope of every C block (label port_c_scope_<statement>), and
the C tree of the translator (typed_tree) tells which block a pragma governs.
"""
from importlib import import_module
from typing import NamedTuple
import statement_numbers
import re

from source_text import (block_end, finish_declaration, function_names, function_span, line_offsets, matches,
                         original_tokens, replaced, replacements, scope_block, substituted, tokens, tokens_pattern)
from identifier_audit import cpp_active, rust_tokens, strip_c
from unit_connection import (check_macros, common_constants, common_extents, common_macros, restore_array_macros,
                             restore_common_extents, restore_mpi_handles, sha, statement, typed_nodes, verify_constants)

BUILD = {}  # the makefile of the original defines none of nosse, xt3, kcomp and f3omp
BARRIER = 'crate::port_openmp::port_barrier();'
FLUSH = 'crate::port_openmp_next::flush();'
# The clock of one atom, to which the workers of different neighbor pairs add.
CLOCK = r'\*CGlobals::time_per_atom\s*\.offset\(Gc_AN as isize\)\s*\+=\s*Etime_atom - Stime_atom;'
LABEL = re.compile(r"'port_c_scope_\d+:\s*\{")
STRING = r'b?"(?:\\.|[^"\\])*"'
CLAUSE = re.compile(r'(\w+)\s*\(((?:[^()]|\([^()]*\))*)\)')
# What changes a local: an assignment to it, to its element or field, or a pointer to it.
WRITTEN = re.compile(r'&(?:raw\s+)?mut\s+(\w+)\b|(?<![\w.:])(\w+)(?:\s*\[[^\]\n]*\]|\s*\.\w+)*'
                     r'(?:\s*(?:[-+*/%&|^]|<<|>>)?=(?!=)|\s*\.as_mut_ptr\(\))')
TEAM_QUERY = re.compile(r'\b(\w+)\s*=\s*(omp_get_\w+)\s*\(\s*\)')
MPI_CALL = re.compile(r'\bMPI_\w+(?=\s*\()')
C_LOOP = re.compile(r'\bfor\s*\(\s*(\w+)\s*=([^;]*);\s*\1\s*(<=|<)([^;]*);([^()]*)\)')
RUST_LOOP = re.compile(r"\b(\w+) = ([^;]+);\s*((?:'\w+:\s*)?)while \1\s*(<=|<)\s*([^{}]+?)\s*\{")
# The sizes that openmx_common.h gives its own arrays, in C and in Rust; the elements; the arrays.
HEADER_ARRAYS = {
    'GL_Mesh': (r'GL_Mesh\s*\+\s*2', '(super::GL_Mesh + 2) as usize', 'c_double', 302,
                ['GL_Abscissae', 'GL_Weight', 'GL_NormK']),
    'YOUSO10': ('YOUSO10', 'super::YOUSO10 as usize', 'c_char', 500,
                ['filename', 'command', 'filepath', 'ref_diff_charge_filename', 'restart_filename', 'DFT_DATA_PATH',
                 'xanes_gs_file'])}


def restore(name, text, original_text, header, typed, parts=None):
    """Restore one unit from its generated text, its original, openmx_common.h and its C tree.

    parts puts the parts of the Unit back; the module <unit>_openmp has it if none is given. Returns the Rust text and the
    record of what was put back.
    """
    unit = Unit(name, text, original_text, header, typed)
    offset = statement_numbers.parallel(unit)
    notes = (parts or import_module(name + '_openmp').restore)(unit)
    regions = sorted(unit.regions, key=lambda row: row['original_pragma_line'])
    assert [row['original_pragma_line'] for row in regions] == unit.parallel(), name
    kinds = [directive.kind for directive in unit.directives.values()]
    # A reduction adds the copies of the workers behind a loop without a barrier, and has a barrier of its own.
    barriers = unit.text.count(BARRIER) - unit.text.count('port_for_static_nowait(')
    assert (barriers, unit.text.count(FLUSH)) == (kinds.count('barrier'), kinds.count('flush')), name
    assert unit.text.count('port_for_static') == sum(kind.endswith('for') for kind in kinds), name
    record = dict(regions=regions, constants=unit.constants, explicit_barriers=barriers,
                  explicit_flushes=kinds.count('flush'))
    if unit.timing:
        record['restored_timing'] = unit.timing
    if offset:
        record["statement_offset"] = offset
    return statement_numbers.labels(unit.text, -offset), dict(record, **notes)


# The blocks of the generated text.

def in_place(text, scope, change):
    """The text with the block of this scope changed."""
    start, end = scope_block(text, scope)
    return replacements(text, [(start, end, text[start:end], change(text[start:end]))])


def at_end(block, *statements):
    """A block with these statements behind its last one."""
    assert block.endswith('}')
    return block[:-1] + '\n' + '\n'.join(statements) + '\n}'


def declarations(text, start=0):
    """The `let` declarations in the first block behind start, in their order: where each begins, where the block that
    sees it ends, and its name."""
    found, blocks, stream = [], [], tokens(text, start)
    for place, token in stream:
        if token == '{':
            blocks.append([])
        elif token == '}':
            found += [(begin, place, name) for begin, name in blocks.pop()]
            if not blocks:
                return sorted(found)
        elif token == 'let':
            name = next(stream)[1]
            blocks[-1].append((place, next(stream)[1] if name == 'mut' else name))
    raise AssertionError('unterminated block')


def written(text):
    """The names that the text changes (WRITTEN), each with its offset. Strings do not count."""
    text = re.sub(STRING, lambda found: ' ' * len(found[0]), text)
    return [(found.start(), found[1] or found[2]) for found in WRITTEN.finditer(text)]


# The words of the runtime.

def team(text, copies=(), note=None, condition=None):
    """What every worker runs: the copies of the private declarations, then the construct. The return joins the team;
    with a condition the `if` clause of the original decides whether there is one."""
    lines = (['// ' + note] if note else []) + (['\n'.join(copies)] if note or copies else []) + [text]
    call = 'parallel(' if condition is None else 'port_parallel_if(' + condition + ', '
    return 'crate::port_openmp::' + call + '&|| {\n' + '\n'.join(lines) + '\n});'


def critical(statements, note=''):
    """These statements, one worker at a time, in the unnamed critical section of the runtime."""
    return note + 'crate::port_openmp::port_critical(|| {\n' + statements + '\n});'


def serialized(text, pattern, count=1, note=''):
    """The text with a critical section around every match of the pattern."""
    return replacements(text, [(found.start(), found.end(), found[0], critical(found[0], note))
                               for found in matches(pattern, text, count)])


def master(block):
    """A block that only worker 0 runs, without a barrier behind it."""
    return 'if omp_get_thread_num() == 0 {\n' + block + '\n}'


def through_pointer(text, name, pointer=None, bare=False):
    """The text with every use of a shared local through the raw pointer to it, which has its name if no other is
    given. Strings stay. bare leaves the parentheses out where the pointer is not indexed."""
    pointer = pointer or name
    use = re.compile('(' + STRING + r')|(?<![\w.:])' + name + r'\b(?!\s*:(?!:))(\s*\[)?')
    assert any(not found[1] for found in use.finditer(text)), name
    text = use.sub(lambda found: found[1] or (
        '*' + pointer if bare and not found[2] else '(*' + pointer + ')' + (found[2] or '')), text)
    # A raw borrow, a whole argument and a whole assigned value need no parentheses.
    whole = r'\(\*' + re.escape(pointer) + r'\)'
    text = re.sub('&raw mut ' + whole, '&raw mut *' + pointer, text)
    text = re.sub(r'([(,]\s*)' + whole + r'(\s*[,)])', r'\1*' + pointer + r'\2', text)
    return re.sub(r'(=\s*)' + whole + r'(\s*;)', r'\1*' + pointer + r'\2', text)


def without_white_space(text):
    return re.sub(r'\s+', '', text)


def c_spelling(rust):
    """A generated integer expression of names, elements, numbers and operators, as plain() writes that of C: also
    without casts, the module of the C globals, and the comma behind a last argument."""
    text = without_white_space(re.sub(r'\bas\s+(?:::core::ffi::c_(?:int|long)|isize|usize)\b|\bCGlobals::', '', rust))
    text = text.replace(',)', ')')
    while True:
        # *p.offset(i) is p[i]; an element and the sum in [ ] need no parentheses.
        after = re.sub(r'\*(\w+(?:\[[^\[\]]*\])*)\.offset\(((?:[^()]|\((?:[^()]|\([^()]*\))*\))*)\)', r'\1[\2]', text)
        after = re.sub(r'\[\(([^()]*)\)\]', r'[\1]', after)
        after = re.sub(r'\((\w+(?:\[[^\[\]]*\])+)\)(?=\.offset\()', r'\1', after)
        if after == text:
            return plain(text)
        text = after


def plain(expression):
    """A C integer expression without white space and without the parentheses that change nothing."""
    text = without_white_space(expression)
    if text.startswith('(') and block_end(text, 0) == len(text):
        text = text[1:-1]
    return re.sub(r'(?<=[-+])\(([\w\[\]*/%]+)\)(?=[-+]|$)', r'\1', text)


def work_sharing(block, loop, chunk='', nowait=False, grouped=False):
    """The block of a loop that takes its iterations from the static schedule of libgomp, with its barrier or not.

    loop is Unit.loop(), the head of the C loop. The bounds are handed over on one line, or, when grouped, in parentheses
    with the line breaks of the frontend.
    """
    variable, first, relation, last, step = loop
    head = re.match(LABEL.pattern + r'\s*' + RUST_LOOP.pattern, block)
    assert head and (head[1], c_spelling(head[2]), head[4], c_spelling(head[5])) == loop[:4], (loop, block[:300])
    assert re.search(r'\b' + variable + r' \+= ' + step + r'(?: as ::core::ffi::c_int)?;\s*\}\s*\}$', block), loop
    # Only the initialization and the loop increment may modify the induction variable.
    assert [name for _, name in written(block)].count(variable) == 2, loop

    def bound(value):
        if not grouped:
            value = re.sub(r'\s+(?=\.)', '', ' '.join(value.split()))
            number = re.fullmatch(r'(\d+) as ::core::ffi::c_int', value)
            if number:
                return number[1]
        return ('(' + value + ')' if grouped or ' * ' in value else value) + ' as ::core::ffi::c_long'

    schedule = 'port_for_static' + '_chunk' * bool(chunk) + '_nowait' * nowait
    values = [bound(head[2]), bound(head[5]) + ' + 1' * (relation == '<='), step, *([chunk] if chunk else [])]
    lowered = (block[:head.start(2)] + 'port_first as ::core::ffi::c_int;\n' + head[3] + 'while (' + variable
               + ' as ::core::ffi::c_long) < port_last {' + '\n' * grouped + block[head.end():])
    return ('crate::port_openmp::' + schedule + '(' + ', '.join(values) + ', |port_first, port_last| {\n' + lowered
            + '\n});')


def reduction(block, loop, names):
    """The loop in the block that the frontend makes of `reduction(+:names)`, and the critical section in which a worker
    adds its copies to the shared variables, through the pointers Port_<name>. The block holds nothing else: it saves
    every variable, starts it from 0, and adds the two behind the loop."""
    start, end = scope_block(block, loop)
    saved = ''.join(f'let mut Port_omp_{name}: ::core::ffi::c_double = {name};'
                    f'{name} = 0 as ::core::ffi::c_int as ::core::ffi::c_double;' for name in names)
    added = ''.join(f'{name} = Port_omp_{name} + {name};' for name in names)
    found = [without_white_space(part) for part in (block[block.index('{') + 1:start], block[end:-1])]
    assert found == [without_white_space(saved), without_white_space(added)], (names, found)
    return block[start:end], critical('\n'.join(f'*Port_{name} = *Port_{name} + {name};' for name in names))


def calls_of(function, text):
    """How often a C or Rust text calls this function."""
    return len(re.findall(r'(?<!fn )(?<![\w.])' + function + r'\s*\(', text))


def tested_call(text):
    """What a comparison behind this C text tests when the text ends with a parenthesis: the variable of
    `(variable = call(...))`, or `call(` of `call(...)`."""
    at, depth = len(text) - 1, 1
    while depth:
        at -= 1
        depth += {')': 1, '(': -1}.get(text[at], 0)
    callee = re.search(r'(\w+)\s*$', text[:at])
    if callee and callee[1] not in ('if', 'while', 'return'):
        return callee[1] + '('
    return re.match(r'\s*(\w+)\s*=(?!=)', text[at + 1:-1])[1]


class Directive(NamedTuple):
    """One OpenMP pragma that the original build compiles."""
    text: str
    kind: str  # parallel, parallel for, for, barrier, flush, master or critical
    clauses: dict  # by name
    last: int  # its last line

    def names(self, clause):
        """The names that a clause lists; a reduction has its operator before them."""
        return [name.strip() for name in self.clauses.get(clause, '').split(':')[-1].split(',') if name.strip()]


class Unit:
    """One unit while its parts are put back: the text, its original, and the record."""

    def __init__(self, name, text, original_text, header, typed):
        assert not re.search(r'\bport_openmp::|\bport_require_single_worker\b', text), name
        self.name, self.text, self.generated = name, text, text
        self.original_text, self.header = original_text, header
        self.original = strip_c(original_text)
        # cpp_active() keeps the lines of the branches that are compiled, but no directive: hide the pragmas from it.
        pragmas = re.sub(r'(?m)^([ \t]*)#([ \t]*pragma\b)', r'\1 \2', self.original)
        self.active = cpp_active(pragmas, dict(BUILD))[0]
        self.tokens = original_tokens(original_text, BUILD)
        self.nodes = typed_nodes(typed)
        own = [(key, node) for key, node in self.nodes.items()
               if node.get('span') and (node.get('source') or '').endswith('/' + name + '.c')]
        self.statements = sorted((node['span']['begin_line'], identity) for (kind, identity), node in own
                                 if kind == 'stmt')
        self.defined = [node['name'] for (kind, _), node in own if kind == 'decl'
                        and node['kind_debug'].startswith('Function {') and node['semantic']['body']]
        self.directives = self.read_directives()
        self.regions, self.timing, self.constants = [], [], {}

    # The original.

    def read_directives(self):
        found = {}
        for match in re.finditer(r'(?m)^[ \t]*pragma[ \t]+omp\b((?:[^\n\\]|\\[ \t]*\n)*)', self.active):
            text = ' '.join(re.sub(r'\\[ \t]*\n', ' ', match[1]).split())
            kind = re.match(r'(?:parallel for|parallel|for|barrier|flush|master|critical)\b', text)
            assert kind, (self.name, text)
            given = CLAUSE.findall(text)
            clauses = dict(given)
            known = {'shared', 'private', 'default', 'reduction', 'if', 'schedule', 'flush'}
            assert len(clauses) == len(given) and clauses.keys() <= known, (self.name, text)
            assert kind[0] == 'flush' or not CLAUSE.sub('', text[kind.end():]).strip(), (self.name, text)
            assert clauses.get('reduction', '+:').startswith('+:'), (self.name, text)
            line = self.active.count('\n', 0, match.start()) + 1
            found[line] = Directive(text, kind[0], clauses, line + match[0].count('\n'))
        return found

    def parallel(self):
        """The lines of the pragmas that start a team."""
        return [line for line, directive in self.directives.items() if directive.kind.startswith('parallel')]

    def expect(self, regions, others=(), omitted=()):
        """The pragmas of the original are exactly these: the parallel ones at the lines of regions, the others by line
        with their whole text, and by line with their kind those that the original build does not compile (omitted).
        others has the text of a parallel one as well where its clauses say more than who shares what."""
        found, others, omitted = self.directives, dict(others), dict(omitted)
        assert self.parallel() == sorted(regions), (self.name, self.parallel())
        assert sorted(found) == sorted({*regions, *others}), (self.name, list(found))
        more = [line for line in regions if found[line].clauses.keys() - {'shared', 'private'}]
        assert set(more) <= set(others), (self.name, 'pragmas to give with their whole text', more)
        assert {line: found[line].text for line in others} == others, (self.name, found)
        lines = self.original_text.split('\n')
        assert not set(omitted) & set(found) and all(
            re.search(r'#pragma omp ' + kind + r'\b', lines[line - 1]) for line, kind in omitted.items()), self.name
        pragmas = {self.original.count('\n', 0, match.start()) + 1
                   for match in re.finditer(r'(?m)^[ \t]*#[ \t]*pragma[ \t]+omp\b', self.original)}
        assert pragmas <= set(found) | set(omitted), (self.name, pragmas - set(found))

    def statement(self, scope, kind=''):
        """The C statement with this identity; the tree calls it so."""
        return statement(self.nodes, self.name + '.c', scope, kind)

    def statements_at(self, kind, lines):
        """The one statement of that kind that begins at each of these lines, in their order."""
        found = [(line, identity) for line, identity in self.statements
                 if line in lines and self.nodes['stmt', identity]['kind_debug'].startswith(kind)]
        assert [line for line, _ in found] == sorted(lines), (self.name, kind, lines, found)
        return [identity for _, identity in found]

    def construct(self, line):
        """The scope that the pragma at this line governs: the first loop or compound behind it."""
        directive = self.directives[line]
        kind = 'ForLoop {' if directive.kind.endswith('for') else 'Compound('
        begin, scope = next((begin, identity) for begin, identity in self.statements if begin > directive.last
                            and self.nodes['stmt', identity]['kind_debug'].startswith(kind))
        assert not ''.join(self.active.split('\n')[directive.last:begin - 1]).strip(), (self.name, line, begin)
        return scope

    def source(self, scope):
        """The lines of a C statement, without comments."""
        span = self.nodes['stmt', scope]['span']
        return '\n'.join(self.active.split('\n')[span['begin_line'] - 1:span['end_line']])

    def loop(self, scope):
        """The head of the C loop with this scope: variable, first value, relation, last value and step."""
        self.statement(scope, 'ForLoop {')
        variable, first, relation, last, step = C_LOOP.search(self.source(scope)).groups()
        step = without_white_space(step)
        step = '1' if step == variable + '++' else re.fullmatch(variable + r'\+=(\d+)', step)[1]
        return variable, plain(first), relation, plain(last), step

    # The regions.

    def region(self, line, function=None, scope=None, **facts):
        """The parallel region of the pragma at this line (Region)."""
        return Region(self, line, function, scope, **facts)

    def divided(self, text, line, **form):
        """The text whose loop behind the pragma at this line is a work-sharing one; the clause gives the schedule."""
        kind, _, chunk = self.directives[line].clauses.get('schedule', 'static').partition(',')
        assert kind == 'static', (self.name, line, kind)
        scope = self.construct(line)
        return in_place(text, scope, lambda block: work_sharing(block, self.loop(scope), chunk, **form))

    def entry(self, at):
        """The head of the function that holds this offset."""
        return list(re.finditer(r'\bfn (\w+)\s*\(', self.text[:at]))[-1]

    def visible(self, at):
        """The parameters and the declarations that code at this offset sees, by name: where they begin."""
        start = self.entry(at).end()
        body = self.text.index('{', start)
        parameters = {found[1]: start + found.start() for found in re.finditer(r'\bmut (\w+)\s*:', self.text[start:body])}
        return parameters | {name: begin for begin, end, name in declarations(self.text, body) if begin < at < end}

    def shared_team_size(self, declarations, stores):
        """Every worker stores the same team size in the shared Nthrds0. Keep each store and read, through an atomic of
        the same name; all reads follow the join. Returns the record."""
        edits = [(found.start(), found.end(), found[0], after) for pattern, after, count in (
            (r'let mut Nthrds0:\s*::core::ffi::c_int\s*=\s*0;', 'let Nthrds0 = Port_AtomicI32::new(0);', declarations),
            (r'Nthrds0 = omp_get_num_threads\(\);',
             'Nthrds0.store(omp_get_num_threads(), Port_Ordering::Relaxed);', stores))
                 for found in matches(pattern, self.text, count)]
        reads = [(found.start(), found.end(), found[0], 'Nthrds0.load(Port_Ordering::Relaxed)')
                 for found in re.finditer(r'\bNthrds0\b', self.text)
                 if not any(start <= found.start() < end for start, end, *_ in edits)]
        self.text = replacements(self.text, edits + reads)
        self.define('use std::sync::atomic::{AtomicI32 as Port_AtomicI32, Ordering as Port_Ordering};')
        return dict(original_declarations=declarations, original_stores=stores, reads=len(reads),
                    adaptation='same-name AtomicI32; relaxed stores followed by original joins')

    def cells(self, function, names, before, after):
        """Keep shared locals of a function in cells of the same names, through which its workers reach them. before and
        after are the ends of the declarations."""
        for name in names:
            start, end = function_span(self.text, function)
            body = self.text[start:end]
            assert len(re.findall(r'\blet (?:mut )?' + name + r'\b', body)) == 1, (self.name, function, name)
            head, uses = body.split('let mut ' + name + before)
            body = head + 'let ' + name + after + through_pointer(uses, name, name + '.get()')
            self.text = self.text[:start] + body + self.text[end:]

    # The names of constants.

    def define(self, *definitions, gap=''):
        """Put definitions before the first exported function; a line break as the gap leaves an empty line there."""
        point = re.search(r'#\[no_mangle\]\s*pub unsafe extern "C" fn \w+\s*\(', self.text).start()
        self.text = self.text[:point] + '\n'.join(definitions) + '\n' + gap + self.text[point:]

    def handles(self, *names, gap='', extra=(), **uses):
        """The MPI handles, defined in this order and before extra: those of names that the original uses, and those
        that it uses so often."""
        self.text, definitions, found = restore_mpi_handles(self.text, self.tokens, [*names, *uses])
        assert {name: found[name] for name in uses} == uses, (self.name, found)
        self.define(*definitions, *extra, gap=gap)
        self.constants.update({name: dict(original_uses=count, restored_uses=count)
                               for name, count in found.items() if count})

    def vna_type(self, uses):
        """MPI_Type_DS_VNA, which openmx_common.h makes a second name of MPI_FLOAT. Returns the two definitions."""
        common_macros(self.header, 'MPI_Type_DS_VNA')
        assert self.tokens.count('MPI_Type_DS_VNA') == uses and 'MPI_FLOAT' not in self.tokens, self.name
        expanded = ['MPI_FLOAT' if token == 'MPI_Type_DS_VNA' else token for token in self.tokens]
        text, definitions, _ = restore_mpi_handles(self.text, expanded, ['MPI_FLOAT'])
        self.text = re.sub(r'\bMPI_FLOAT\b', 'MPI_Type_DS_VNA', text)
        self.constants.update(
            MPI_FLOAT=dict(original_header_uses=1, restored_alias_uses=1),
            MPI_Type_DS_VNA=dict(original_uses=uses, restored_uses=uses, header='source/openmx_common.h:69',
                                 original_definition='MPI_FLOAT'))
        return [*definitions, 'pub const MPI_Type_DS_VNA: MPI_Datatype = MPI_FLOAT;']

    def arrays(self, expected=None):
        """The names of the sizes of the local arrays; expected is that of restore_common_extents()."""
        if expected is None:
            self.text, records = restore_array_macros(self.text, self.active, common_extents(self.active), self.header)
        else:
            self.text, records = restore_common_extents(self.text, self.active, self.header, **expected)
        self.constants.update(records)

    def header_arrays(self, *macros):
        """The sizes of the arrays that openmx_common.h declares with these macros. Returns the arrays by macro."""
        common_macros(self.header, *macros)
        for macro in macros:
            size, extent, kind, value, arrays = HEADER_ARRAYS[macro]
            for array in arrays:
                assert re.search(r'\b' + array + r'\s*\[\s*' + size + r'\s*\]', self.header), array
                self.text = replaced(self.text, f'static mut {array}: [::core::ffi::{kind}; {value}];',
                                     f'static mut {array}: [::core::ffi::{kind}; {extent}];')
        return {macro: HEADER_ARRAYS[macro][-1] for macro in macros}

    def extent(self, name, size, extent, declarations=1):
        """The size of a local array as the original spells it, in the type and in the first value."""
        edits = []
        for found in matches(r'\blet mut ' + name + r'\s*:\s*\[', self.text, declarations):
            before = self.text[found.start():finish_declaration(self.text, found.start())]
            after = substituted(rf';\s*{size}\s*\]', f'; {extent} as usize]', before, 2)
            edits.append((found.start(), found.start() + len(before), before, after))
        self.text = replacements(self.text, edits)

    def name_angular(self):
        """The sizes of the two local arrays Name_Angular[Supported_MaxL+1][2*(Supported_MaxL+1)+1]."""
        common_macros(self.header, 'Supported_MaxL')
        matches(r'Name_Angular\[Supported_MaxL\+1\]\[2\*\(Supported_MaxL\+1\)\+1\]', self.original, 2)
        self.extent('Name_Angular', 11, '(2 * (Supported_MaxL + 1) + 1)', 2)
        self.extent('Name_Angular', 5, '(Supported_MaxL + 1)', 2)
        runtime = self.tokens.count('Supported_MaxL') - 4
        if not runtime:  # the frontend leaves the definition out
            self.text += '\npub const Supported_MaxL: ::core::ffi::c_int = 4;\n'
        assert rust_tokens(self.text).count('Supported_MaxL') == 9 + runtime, self.name
        self.constants['Supported_MaxL'] = dict(value=4, original_array_declarations=2, restored_types_and_initializers=4,
                                                retained_runtime_uses=runtime)

    def common(self, *names, **uses):
        """Macros of openmx_common.h whose names the frontend kept: names that the original may use, and those that it
        uses so often."""
        records = common_constants(self.text, self.active, self.header, *names, *uses)
        assert {name: records[name]['original_uses'] for name in uses} == uses, (self.name, records)
        self.constants.update(records)

    def kept(self, values=None, **uses):
        """Constants whose names the frontend kept at every use, by name with the uses in the original. values are
        those that a macro of the original or of its header gives them."""
        values = values or {}
        names = rust_tokens(self.text)
        for name, count in uses.items():
            assert (self.tokens.count(name), names.count(name)) == (count, count + 1), (self.name, name, count)
        check_macros(self.header + '\n' + self.original_text, values)
        verify_constants(self.text, values, uses)
        self.constants.update({name: dict({'value': values[name]} if name in values else {}, original_uses=count,
                                          retained_uses=count) for name, count in uses.items()})

    def unused_min(self):
        """The function-like macro MIN, which the original defines and never uses."""
        matches(r'^#define MIN\(a,b\) \(\(a\)<\(b\)\)\?\s*\(a\):\(b\)\s*$', self.original)
        assert 'MIN' not in self.tokens and 'MIN' not in rust_tokens(self.text), self.name
        self.define('#[allow(unused_macros)]\nmacro_rules! MIN {\n'
                    '($a:expr, $b:expr) => { if ($a) < ($b) { ($a) } else { ($b) } };\n}')
        self.constants['MIN'] = dict(parameters=['a', 'b'], original_uses=0, restored_uses=0,
                                     retained_unused_definition=True)

    def null(self, arguments=None, comparisons=None, argument='NULL.cast()', compared='{} {} NULL.cast()',
             inverted=()):
        """NULL where the original writes it. arguments counts it by callee, comparisons by what is compared, a variable
        or `callee(`; without them the counts are only those of the original.

        A pointer that the original tests without NULL stays as it is. inverted names the variables with a test that
        the frontend turned round, once per such test.
        """
        names = rust_tokens(self.text).count('NULL')
        tests = self.pointer_tests(compared, inverted)
        assert comparisons in (None, tests), (self.name, tests)
        callees = {}
        for found in re.finditer(r'\bNULL\b', self.active):
            if re.search(r'[=!]=\s*$', self.active[:found.start()]):
                continue
            depth, at = 0, found.start() - 1
            while depth >= 0:
                depth += {')': 1, '(': -1}.get(self.active[at], 0)
                at -= 1
            callee = re.search(r'(\w+)\s*$', self.active[:at + 1])[1]
            callees[callee] = callees.get(callee, 0) + 1
        assert arguments in (None, callees), (self.name, callees)
        edits, already = [], 0
        for callee, count in callees.items():
            found = 0
            for call in re.finditer(r'(?<!fn )(?<![\w.])' + callee + r'\s*\(', self.text):
                end = block_end(self.text, call.end() - 1)
                values = self.text[call.end():end]
                spelled, changed = re.subn(r'::core::ptr::null_mut::<\s*([^<>]*?)\s*,?\s*>\s*\(\s*\)',
                                           lambda kind: argument.format(kind[1]), values)
                there = len(re.findall(r'\bNULL\b', values))
                if changed:
                    edits.append((call.end(), end, values, spelled))
                found, already = found + changed + there, already + there
            assert found == count, (self.name, callee, found, count)
        self.text = replacements(self.text, edits)
        uses = self.tokens.count('NULL')
        # Before this step the text has the definition, and the uses that the frontend kept.
        assert not uses or names == already + 1, (self.name, names, already)
        assert sum(callees.values()) + sum(tests.values()) == uses, (self.name, callees, tests, uses)
        assert rust_tokens(self.text).count('NULL') == names + uses - already, (self.name, names, uses, already)
        self.constants['NULL'] = dict(original_uses=uses, restored_uses=uses - already, arguments=callees,
                                      comparisons=tests, tests_turned_round_by_the_frontend=len(inverted))

    def pointer_tests(self, compared, inverted):
        """Spell the comparisons with NULL. Returns how many there are, by variable or `callee(`."""
        assert not re.search(r'\bNULL\s*[=!]=', self.active), self.name
        tests = {}
        for found in re.finditer(r'(==|!=)\s*NULL\b', self.active):
            before = self.active[:found.start()].rstrip()
            variable = re.search(r'\w+$', before)
            tests.setdefault(variable[0] if variable else tested_call(before), []).append(
                (found.start(), found[1] == '!=', True))
        counts, edits = {name: len(rows) for name, rows in tests.items()}, []
        for name, rows in tests.items():
            called = name.endswith('(')
            if not called:
                # The frontend writes a test of the bare pointer in the same way.
                rows += [(found.start(), not found[1], False) for found in
                         re.finditer(r'\b(?:if|while)\s*\(\s*(!?)\s*' + name + r'\s*\)', self.active)]
            places, tested = [], r'(!?)(?<![\w.])(?<!fn )(' + name.rstrip('(') + r')\b\s*' + r'\(' * called
            for found in re.finditer(tested, self.text):
                end = block_end(self.text, found.end() - 1) if called else found.end(2)
                tail = re.match(r'\s*\.is_null\(\)', self.text[end:end + 200])
                if tail:
                    places.append((found.start(), end + tail.end(), found[1] == '!', self.text[found.start(2):end]))
            assert len(places) == len(rows), (self.name, name, len(places), len(rows))
            pairs = list(zip(sorted(rows), places))
            turned = [row for row, place in pairs if row[1] != place[2]]
            assert len(turned) == list(inverted).count(name), (self.name, name, turned)
            edits += [(start, end, self.text[start:end], compared.format(tested, '!=' if negated else '=='))
                      for (_, _, explicit), (start, end, negated, tested) in pairs if explicit]
        self.text = replacements(self.text, edits)
        return counts

    # The branches of measure_time, which the original defines as 0.

    def restore_timing(self, anchors=(), beside=(), retained=(), condition='measure_time != 0', zero='0.0f64'):
        """Put back the branches `if (measure_time)` that the frontend folded.

        anchors: rows (function or None for the text, line or lines, place, anchor[, index, count, lead]). The place is
        before or after the anchor, a scope or a pattern of a statement (that one of count), or begin or end inside the
        scope; the end of the function has the anchor None. The branches at the lines of beside stand next to a
        statement of the original that has a label, and need no anchor. Those of retained the frontend kept: they are
        the only ones in the text, and say what the original says.
        """
        anchors = [(function, [lines] if isinstance(lines, int) else list(lines), *rest)
                   for function, lines, *rest in anchors]
        parents = {child['id']: identity for (kind, identity), node in self.nodes.items() if kind == 'stmt'
                   for child in node.get('children', ()) if child['kind'] == 'stmt'}
        rows, bodies = {}, {}
        for line in [line for _, lines, *_ in anchors for line in lines] + [*beside, *retained]:
            assert line not in rows, (self.name, line)
            rows[line], bodies[line] = self.timing_branch(line, line in retained)
            rows[line]['parent'] = parents[rows[line]['original_if']]
        folded = {row['original_if'] for line, row in rows.items() if line not in retained}
        points = {}
        for function, lines, place, anchor, *rest in anchors + [
                (None, [line], *self.labelled_neighbour(rows[line], folded)) for line in beside]:
            index, count, lead = [*rest, *(0, 1, '\n')[len(rest):]]
            points.setdefault(self.point(function, place, anchor, index, count), (lead, []))[1].extend(lines)
            for line in lines:
                rows[line].update(function=function, insertion=place, anchor=anchor, occurrence=index)
                if isinstance(anchor, int):
                    rows[line]['anchor_span'] = self.statement(anchor)['span']
        rust = lambda line, tested: ('if ' + tested + ' {\n' + self.timing_statements(rows[line], bodies[line], zero)
                                     + '\n}\n')
        matches(r'\bif\b[^{};]*\bmeasure_time\b', self.text, len(retained))
        for line in retained:
            tested = without_white_space(rows[line]['condition']).replace('measure_time', 'measure_time != 0')
            matches(tokens_pattern(rust(line, tested.replace('==0', ' == 0 as ::core::ffi::c_int'))), self.text)
        back = lambda line: rust(line, condition + ' && OMPID == 0' * ('OMPID' in rows[line]['condition']))
        self.text = replacements(self.text, [(point, point, '', lead + ''.join(map(back, sorted(lines))))
                                             for point, (lead, lines) in points.items()])
        self.timing = [rows[line] for line in sorted(rows)]

    def timing_branch(self, line, retained):
        """The record of the branch `if (measure_time)` at this line of the original, and the text behind its head."""
        identity, = self.statements_at('If {', [line])
        node = self.nodes['stmt', identity]
        lines = line_offsets(self.original_text)
        source = self.original_text[lines[line - 1]:lines[node['span']['end_line']]].strip()
        head = re.match(r'if\s*\(([^()]*\bmeasure_time\b[^()]*)\)', source)
        assert head and (retained or head[1] in ('measure_time', 'measure_time && OMPID==0')), (self.name, line, source[:80])
        inner = next(child['id'] for child in node['children'] if child['kind'] == 'stmt')
        compound = self.nodes['stmt', inner]['kind_debug'].startswith('Compound(')
        assert self.text.count("'port_c_scope_" + str(inner) + ':') == (retained and compound), (self.name, line)
        return dict(original_line=line, original_if=identity, original_body=inner, condition=head[1],
                    source_span=node['span'], original_sha256=sha(source.encode()),
                    insertion='retained by the frontend'), source[head.end():].strip()

    def timing_statements(self, row, body, zero):
        """The Rust text of a folded branch. Nothing but clocks, their sums, printf of them, and a flush is there."""
        compound = self.nodes['stmt', row['original_body']]['kind_debug'].startswith('Compound(')
        if compound:
            assert body.startswith('{') and body.endswith('}'), row
            body = body[1:-1]
        rules = ((r'dtime\(&(\w+)\);', lambda m: 'dtime(&raw mut ' + m[1] + ');'),
                 (r'(time\d+)\s*=\s*0\.0\s*;', lambda m: m[1] + ' = ' + zero + ';'),
                 (r'(time\d+)\s*(\+?=)\s*etime\s*-\s*stime\s*;', lambda m: f'{m[1]} {m[2]} etime - stime;'),
                 (r'printf\("((?:\\.|[^"\\])*)"\s*,\s*([\w\s,-]+)\);', lambda m: 'printf(b"' + m[1]
                  + '\\0" as *const u8 as *const ::core::ffi::c_char, ' + without_white_space(m[2]) + ');'),
                 (r'fflush\(stdout\);', lambda m: 'fflush(CGlobals::stdout);'))
        statements = []
        while body := body.lstrip():
            found, spelled = next(((found, spelled) for pattern, spelled in rules if (found := re.match(pattern, body))),
                                  (None, None))
            assert found, (self.name, row['original_line'], body[:80])
            statements.append(spelled(found))
            body = body[found.end():]
        rust = '\n'.join(statements)
        return "'port_c_scope_" + str(row['original_body']) + ': {\n' + rust + '\n}' if compound else rust

    def labelled_neighbour(self, row, folded):
        """Where a folded branch goes: beside the next statement around it whose scope has a label, past the branches
        that are folded with it. Returns the place and the anchor."""
        children = [child['id'] for child in self.nodes['stmt', row['parent']]['children'] if child['kind'] == 'stmt']
        first = last = children.index(row['original_if'])
        while first > 0 and children[first - 1] in folded:
            first -= 1
        while last + 1 < len(children) and children[last + 1] in folded:
            last += 1
        places = [('begin', row['parent']) if first == 0 else ('after', children[first - 1]),
                  ('before', children[last + 1]) if last + 1 < len(children) else ('end', row['parent'])]
        return next(place for place in places if len(re.findall(rf"'port_c_scope_{place[1]}:\s*\{{", self.text)) == 1)

    def point(self, function, place, anchor, index, count):
        """The offset of an anchor of restore_timing()."""
        begin, end = function_span(self.text, function) if function else (0, len(self.text))
        if anchor is None:
            assert place == 'end', (self.name, function)
            return end - 1
        if isinstance(anchor, str):
            found = matches(anchor, self.text[begin:end], count)[index]
            return begin + (found.start() if place == 'before' else found.end())
        start, stop = scope_block(self.text, anchor)
        assert begin <= start and stop <= end, (self.name, function, anchor)
        return dict(before=start, begin=self.text.index('{', start) + 1, end=stop - 1, after=stop)[place]

    def preserved_timing(self, lines):
        """The branches `if (measure_time==1)` at these lines of the original, which the frontend kept."""
        assert [self.original.count('\n', 0, found.start()) + 1 for found in
                re.finditer(r'if\s*\(measure_time==1\)', self.original)] == lines, self.name
        rows = []
        for line, found in zip(lines, matches(r'if measure_time == 1 as ::core::ffi::c_int \{', self.text, len(lines))):
            body = self.text[found.start():block_end(self.text, found.end() - 1)]
            scope = re.search(r"'port_c_scope_(\d+):", body)
            rows.append(dict(original_line=line, preserved_scope=int(scope[1]) if scope else None,
                             preserved_body_sha256=sha(body.encode())))
        return rows

    def measure_time(self, **notes):
        """After the branches are back: measure_time stands at every use of the original, and is 0."""
        self.kept({'measure_time': 0}, measure_time=self.tokens.count('measure_time'))
        self.constants['measure_time'].update(notes)

    # What must not change.

    def calls(self, *functions):
        """How often the original calls each of these functions, and the text as often."""
        found = {name: calls_of(name, self.active) for name in functions}
        assert found == {name: calls_of(name, self.text) for name in functions}, (self.name, found)
        return found

    def functions(self, *names):
        """The functions that the original defines; the text has each of them once, and no other."""
        assert sorted(names) == sorted(self.defined) == sorted(function_names(self.text)), (self.name, self.defined)
        return list(names)

    def buffered_output(self, calls, file, buffer):
        """The setvbuf calls for xt3, a machine that the build does not have; the text has none. Returns the record."""
        inactive = re.findall(r'#ifdef xt3\s+(.*?)#endif', self.original, re.S)
        call = r'setvbuf\(' + file + ',' + buffer + r',_IOFBF,fp_bsize\);\s*'
        assert len(inactive) == calls and all(re.fullmatch(call, text) for text in inactive), self.name
        assert not re.search(r'\bsetvbuf\b|\b_IOFBF\b', self.text), self.name
        return dict(enabled=False, original_setvbuf_calls=calls, runtime_verification=False)


class Region:
    """One parallel region: its pragma, its block of the generated text (body), and what becomes of the block (text).

    private and shared are the lists of the clauses, implicit the variables that are private without a clause, writes
    the shared locals that the region writes. wrapper is the block that the frontend put around the loop of a reduction
    clause. loops are the C loops whose bounds depend on the worker: variable, first value, relation and last value.
    """

    def __init__(self, unit, line, function=None, scope=None, private=None, shared=None, implicit=(), writes=(),
                 wrapper=None):
        self.unit, self.line, self.directive = unit, line, unit.directives[line]
        self.scope, self.wrapper, self.views = unit.construct(line), wrapper, {}
        assert scope in (None, self.scope), (unit.name, line, scope, self.scope)
        assert bool(wrapper) == ('reduction' in self.directive.clauses), (unit.name, line)
        self.start, self.end = scope_block(unit.text, wrapper or self.scope)
        self.block = self.body = unit.text[self.start:self.end]
        if wrapper:
            self.body, self.added = reduction(self.block, self.scope, self.directive.names('reduction'))
        self.text = self.body
        entry = unit.entry(self.start)
        self.function = entry[1]
        assert function in (None, self.function), (unit.name, line, function, self.function)
        self.shared, self.private = self.directive.names('shared'), self.directive.names('private')
        assert private in (None, ','.join(self.private)), (unit.name, line, self.private)
        assert shared in (None, ','.join(self.shared)), (unit.name, line, self.shared)
        visible, self.copies, self.declarations = unit.visible(self.start), [], []
        for name in [*self.private, *implicit]:
            at = visible[name]
            self.copies.append(unit.text[at:finish_declaration(unit.text, at)])
            self.declarations.append(dict(name=name, declaration_offset_in_function=at - entry.start()))
            assert self.copies[-1].startswith('let mut '), (unit.name, line, name)
        self.inside = re.findall(r'\blet (?:mut )?(\w+)\s*:', self.body)
        own, copied = declarations(self.body), {*self.private, *implicit, *self.directive.names('reduction')}
        changed = {name for at, name in written(self.body) if name in visible and name not in copied
                   and not any(name == local and begin < at < end for begin, end, local in own)}
        assert changed == set(writes), (unit.name, line, 'shared locals that the region writes', sorted(changed))
        self.same_distribution()

    def same_distribution(self):
        """The region asks for the team, calls MPI and divides its loops among the workers as in the original."""
        unit, source = self.unit, self.unit.source(self.scope)
        for pattern in (TEAM_QUERY, MPI_CALL):
            assert pattern.findall(source) == pattern.findall(self.body), (unit.name, self.line, pattern.findall(source))
        by_worker = lambda loops: sorted(loop for loop in loops if re.search(r'\b(?:OMPID|Nthrds)\b', ' '.join(loop)))
        self.loops = by_worker((name, plain(first), relation, plain(last))
                               for name, first, relation, last, _ in C_LOOP.findall(source))
        found = by_worker((name, c_spelling(first), relation, c_spelling(last))
                          for name, first, _, relation, last in RUST_LOOP.findall(self.body))
        assert found == self.loops, (unit.name, self.line, found, self.loops)
        steps = [sorted(map(without_white_space, re.findall(r'\w+\s*\+=\s*[^;)]*\bNthrds\b', text)))
                 for text in (source, self.body)]
        assert steps[0] == steps[1], (unit.name, self.line, steps)

    def holds(self, *statements, count=1):
        """Each of these texts stands exactly so often in the generated block."""
        found = {statement: self.body.count(statement) for statement in statements}
        assert set(found.values()) <= {count}, (self.unit.name, self.line, found)

    def stride(self):
        """The one loop whose iterations the workers take in turn, as the original writes it."""
        (variable, first, relation, last), = self.loops
        self.holds(variable + ' += Nthrds;')
        return f'{variable}={first}; {variable}{relation}{last}; {variable}+=Nthrds'

    def only_team_size(self):
        """The one statement of the region stores the size of the team in the shared local."""
        name, = self.shared
        assert re.fullmatch(LABEL.pattern + r'\s*' + name + r' = omp_get_num_threads\(\);\s*\}', self.body), self.line

    def share(self, *names, bare=False):
        """The region uses these shared locals through raw pointers of the same names to their storage."""
        for name in names:
            self.text = through_pointer(self.text, name, bare=bare)
            self.views[name] = name

    def serialize(self, pattern, count=1, note=''):
        """One worker at a time runs the statements that match the pattern."""
        self.text = serialized(self.text, pattern, count, note)

    def serialize_loops(self, name, *scopes):
        """The loops at these scopes are the only uses of a shared local. One worker at a time runs each of them."""
        without = self.text
        for scope in scopes:
            without = in_place(without, scope, lambda block: '')
            self.text = in_place(self.text, scope, critical)
        assert not re.search(r'\b' + name + r'\b', without), (self.unit.name, self.line, name)
        self.share(name)

    def finish(self, *lines):
        """The barrier and the flush at these lines of the original, which are the last statements of the region."""
        end = self.unit.nodes['stmt', self.scope]['span']['end_line']
        behind = self.unit.active.split('\n')[self.unit.directives[lines[-1]].last:end]
        assert ''.join(behind).strip() == '}', (self.unit.name, self.line, behind)
        self.text = at_end(self.text, *({'barrier': BARRIER, 'flush': FLUSH}[self.unit.directives[line].kind]
                                        for line in lines))

    def join(self, note=None, opening='', condition=None, block=False, **notes):
        """Put the region into the text of the unit, as what a team runs, and record it. opening is a comment before the
        pointers to the shared locals, condition the Rust form of the `if` clause. block asks for the braces around the
        pointers also when there are none. notes come into the record."""
        clause = {'condition': self.directive.clauses['if']} if 'if' in self.directive.clauses else {}
        assert c_spelling(condition or '') == plain(clause.get('condition', '')), (self.unit.name, self.line, clause)
        text = team(self.text, self.copies, note, condition)
        if self.views or block:
            pointers = ''.join(f'let {pointer} = &raw mut {name};\n' for pointer, name in self.views.items())
            label = f"'port_c_scope_{self.wrapper}: " if self.wrapper else ''
            text = label + '{\n' + opening + pointers + text + '\n}'
        assert LABEL.findall(text) == LABEL.findall(self.block), (self.unit.name, self.line)
        self.unit.text = replacements(self.unit.text, [(self.start, self.end, self.block, text)])
        row = dict(function=self.function, original_pragma_line=self.line, original_scope=self.scope,
                   original_span=self.unit.nodes['stmt', self.scope]['span'], directive=self.directive.text,
                   shared=self.shared, private=self.private, original_body_sha256=sha(self.body.encode()), **clause)
        self.unit.regions.append(dict(row, **notes))
