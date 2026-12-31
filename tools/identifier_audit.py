"""Name and declaration checks for translated source units."""
from pathlib import Path
import collections
import copy
import dataclasses
import fnmatch
import hashlib
import itertools
import math
import re
import typing

VIOLATIONS = ('case_or_separator_changed', 'renamed_original', 'not_in_original_function',
              'parameter_mismatch', 'module_not_original', 'unregistered_auxiliary',
              'macro_not_instantiated')
PORT = re.compile(r'(?:Port(?:_|[A-Z])|port_|PORT_)\w*')
C2RUST = re.compile(r'fresh\d+|vla(?:_\d+)?|s_\d+|current_block(?:_\d+)?|_?port_c_scope_\d+|[Cc]2[Rr]ust\w*')
SYSTEM = re.compile(r'_\w*|tm_\w+|(?:ompi_|MPI_[A-Z]|fftw_|omp_)\w*')
STD_TRAITS = set('''Add AddAssign AsMut AsRef BitAnd BitOr BitXor Borrow BorrowMut Clone Copy Debug Default
Deref DerefMut Display Div DivAssign DoubleEndedIterator Drop Eq Error ExactSizeIterator Extend Fn FnMut
FnOnce From FromIterator FromStr Hash Index IndexMut Into IntoIterator Iterator Mul MulAssign Neg Not Ord
PartialEq PartialOrd Product Read Rem RemAssign Seek Send Shl Shr Sub SubAssign Sum Sync Termination
ToString TryFrom TryInto Write'''.split())
KEYWORDS = set('''as async await break const continue crate dyn else enum extern false fn for if impl in let
loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while
abstract become box do final macro override priv typeof unsized virtual yield try'''.split())
PATTERN_WORDS = {'mut', 'ref', 'box', '_', 'true', 'false', 'self', 'Self', 'crate', 'super'}
OPERAND_END = {'0', ')', ']', '}', '>', '>>', '?', 'self', 'Self', 'true', 'false', 'await'}      # or a name
OPERAND_END_OR_NOT = {'}', '>', '>>'}      # they also end a statement, or are operators themselves
OPEN = {'(': ')', '[': ']', '{': '}'}
TEST_ATTR = re.compile(r'^#\[\s*(?:test\s*\]|cfg\s*\(\s*(?:test|all\s*\(\s*test\b))')
TOKEN = re.compile(r'''(?P<skip>\s+|//[^\n]*)
 |(?P<block>/\*)
 |(?P<raw>[bc]?r(?P<hashes>\#*)")
 |(?P<lit>[bc]?"(?:\\.|[^"\\])*"
   |b?'(?:\\(?:x[0-9A-Fa-f]{2}|u\{[0-9A-Fa-f_]{1,8}\}|.)|[^'\\\n])'
   |[0-9][0-9_]*(?:\.(?![.A-Za-z_])[0-9_]*)?(?:[eE][-+]?[0-9_]*)?\w*)
 |(?P<tok>'(?:r\#)?[A-Za-z_]\w*|(?:r\#)?[A-Za-z_]\w*|::|->|=>|\.\.=|\.\.\.|\.\.|==|!=|<=|>=|&&|\|\||<<=|>>=
   |[-+*/%^&|]=|<<|>>|[\#!{}()\[\];,.:?@&|^+\-*/%<>=~$])''', re.X | re.S)
BLOCK_EDGE = re.compile(r'/\*|\*/')


C_LEXICAL = re.compile(r'/\*.*?\*/|//[^\n]*|"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\'', re.S)


def strip_c(text):
    # One left-to-right pass, so a `/*` inside a string (`"ls dir/*.dat"`) is
    # not a comment. Removed comments keep their line breaks.
    return C_LEXICAL.sub(lambda m: '\n' * m[0].count('\n') if m[0][0] == '/' else ' ', text)


def without_comments(text):
    """C text with its literals. A comment is one space, as for the preprocessor."""
    return C_LEXICAL.sub(lambda m: ' ' if m[0][0] == '/' else m[0], text)


def strip_fortran(text):
    return re.sub(r"!.*|'(?:''|[^'])*'|\"(?:\"\"|[^\"])*\"", ' ', text)


def is_name(token):
    return (token[0].isalpha() or token[0] == '_' or token.startswith('r#')) and token not in KEYWORDS


def bare(name):
    return name[2:] if name.startswith('r#') else name


def normalized(name):
    return name.lower().replace('_', '')


# Original C sources ---------------------------------------------------------

C_TOKEN = re.compile(r'[A-Za-z_]\w*|[0-9][\w.]*|\S')
C_DIRECTIVE = re.compile(r'^[ \t]*#(?:[^\n]*\\\n)*[^\n]*', re.M)
C_DEFINE = re.compile(r'^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)', re.M)
C_NOT_FUNCTION = {'if', 'for', 'while', 'switch', 'return', 'sizeof', 'case', 'else', 'do', 'goto'}
# ELPA templates build names as `bandred_&` / `&MATH_DATATYPE&` / `&_&` / `&ELPA_PRECISION`:
# the preprocessor replaces each continued piece, then Fortran joins the pieces.
FORTRAN_DEFINE = re.compile(r'^[ \t]*#[ \t]*define[ \t]+(\w+)[ \t]+"?(\w+)"?[ \t]*$', re.M)
FORTRAN_CHAIN = re.compile(r'\w+(?:[ \t]*&[ \t]*\n(?:[ \t]*#[^\n]*\n)*[ \t]*&[ \t]*\w+)+')
FORTRAN_JOIN = re.compile(r'[ \t]*&[ \t]*\n(?:[ \t]*#[^\n]*\n)*[ \t]*&[ \t]*')
# The bundled ELPA is built by OpenMX's makefile with config-f90.h in double precision. It
# includes its templates once for the real and once for the complex case.
FORTRAN_CASES = ({'REALCASE': '1', 'DOUBLE_PRECISION': '1', 'DOUBLE_PRECISION_REAL': '1'},
                 {'COMPLEXCASE': '1', 'DOUBLE_PRECISION': '1', 'DOUBLE_PRECISION_COMPLEX': '1'})
FORTRAN_PROCEDURE = re.compile(r'^[^\n!]*?\b(subroutine|function)[ \t]+(\w+)[ \t]*\(([^)]*)\)', re.I | re.M)
FORTRAN_END = re.compile(r'^[ \t]*end[ \t]*(?:subroutine|function)\b[^\n]*', re.I | re.M)
C_TYPE_WORDS = {'void', 'char', 'short', 'int', 'long', 'float', 'double', 'signed', 'unsigned', '_Bool',
                'const', 'volatile', 'register', 'restrict', 'static', 'inline', 'extern', 'struct',
                'union', 'enum'}


@dataclasses.dataclass
class CSource:
    identifiers: set   # every identifier, including preprocessor lines
    functions: dict    # name -> [(parameter names, identifiers of the definition)]
    prototypes: dict   # name -> [parameter names]
    globals: set       # file scope outside definitions and prototype parameters, and macro names


def cpp_true(expression, macros):
    """Value of a preprocessor condition; undefined names are 0."""
    def name(m):
        word = m.group()
        if word in ('and', 'or', 'not'):
            return word
        value = macros.get(word, '0')
        return value if value.isdigit() else '1' if value else '1'
    expression = re.sub(r'defined\s*\(\s*(\w+)\s*\)|defined\s+(\w+)',
                        lambda m: ' 1 ' if (m[1] or m[2]) in macros else ' 0 ', expression)
    expression = expression.replace('&&', ' and ').replace('||', ' or ').replace('!=', ' <> ')
    expression = expression.replace('!', ' not ').replace('<>', '!=')
    try:
        return bool(eval(re.sub(r'\b[A-Za-z_]\w*\b', name, expression), {'__builtins__': {}}))
    except Exception:
        return False


def cpp_active(text, macros):
    """Lines kept by the preprocessor (others blanked) and the #defines made, updating macros."""
    out, stack, active, defines = [], [], True, []
    for line in text.split('\n'):
        m = re.match(r'[ \t]*#[ \t]*(\w+)[ \t]*(.*)', line)
        if m is None:
            out.append(line if active else '')
            continue
        directive, rest = m.groups()
        word = (rest.split() or [''])[0]
        if directive in ('if', 'ifdef', 'ifndef'):
            cond = (word in macros if directive == 'ifdef' else word not in macros if directive == 'ifndef'
                    else cpp_true(rest, macros))
            stack.append((active, cond))
            active = active and cond
        elif directive == 'elif' and stack:
            parent, taken = stack[-1]
            cond = not taken and cpp_true(rest, macros)
            stack[-1] = (parent, taken or cond)
            active = parent and cond
        elif directive == 'else' and stack:
            parent, taken = stack[-1]
            stack[-1] = (parent, True)
            active = parent and not taken
        elif directive == 'endif':
            active = stack.pop()[0] if stack else True
        elif active and directive == 'define' and re.fullmatch(r'\w+', word):
            value = rest[len(word):].strip().strip('"\'')
            macros[word] = value
            defines.append((word, value))
        elif active and directive == 'undef':
            macros.pop(word, None)
        out.append('')
    return '\n'.join(out), defines


def fortran_procedures(folder, head_spellings=None):
    """Preprocessed procedures of a Fortran directory: lower name -> [(dummy args, identifiers)].

    Original lexical spelling and dummy arguments retain their exact case.
    Only procedure lookup keys are case-folded; optional head_spellings records
    the actual procedure definition names separately from their uses.
    Also returns the identifiers outside procedures (module scope) and the
    procedure names. The later of FORTRAN_CASES adds only the procedures that
    the earlier one does not make, so that each keeps one vocabulary.
    """
    head_spellings = collections.defaultdict(set) if head_spellings is None else head_spellings
    procedures, scope = fortran_case(folder, FORTRAN_CASES[0], head_spellings)
    for case in FORTRAN_CASES[1:]:
        spellings = collections.defaultdict(set)
        for name, definitions in fortran_case(folder, case, spellings)[0].items():
            if name not in procedures:
                procedures[name] = definitions
                head_spellings[name] |= spellings[name]
    return procedures, scope


def fortran_case(folder, case, head_spellings):
    """fortran_procedures for one case of the templates.

    Templates included more than once are instantiated for every value their
    active #defines take in the directory.
    """
    files = sorted(f for f in folder.iterdir() if f.suffix.lower() in ('.f90', '.f'))
    base = {}
    for header in ('config-f90.h', 'precision_macros.h'):
        if header == 'precision_macros.h':
            base.update(case)
        if (folder / header).exists():
            cpp_active((folder / header).read_text(errors='replace'), base)
    values = collections.defaultdict(set)
    for f in files:
        for name, value in cpp_active(f.read_text(errors='replace'), dict(base))[1]:
            if re.fullmatch(r'\w+', value):
                values[name].add(value)
    procedures, scope = collections.defaultdict(list), set()
    for f in files:
        active = strip_fortran(cpp_active(f.read_text(errors='replace'), dict(base))[0])
        varying = sorted(m for m in values if m not in base and len(values[m]) > 1
                         and re.search(r'\b%s\b' % m, active))
        for combo in itertools.product(*(sorted(values[m]) for m in varying)):
            macros = {k: v for k, v in base.items() if re.fullmatch(r'\w+', v)}
            macros.update({m: next(iter(values[m])) for m in values if len(values[m]) == 1 and m not in base})
            macros.update(zip(varying, combo))
            text = re.sub(r'\b[A-Za-z_]\w*\b', lambda m: macros.get(m.group(), m.group()), active)
            text = re.sub(r'&[ \t]*\n(?:[ \t]*\n)*[ \t]*&?', '', text)   # blanked directives may intervene
            # Match every head with its own END, so that a host procedure spans
            # the internal procedures after its `contains` (they use the host's
            # variables by host association), and each internal one is recorded.
            heads = list(FORTRAN_PROCEDURE.finditer(text))
            marks = sorted([(h.start(), h) for h in heads] + [(m.start(), m) for m in FORTRAN_END.finditer(text)],
                           key=lambda mark: mark[0])
            spans, opened = {}, []
            for _, m in marks:
                if m.re is FORTRAN_PROCEDURE:
                    opened.append(m)
                elif opened:
                    spans[opened.pop().start()] = m.end()
            outside, pos = [], 0
            for head in heads:
                stop = spans.get(head.start(), len(text))
                args = [a.strip() for a in head[3].split(',') if a.strip()]
                body = set(re.findall(r'\b[A-Za-z_]\w*', text[head.start():stop]))
                procedures[head[2].lower()].append((args, body))
                head_spellings[head[2].lower()].add(head[2])
                if head.start() >= pos:
                    outside.append(text[pos:head.start()])
                    pos = stop
            outside.append(text[pos:])
            scope |= set(re.findall(r'\b[A-Za-z_]\w*', ''.join(outside)))
    return procedures, scope


def c_ident(token):
    return token[0].isalpha() or token[0] == '_'


def bracket_pairs(tokens):
    """Index of the partner of every bracket of the tokens; None for the other tokens."""
    pair, stack = [None] * len(tokens), []
    closing = {')': '(', ']': '[', '}': '{'}
    for i, tok in enumerate(tokens):
        if tok in ('(', '[', '{'):
            stack.append(i)
        elif tok in closing and stack and tokens[stack[-1]] == closing[tok]:
            j = stack.pop()
            pair[i], pair[j] = j, i
    return pair


def c_parameters(tokens):
    """Names of a prototyped C parameter list; None for an unnamed parameter."""
    groups, group, depth = [], [], 0
    for tok in tokens:
        if tok == ',' and depth == 0:
            groups.append(group)
            group = []
            continue
        depth += tok in ('(', '[')
        group.append((tok, depth))
        depth -= tok in (')', ']')
    groups.append(group)
    names = []
    for group in groups:
        words = [tok for tok, _ in group if c_ident(tok)]
        if not words or (words == ['void'] and len(groups) == 1):
            continue
        if any(tok == '(' for tok, _ in group):
            inner = [tok for tok, d in group if d == 1 and c_ident(tok)]
            names.append(inner[0] if inner else None)
            continue
        top = [tok for tok, d in group if d == 0 and c_ident(tok)]
        others = [w for w in top if w not in C_TYPE_WORDS]
        if not top or top[-1] in C_TYPE_WORDS:
            names.append(None)
        elif len(others) >= 2:
            names.append(others[-1])
        else:
            at = top.index(others[0])
            prev = top[at - 1] if at else None
            names.append(others[0] if prev and prev not in ('struct', 'union', 'enum') else None)
    return names


def c_macros(stripped):
    """File-defined replacement tokens and parameters, without expanding C."""
    macros = collections.defaultdict(list)
    for directive in C_DIRECTIVE.findall(stripped):
        logical = re.sub(r'\\\r?\n', '', directive)
        head = re.match(r'^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)(.*)', logical, re.S)
        if head is None:
            continue
        body, parameters = head[2], None
        # Only an immediately adjacent `(` declares a function-like macro.
        if body.startswith('('):
            close = body.index(')')
            parameters = frozenset(w for w in C_TOKEN.findall(body[1:close]) if c_ident(w))
            body = body[close + 1:]
        macros[head[1]].append((parameters, C_TOKEN.findall(body)))
    return macros


def c_macro_identifiers(tokens, macros):
    """Names from replacement bodies actually reachable at these call sites.

    This supplements the lexical spelling check, not preprocessing or binding
    proof. Formal parameters introduce no local names. A function-like macro
    needs `(`, including through an object-like alias; unrelated replacement
    bodies never become vocabulary for the entire file or another function.
    """
    words, seen = set(), set()

    def visit(current, parameters=frozenset(), call_after=False):
        for i, token in enumerate(current):
            if not c_ident(token) or token in parameters:
                continue
            words.add(token)
            called = (current[i + 1] == '(' if i + 1 < len(current) else call_after)
            for index, (formals, body) in enumerate(macros.get(token, ())):
                if formals is not None and not called:
                    continue
                key = (token, index, called)
                if key in seen:
                    continue
                seen.add(key)
                visit(body, formals or frozenset(), called)

    visit(tokens)
    return words


def c_parse(text):
    stripped = strip_c(text)
    macros = c_macros(stripped)
    t = C_TOKEN.findall(C_DIRECTIVE.sub(' ', stripped))
    pair, n = bracket_pairs(t), len(t)
    functions, prototypes = collections.defaultdict(list), collections.defaultdict(list)
    scope = set(C_DEFINE.findall(stripped))
    k, depth, heads = 0, 0, []
    while k < n:
        tok = t[k]
        prev = t[k - 1] if k else ';'
        typed = prev == '*' or (c_ident(prev) and prev not in C_NOT_FUNCTION)
        declarator = (depth == 0 and c_ident(tok) and tok not in C_NOT_FUNCTION and tok not in C_TYPE_WORDS
                      and k + 1 < n and t[k + 1] == '(' and pair[k + 1] is not None
                      and (typed or prev in (';', '}')))   # `main(argc, argv)` has an implicit int
        if declarator:
            close = pair[k + 1]
            m, old_style = close + 1, False
            if m < n and t[m] != '{':
                e = m
                while e < n and (c_ident(t[e]) or t[e] in (',', ';', '*', '[', ']') or t[e][0].isdigit()):
                    e += 1
                if e < n and t[e] == '{' and e > m and t[e - 1] == ';':
                    m, old_style = e, True
            if m < n and t[m] == '{' and pair[m] is not None:
                inner = t[k + 2:close]
                params = [w for w in inner if c_ident(w)] if old_style else c_parameters(inner)
                words = c_macro_identifiers(t[k:pair[m] + 1], macros)
                functions[tok].append((params, words))
                scope.add(tok)
                # `#ifdef A`, `int f()`, `#else`, `int main(int argc, ...)`, `#endif`, `{`: f has this body too.
                at = k
                for start, stop, other, parameters in reversed(heads):
                    if not all(c_ident(w) or w == '*' for w in t[stop:at]):
                        break
                    if other != tok:
                        functions[other].append((parameters, words | {other}))
                    at = start
                heads = []
                k = pair[m] + 1
                continue
            if typed and m < n and t[m] in (';', ','):
                prototypes[tok].append(c_parameters(t[k + 2:close]))
                scope.add(tok)
                k = close + 1
                continue
            if typed:
                heads.append((k, close + 1, tok, c_parameters(t[k + 2:close])))
        if c_ident(tok):
            scope.add(tok)
        depth = max(depth + {'{': 1, '}': -1}.get(tok, 0), 0)
        k += 1
    identifiers = {w for w in C_TOKEN.findall(stripped) if c_ident(w)}
    return CSource(identifiers, dict(functions), dict(prototypes), scope)


class Original:
    """Identifier tables of the pinned original sources."""

    def __init__(self, reference):
        self.reference = reference
        self.sources, self.fortran, self.fortran_names = {}, {}, {}
        files = sorted(p for p in (reference / 'source').rglob('*') if p.is_file())
        self.stems = {p.stem for p in files if p.suffix.lower() in ('.c', '.h', '.f', '.f90', '.cpp')}
        self.headers = [p for p in files if p.suffix == '.h']
        self.header_identifiers, self.header_globals = set(), set()
        self.declarations = collections.defaultdict(list)
        self.defined = set()
        self.macro_values = collections.defaultdict(set)
        for path in files:
            if path.suffix.lower() in ('.f90', '.h'):
                for name, value in FORTRAN_DEFINE.findall(path.read_text(errors='replace')):
                    self.macro_values[name].add(value)
        for path in files:
            if path.suffix in ('.c', '.h'):
                parsed = self.source(path.relative_to(reference).as_posix())
                for name, definitions in parsed.functions.items():
                    self.declarations[name] += [params for params, _ in definitions]
                    self.defined.add(name)
                for name, params in parsed.prototypes.items():
                    self.declarations[name] += params
                if path.suffix == '.h':
                    self.header_identifiers |= parsed.identifiers
                    self.header_globals |= parsed.globals

    def procedures(self, relative):
        folder = (self.reference / relative).parent
        if folder not in self.fortran:
            names = collections.defaultdict(set)
            self.fortran[folder] = fortran_procedures(folder, names)
            self.fortran_names[folder] = names
        return self.fortran[folder]

    def source(self, relative):
        if relative not in self.sources:
            text = (self.reference / relative).read_text(errors='replace')
            if relative.lower().endswith(('.f90', '.f')):
                stripped = strip_fortran(text)
                words = set(re.findall(r'\b[A-Za-z_]\w*', stripped))
                for chain in FORTRAN_CHAIN.findall(stripped):
                    options = [sorted(self.macro_values.get(p, {p})) for p in FORTRAN_JOIN.split(chain)]
                    if '#' in chain:   # a directive selects pieces: any middle piece may be absent
                        options = [options[0]] + [o + [''] for o in options[1:-1]] + [options[-1]]
                    if math.prod(map(len, options)) <= 512:
                        words |= {''.join(combo) for combo in itertools.product(*options)}
                self.sources[relative] = CSource(words, {}, {}, set())
            else:
                self.sources[relative] = c_parse(text)
        return self.sources[relative]


# Rust -----------------------------------------------------------------------

def rust_tokens(text, literals=False):
    """The tokens of Rust text without its comments, an attribute folded into one. A literal is '0', or the text
    that the source has when `literals` is set."""
    out, pos, n = [], 0, len(text)
    while pos < n:
        m = TOKEN.match(text, pos)
        if m is None:
            pos += 1
            continue
        if m.group('block') is not None:
            depth, pos = 1, m.end()
            while depth:
                edge = BLOCK_EDGE.search(text, pos)
                if edge is None:
                    pos = n
                    break
                depth += 1 if edge.group() == '/*' else -1
                pos = edge.end()
            continue
        if m.group('raw') is not None:
            end = text.find('"' + m.group('hashes'), m.end())
            pos = n if end < 0 else end + 1 + len(m.group('hashes'))
            out.append(text[m.start():pos] if literals else '0')
            continue
        pos = m.end()
        if m.group('lit') is not None:
            out.append(m[0] if literals else '0')
        elif m.group('tok') is not None:
            out.append(m.group('tok'))
    # Fold attributes into one token so that test markers stay visible.
    folded, i = [], 0
    while i < len(out):
        start = i + 1 + (i + 1 < len(out) and out[i + 1] == '!')
        if out[i] == '#' and start < len(out) and out[start] == '[':
            depth, k = 0, start
            while k < len(out):
                depth += {'[': 1, ']': -1}.get(out[k], 0)
                if depth == 0:
                    break
                k += 1
            folded.append('#[' + ' '.join(out[start + 1:k]) + ']')
            i = k + 1
            continue
        folded.append(out[i])
        i += 1
    return folded


# The macro audit supports the fragments recognized by RustScan.fragment_end and
# `$(...)` repetitions, including `$($x:tt)*`. Unsupported expansions raise NotInstantiated.
# Fragments and repetitions retain their source ranges even when documentation comments
# have no separate token. Each attribute is a single token with an opaque body.
MACRO_DEPTH = 128      # rustc's default recursion_limit
REPEAT = ('*', '+', '?')
TYPE_END = {',', ';', '=>', '=', ':', '|', '{', 'as', 'where'}
FRAGMENT_END = {'expr': {',', ';', '=>'}, 'ty': TYPE_END, 'path': TYPE_END}    # what ends one, outside brackets
BEFORE_ARRAY = {'&', '&&', 'mut', 'const', '->'}       # or a lifetime: what a type can have before a `[` of its own
STD_MACROS = set('''addr_of addr_of_mut asm assert assert_eq assert_ne cfg column compile_error concat dbg
debug_assert debug_assert_eq debug_assert_ne env eprint eprintln file format format_args global_asm include
include_bytes include_str is_x86_feature_detected line matches module_path naked_asm offset_of option_env panic
print println stringify thread_local todo unimplemented unreachable vec write writeln'''.split())


class NotInstantiated(Exception):
    """Why the audit cannot read a macro invocation as the tokens it becomes."""


class Written(str):
    """A token that an expansion takes from a macro of another file, `path`."""

    def __new__(cls, token, path):
        self = super().__new__(cls, token)
        self.path = path
        return self


@dataclasses.dataclass(frozen=True)
class Fragment:
    name: str
    kind: str              # None in a transcriber


@dataclasses.dataclass(frozen=True)
class Repetition:
    items: list
    separator: str         # None without one
    operator: str


@dataclasses.dataclass(frozen=True)
class Macro:
    """One macro_rules! definition."""
    text: object           # the RustScan of the file that holds it
    start: int
    scope: int             # end of the block that holds it, and of its textual scope
    rules: list            # token ranges of each (matcher, transcriber)


def fragment_names(items):
    for item in items:
        if isinstance(item, Fragment):
            yield item.name
        elif isinstance(item, Repetition):
            yield from fragment_names(item.items)


def runs_on(items, follower):
    """Whether the items of a matcher can end with an expr, ty or path that the token behind them does not end."""
    for item in reversed(items):
        if not isinstance(item, Repetition):
            return getattr(item, 'kind', None) in FRAGMENT_END and follower not in FRAGMENT_END[item.kind]
        if runs_on(item.items, follower):
            return True
    return False


def is_run(item):
    """Whether a repetition is `$($x:tt)*`, or can be its `$($x)*` in a transcriber: all to the end of a bracket."""
    return (len(item.items) == 1 and getattr(item.items[0], 'kind', '') in ('tt', None)
            and item.separator is None and item.operator != '?')


def tells_rules_apart(items):
    """Whether RustScan.readings has one for these items of a matcher whenever rustc has.

    Only then is a rule without a reading not the one that rustc chooses. It holds for the forms with which
    the port tells its rules apart. An attribute or a doc comment, which rust_tokens folds or drops, and a
    type that a `>>` can end can fail here alone, and a literal has no value here.
    """
    for item in items:
        if isinstance(item, Repetition):
            same = is_run(item) and item.operator == '*' or tells_rules_apart(item.items)
        elif isinstance(item, Fragment):
            same = item.kind in ('ident', 'block', 'expr')
        else:
            same = item != '0' and item[0] != '#'
        if not same:
            return False
    return True


@dataclasses.dataclass(frozen=True)
class Ctx:
    fn: str = None            # innermost enclosing Rust function
    aux: bool = False         # inside a declared auxiliary item or file
    test: bool = False
    extern: bool = False
    owner: str = None         # extern function owning prototype parameters
    impl_trait: str = None
    impl_direct: bool = False


class RustScan:
    """Collect the names a Rust file introduces, with their syntactic context."""

    def __init__(self, text, declared, ctx, original_receivers=(), path=None, shared=None, *, literals=False):
        """path names the file; shared has the macros of the other files, by name (shared_macros).

        Without a ctx only the constants, imports and macros are read. A reader of a Rust data table can
        keep literal spellings. The audit uses the default placeholder for every literal.
        """
        self.t = rust_tokens(text, literals=literals)
        self.pair = bracket_pairs(self.t)
        self.declared, self.path, self.shared = declared, path, shared or {}
        self.original_receivers = set(original_receivers)
        # Rows (name, kind, ctx, params). params is the
        # parameter names of a fn by position, and for a macro_call why it is not instantiated.
        self.defs, self.warnings, self.imports = [], 0, set()
        self.bodies = {}                            # row number of a fn or macro -> the file that holds its body
        self.dropped = set()                        # row numbers of what only the arguments of a macro have
        self.constants = {path: self.pattern_constants()}     # of each file whose tokens are here
        self.macros = self.macro_definitions()
        self.defining = False                       # inside a macro_rules! definition
        self.outer, self.site, self.depth = None, None, 0   # an expansion: the scan and token that invoke it
        if ctx is not None:
            self.scan(0, len(self.t), ctx)

    def skip(self, k):
        return self.pair[k] + 1 if self.t[k] in OPEN and self.pair[k] is not None else k + 1

    def file_of(self, k):
        """The file that token k is written in."""
        return getattr(self.t[k], 'path', self.path)

    def define(self, name, kind, ctx, params=None, body=None):
        if name != '_':
            if body is not None:
                self.bodies[len(self.defs)] = body
            self.defs.append((name, kind, ctx, params))

    def split_top(self, i, j, angle=True, *, separators=(',', '||')):
        """Ranges outside nested brackets. In parameter lists `||` can end one closure and begin another."""
        t, out, a, depth, k = self.t, [], i, 0, i
        while k < j:
            tok = t[k]
            if tok in OPEN and self.pair[k] is not None and self.pair[k] < j:
                k = self.pair[k] + 1
                continue
            if angle:
                depth = max(depth + {'<': 1, '>': -1, '>>': -2}.get(tok, 0), 0)
            if tok in separators and depth == 0:
                out.append((a, k))
                a = k + 1
            k += 1
        if a < j:
            out.append((a, j))
        return out

    def angle_close(self, i, j):
        depth, k = 0, i
        while k < j:
            tok = self.t[k]
            if tok in OPEN and self.pair[k] is not None:
                k = self.pair[k] + 1
                continue
            if tok in (';', '{'):
                return k - 1
            depth += {'<': 1, '<<': 2, '>': -1, '>>': -2}.get(tok, 0)
            if depth <= 0:
                return k
            k += 1
        return j - 1

    def skip_attrs(self, a, b):
        while a < b and self.t[a].startswith('#['):
            a += 1
        return a

    def skip_visibility(self, a, b):
        if a < b and self.t[a] == 'pub':
            a += 1
            if a < b and self.t[a] == '(':
                a = self.skip(a)
        return a

    def top(self, a, b, token):
        k = a
        while k < b:
            if self.t[k] == token:
                return k
            k = self.skip(k)
        return None

    def opens_closure(self, i):
        """Whether the `|` at token i opens closure parameters: after an operand it is an operator."""
        return not (is_name(self.t[i - 1]) or self.t[i - 1] in OPERAND_END)

    def pattern_constants(self):
        t, names, n = self.t, {'None'}, len(self.t)
        for i, tok in enumerate(t[:-1]):
            if tok == 'const' and (i == 0 or t[i - 1] != '*') and is_name(t[i + 1]):
                names.add(t[i + 1])
            elif tok == 'enum' and is_name(t[i + 1]):
                k = i + 2
                while k < n and t[k] != '{' and t[k] != ';':
                    k += 1
                if k < n and t[k] == '{' and self.pair[k] is not None:
                    for a, b in self.declaration_parts(k + 1, self.pair[k]):
                        if is_name(t[a]):
                            names.add(t[a])
            elif tok == 'use':
                k = i + 1
                while k + 1 < n and t[k] != ';':
                    if is_name(t[k]) and t[k + 1] in (',', ';', '}'):
                        names.add(t[k])
                        self.imports.add(bare(t[k]))
                    k += 1
        return names

    # Macros: definitions, and an invocation as the tokens it becomes.
    def rules(self, opening):
        """Token ranges of the rules `(matcher) => {transcriber};` in the bracket at `opening`."""
        t, found, k, end = self.t, [], opening + 1, self.pair[opening]
        while k < end:
            matcher, k = k, self.skip(k)
            if k + 1 < end and t[k] == '=>' and t[k + 1] in OPEN and self.pair[k + 1]:
                found.append(((matcher + 1, k - 1), (k + 2, self.pair[k + 1])))
                k = self.pair[k + 1] + 1
            while k < end and t[k] == ';':
                k += 1
        return found

    def macro_definitions(self):
        """Name -> the Macros of this text, in order."""
        t, found = self.t, collections.defaultdict(list)
        at = [i for i, tok in enumerate(t) if tok == 'macro_rules'] if 'macro_rules' in t else ()
        for i in at:
            if i + 3 < len(t) and t[i + 1] == '!' and t[i + 3] in OPEN and self.pair[i + 3] is not None:
                scope = next((self.pair[k] for k in range(i - 1, -1, -1)
                              if t[k] == '{' and self.pair[k] is not None and self.pair[k] > i), len(t))
                found[bare(t[i + 2])].append(Macro(self, i, scope, self.rules(i + 3)))
        return found

    def macro_items(self, i, j, values=None, inner=0):
        """The tokens [i, j) of a rule as plain tokens, Fragments and Repetitions.

        For a transcriber, values has the fragment names of its matcher. Another `$x` in it belongs
        to a macro that the transcriber defines (its rules end at token `inner`) and stays as it is.
        """
        t, items = self.t, []
        while i < j:
            word = t[i + 1] if i + 1 < j else ''
            if t[i] == 'macro_rules' and word == '!' and i + 3 < j and self.pair[i + 3] is not None:
                inner = self.pair[i + 3]
            if t[i] != '$':
                items.append(t[i])
                i += 1
            elif word == '(' and self.pair[i + 1] is not None:
                k, separator = self.pair[i + 1] + 1, None
                if k < j and t[k] not in REPEAT:
                    separator, k = t[k], k + 1
                if k >= j or t[k] not in REPEAT:
                    raise NotInstantiated('unread repetition')
                part = self.macro_items(i + 2, self.pair[i + 1], values, inner)
                items.append(Repetition(part, separator, t[k]))
                # rustc refuses a matcher that has no such token behind a fragment, but does not look at the next round.
                if (values is None and separator is None and t[k] != '?'
                        and runs_on(part, next((item for item in part[:1] if isinstance(item, str)), None))):
                    raise NotInstantiated('expr, ty or path at the end of a repetition without a separator')
                i = k + 1
            elif word == 'crate':
                items.append(word)
                i += 2
            elif values is None and i + 3 < j and t[i + 2] == ':':
                items.append(Fragment(word, t[i + 3]))
                i += 4
            elif values is not None and (word in values or i < inner):
                items += [Fragment(word, None)] if word in values else [t[i], word]
                i += 2
            else:
                raise NotInstantiated(f'unread form ${word}')
        return items

    def macro_named(self, name, i):
        """The Macro that `name!` at token i means; None for one of the standard library.

        One of this file is found by its textual scope, one of another file or behind a path by its
        name alone. The scope, or the audited files together, must have one definition: conditions
        are not evaluated. item_use reports the name of a macro that a `use` gives to something else.
        """
        scan = None if i and self.t[i - 1] == '::' else self
        while scan is not None:          # an expansion also sees what its invocation sees
            here = [m for m in scan.macros.get(name, ()) if m.start < i < m.scope]
            if len(here) > 1 and here[-2].scope == here[-1].scope:
                raise NotInstantiated('defined twice in one scope')
            if here:
                return here[-1]
            scan, i = scan.outer, scan.site
        others = self.shared.get(name, ())
        if len(others) > 1:
            raise NotInstantiated('defined in ' + ', '.join(sorted({m.text.path for m in others})))
        if not others and name not in STD_MACROS:
            raise NotInstantiated('no definition in the audited files')
        return others[0] if others else None

    def fragment_end(self, kind, k, j):
        """End of the `$x:kind` that starts at token k, or k if none does."""
        t = self.t
        if k >= j or t[k] in (')', ']', '}'):
            return k
        if kind == 'block':
            return self.skip(k) if t[k] == '{' else k
        if kind == 'ident':
            return k + ((is_name(t[k]) or t[k] in KEYWORDS) and t[k] != '_')
        if kind == 'literal':
            e = k + (t[k] == '-')
            return e + 1 if e < j and t[e] in ('0', 'true', 'false') else k
        if kind not in FRAGMENT_END:
            raise NotInstantiated(f'unread fragment kind {kind}')
        e, angles = k, 0
        while e < j and t[e] not in (')', ']', '}') and (angles or t[e] not in FRAGMENT_END[kind]):
            if kind != 'expr':
                if (t[e] == '>>' and angles == 1) or (t[e][-1] == '=' and t[e] != '='):
                    raise NotInstantiated('a type that ends inside a token')      # rustc cuts it: `T<U>= 1`
                angles += {'<': 1, '<<': 2, '>': -1, '>>': -2}.get(t[e], 0)
                if angles < 0 or (t[e] == '[' and not angles and e > k
                                  and t[e - 1] not in BEFORE_ARRAY and t[e - 1][0] != "'"):
                    break          # the `>` or `[` belongs to the matcher
                e += t[e] == '!' and k < e < j - 1 and is_name(t[e - 1])       # a macro: its bracket is the type's
            elif t[e] in ('<', '<<') and t[e - 1] == '::':
                start, e = e, self.angle_close(e, j)
                if t[e] not in ('>', '>>') or any(self.top(start, e, token) for token in ('>=', '>>=')):
                    raise NotInstantiated('a type that ends inside a token')
            elif t[e] in ('<', '<<'):
                comma = self.top(e, j, ',')
                if comma and any(self.top(comma, j, close) for close in ('>', '>>', '>=', '>>=')):
                    raise NotInstantiated('a < that can compare or open a type')
            elif t[e] == '|' and (e == k or self.opens_closure(e)):
                e = self.top(e + 1, j, '|') or e      # closure parameters
            elif t[e] == '|' and t[e - 1] in ('>', '>>') and self.top(e, self.top(e + 1, j, '|') or e, ','):
                raise NotInstantiated('a | that can open a closure')
            e = self.skip(e)
        return e

    def readings(self, items, k, j):
        """Every way to read the tokens from k on as the items of a matcher: (end, found).

        found has the token range of each fragment, in a list with one entry for each repetition
        when it is repeated. A run has one range object.
        """
        if not items:
            yield k, {}
            return
        for end, first in self.item_readings(items[0], k, j):
            for last, found in self.readings(items[1:], end, j):
                yield last, {**first, **found}

    def item_readings(self, item, k, j):
        if isinstance(item, Fragment):
            end = self.fragment_end(item.kind, k, j)
            if end > k:
                yield end, {item.name: (k, end)}
        elif not isinstance(item, Repetition):
            if k < j and self.t[k] == item:
                yield k + 1, {}
        elif is_run(item):
            end = k
            while end < j and self.t[end] not in (')', ']', '}'):
                end = self.skip(end)
            if end > k or item.operator == '*':
                yield end, {item.items[0].name: range(k, end)}
        else:
            names, some = list(fragment_names(item.items)), [(k, [])]
            while some:
                end, rows = some.pop()
                if rows or item.operator != '+':
                    yield end, {name: [row[name] for row in rows] for name in names}
                if rows and item.operator == '?':
                    continue
                start = end + bool(rows and item.separator)
                if start == end or end < j and self.t[end] == item.separator:
                    some += [(last, [*rows, row]) for last, row in self.readings(item.items, start, j)
                             if last > end or item.separator]

    def transcribe(self, items, found, path, out):
        """Append the tokens that the items of a transcriber make. path: the macro's file if it is another one."""
        for item in items:
            if isinstance(item, Fragment):
                if not isinstance(found[item.name], tuple):
                    raise NotInstantiated(f'${item.name} outside its repetition')
                out += self.t[slice(*found[item.name])]
            elif isinstance(item, Repetition) and is_run(item) and isinstance(found[item.items[0].name], range):
                out += [self.t[k] for k in found[item.items[0].name]]
            elif isinstance(item, Repetition):
                rows = {name: found[name] for name in fragment_names(item.items) if isinstance(found[name], list)}
                if len({len(row) for row in rows.values()}) != 1:
                    raise NotInstantiated('unread repetition')
                for r in range(len(next(iter(rows.values())))):
                    if r and item.separator is not None:
                        out.append(item.separator)
                    self.transcribe(item.items, {**found, **{name: row[r] for name, row in rows.items()}}, path, out)
            else:
                out.append(item if path is None else Written(item, path))

    def expand(self, macro, k, j):
        """The tokens that the macro makes of the arguments [k, j).

        One of the readings of all rules is rustc's, but readings() has others that rustc refuses:
        there must be one in all.
        """
        if self.depth >= MACRO_DEPTH:
            raise NotInstantiated(f'nested more than {MACRO_DEPTH} times')
        text, chosen, out = macro.text, [], []
        for matcher, transcriber in macro.rules:
            items = text.macro_items(*matcher)
            if len(macro.rules) > 1 and not tells_rules_apart(items):
                raise NotInstantiated('several rules with more than names, signs, ident, block, expr and $(...)')
            whole = ((transcriber, found) for end, found in self.readings(items, k, j) if end == j)
            chosen += itertools.islice(whole, 2)      # of the many that nested repetitions can have
        if len(chosen) != 1:
            raise NotInstantiated('more than one way to match' if chosen else 'no rule matches')
        transcriber, found = chosen[0]
        self.transcribe(text.macro_items(*transcriber, found), found,
                        None if text.path == self.path else text.path, out)
        return out

    def invocation(self, i, ctx):
        """Scan `name!(...)` at token i as the tokens that it becomes; return the next index.

        None leaves the arguments to the caller, which scans them as they stand: those of a
        standard macro, and those of an invocation reported because it cannot be read.
        """
        name, end, first = self.t[i], self.pair[i + 2], len(self.defs)
        if end is None:
            return None
        try:
            macro = self.macro_named(bare(name), i)
            if macro is None:
                return None
            tokens = self.expand(macro, i + 3, end)
        except NotInstantiated as reason:
            self.define(name, 'macro_call', ctx, str(reason))
            return None
        made = copy.copy(self)
        made.outer, made.site, made.depth = self, i, self.depth + 1
        made.t = ['{', *tokens, '}']
        made.pair = bracket_pairs(made.t)
        made.constants = {**self.constants, **macro.text.constants}
        made.macros = made.macro_definitions()
        made.scan(1, len(made.t) - 1, ctx)
        self.warnings = made.warnings
        if self.outer is None:
            # The arguments are also read where the file writes them: a rule can drop one (the block of another
            # case). A row that the expansion has too is not repeated; any other is not defined by the program.
            key = lambda row: (*row[:3], getattr(row[0], 'path', None), str(row[3]))
            read = {key(row) for row in self.defs[first:]}
            here = copy.copy(self)
            here.defs, here.bodies, here.dropped = [], {}, set()
            here.scan(i + 3, end, ctx)
            first = len(self.defs)
            self.defs += [row for row in here.defs if key(row) not in read]
            self.dropped.update(range(first, len(self.defs)))
        return end + 1

    def bindings(self, i, j, ctx, refutable=False):
        """Names bound by the pattern tokens [i, j).

        Only a refutable pattern (match arm, `if let`, `while let`) can name a
        constant; an irrefutable one binds every bare name. A macro there is
        reported: names that only its body has are not seen.
        """
        t, found, stack = self.t, [], []
        for k in range(i, j):
            tok = t[k]
            if tok in OPEN:
                stack.append(tok == '{' and k > i and is_name(t[k - 1]))
            elif tok in (')', ']', '}'):
                if stack:
                    stack.pop()
            elif is_name(tok) and tok not in PATTERN_WORDS:
                nxt = t[k + 1] if k + 1 < j else None
                prv = t[k - 1] if k > i else None
                if nxt == '!' and not self.defining:
                    self.define(tok, 'macro_call', ctx, 'in a pattern')
                if (nxt in ('(', '{', '::', '!') or prv in ('::', '$')
                        or (refutable and tok in self.constants[self.file_of(k)])):
                    continue
                if nxt == ':' and stack and stack[-1]:
                    continue      # field name inside a struct pattern
                found.append(tok)
        return found

    def params(self, i, j, ctx, kind):
        t, names = self.t, []
        for a, b in self.declaration_parts(i, j):
            if t[a] == '...':
                continue
            colon = self.top(a, b, ':')
            if t[a:b] == ['self'] and ctx.fn in self.original_receivers:
                # Rust's receiver preserves a C parameter literally named self.
                # Other Rust method receivers keep the existing audit treatment.
                self.define('self', kind, ctx)
                names.append('self')
                continue
            if colon is None or 'self' in t[a:colon]:
                continue
            found = self.bindings(a, colon, ctx)
            for name in found:
                self.define(name, kind, ctx)
            names.append(found[0] if len(found) == 1 else '(' + ','.join(found) + ')' if found else None)
        return names

    def declaration_parts(self, i, j):
        """Split a declaration list, preserving nested groups and dropping leading attributes."""
        for a, b in self.split_top(i, j):
            a = self.skip_attrs(a, b)
            if a < b:
                yield a, b

    def after_generics(self, k, j, ctx):
        if k >= j or self.t[k] != '<':
            return k
        end = self.angle_close(k, j)
        self.generics(k + 1, end, ctx)
        return end + 1

    def generics(self, i, j, ctx):
        t = self.t
        for a, b in self.declaration_parts(i, j):
            if t[a].startswith("'"):
                self.define(t[a][1:], 'lifetime', ctx)
            elif t[a] == 'const' and a + 1 < b:
                self.define(t[a + 1], 'generic', ctx)
            elif is_name(t[a]):
                self.define(t[a], 'generic', ctx)

    def fields(self, i, j, ctx):
        t = self.t
        for a, b in self.declaration_parts(i, j):
            a = self.skip_visibility(a, b)
            if a + 1 < b and is_name(t[a]) and t[a + 1] == ':':
                self.define(t[a], 'field', ctx)

    def scan(self, i, j, ctx):
        t, test = self.t, False
        while i < j:
            tok = t[i]
            if tok.startswith('#['):
                test = test or bool(TEST_ATTR.match(tok))
                i += 1
                continue
            handler = ITEMS.get(tok)
            if handler is not None:
                nxt = handler(self, i, j, dataclasses.replace(ctx, test=True) if test else ctx)
                if nxt is not None:
                    test, i = False, nxt
                    continue
            if tok in (';', '}'):
                test = False
            elif tok == '|' and i and (t[i - 1] in OPERAND_END_OR_NOT or self.opens_closure(i)):
                e, both = self.top(i + 1, j, '|') or j, t[i - 1] in OPERAND_END_OR_NOT
                if both:
                    # Behind a statement it opens a closure, and behind a value it is an operator. Unless it can only
                    # be an operator, the tokens up to the next `|`, and that one, are read as both.
                    if e == j or self.top(i + 1, e, ';') is not None:
                        i += 1
                        continue
                    self.scan(i + 1, e, ctx)
                for a, b in self.split_top(i + 1, e):
                    for name in self.bindings(a, self.top(a, b, ':') or b, ctx):
                        self.define(name, 'local', ctx)
                i = e if both and self.opens_closure(e) else e + 1
                continue
            elif (tok.startswith("'") and i + 2 < j and t[i + 1] == ':'
                  and t[i + 2] in ('loop', 'while', 'for', '{', 'unsafe')):
                self.define(tok[1:], 'label', ctx)
            elif tok == '=>':
                self.warnings += not self.defining     # there it can be the syntax of an invoked macro
            elif i + 2 < j and t[i + 1] == '!' and t[i + 2] in OPEN and is_name(tok) and not self.defining:
                nxt = self.invocation(i, dataclasses.replace(ctx, test=True) if test else ctx)
                if nxt is not None:
                    test, i = False, nxt
                    continue
            i += 1

    # Item and binding forms; each returns the next index, or None when the
    # keyword does not start that form here.
    def item_fn(self, i, j, ctx):
        t = self.t
        if i + 2 < j and t[i + 1] == '$' and is_name(t[i + 2]):
            name, k = None, i + 3       # `fn $name` in a macro_rules! definition: the invocation names it
        elif i + 1 < j and is_name(t[i + 1]):
            name, k = t[i + 1], i + 2
        else:
            return None
        inner = dataclasses.replace(ctx, fn=name, aux=ctx.aux or bool(name and self.declared(name)),
                                    extern=False, owner=None, impl_trait=None, impl_direct=False)
        k = self.after_generics(k, j, inner)
        if k >= j or t[k] != '(' or self.pair[k] is None:
            return None
        p = self.pair[k]
        if ctx.extern:
            params = self.params(k + 1, p, dataclasses.replace(ctx, owner=name), 'prototype_param')
        else:
            params = self.params(k + 1, p, inner, 'param')
        k = p + 1
        while k < j and t[k] not in ('{', ';'):
            k = self.skip(k)
        body = k < j and t[k] == '{' and self.pair[k] is not None
        if name is not None:
            self.define(name, 'extern_fn' if ctx.extern else 'fn', ctx, params, self.file_of(k) if body else None)
        if not body:
            return k + 1
        self.scan(k + 1, self.pair[k], inner)
        return self.pair[k] + 1

    def item_composite(self, i, j, ctx):
        """Resolve a named type and its generic parameters before examining the body."""
        t, k = self.t, i + 2
        field_type = t[i] in ('struct', 'union')
        if i + 1 >= j or not is_name(t[i + 1]) or (field_type and k >= j):
            return None
        if t[i] == 'union' and t[k] not in ('{', '<'):
            return None
        name = t[i + 1]
        self.define(name, 'type', ctx)
        inner = dataclasses.replace(ctx, aux=ctx.aux or self.declared(name))
        k = self.after_generics(k, j, inner)
        stops = ('{', '(', ';') if field_type else ('{',)
        while k < j and t[k] not in stops:
            k += 1
        if k >= j or self.pair[k] is None or t[k] == ';':
            return k
        end = self.pair[k]
        if t[k] == '(':
            return end + 1
        if field_type:
            self.fields(k + 1, end, inner)
        elif t[i] == 'trait':
            self.scan(k + 1, end, inner)
        else:
            self.variants(k + 1, end, inner)
        return end + 1

    def variants(self, i, j, inner):
        t = self.t
        for a, b in self.declaration_parts(i, j):
            if is_name(t[a]):
                self.define(t[a], 'variant', inner)
                if a + 1 < b and t[a + 1] == '{' and self.pair[a + 1] is not None:
                    self.fields(a + 2, self.pair[a + 1], inner)

    def path_name(self, a, b):
        """Last name of the type path in [a, b) outside generic arguments."""
        name, depth = None, 0
        for tok in self.t[a:b]:
            if tok == 'where':
                break
            depth = max(depth + {'<': 1, '>': -1, '>>': -2}.get(tok, 0), 0)
            if depth == 0 and is_name(tok) and tok not in ('dyn', 'mut'):
                name = tok
        return name

    def item_impl(self, i, j, ctx):
        t, k = self.t, i + 1
        k = self.after_generics(k, j, ctx)
        h = k
        while k < j and t[k] != '{':
            k = self.skip(k) if t[k] in ('(', '[') else k + 1
        if k >= j or self.pair[k] is None:
            return None
        split, depth = None, 0
        for idx in range(h, k):
            depth = max(depth + {'<': 1, '>': -1, '>>': -2}.get(t[idx], 0), 0)
            if t[idx] == 'for' and depth == 0 and t[idx + 1] != '<':
                split = idx
                break
        trait = self.path_name(h, split) if split is not None else None
        target = self.path_name(split + 1 if split is not None else h, k)
        inner = dataclasses.replace(ctx, impl_trait=trait, impl_direct=True,
                                    aux=ctx.aux or bool(target and self.declared(target)))
        self.scan(k + 1, self.pair[k], inner)
        return self.pair[k] + 1

    def item_mod(self, i, j, ctx):
        t = self.t
        if i + 2 >= j or not is_name(t[i + 1]):
            return None
        self.define(t[i + 1], 'module', ctx)
        if t[i + 2] == '{' and self.pair[i + 2] is not None:
            inner = dataclasses.replace(ctx, aux=ctx.aux or self.declared(t[i + 1]))
            self.scan(i + 3, self.pair[i + 2], inner)
            return self.pair[i + 2] + 1
        return i + 3

    def item_const(self, i, j, ctx):
        t = self.t
        if i + 1 >= j or (i and t[i - 1] == '*'):
            return None
        k = i + 1 + (t[i] == 'static' and t[i + 1] == 'mut')
        if k >= j or not (is_name(t[k]) or t[k] == '_') or t[k] in ('fn', 'unsafe', 'extern', 'async'):
            return None
        self.define(t[k], 'extern_static' if ctx.extern else 'const', ctx)
        return k + 1

    def item_type(self, i, j, ctx):
        t = self.t
        if i + 1 >= j or not is_name(t[i + 1]):
            return None
        self.define(t[i + 1], 'extern_type' if ctx.extern else 'type', ctx)
        k = i + 2
        while k < j and t[k] != ';':
            k = self.skip(k)
        return k + 1

    def item_macro(self, i, j, ctx):
        t = self.t
        if i + 3 >= j or t[i + 1] != '!' or not is_name(t[i + 2]) or t[i + 3] not in OPEN:
            return None
        self.define(t[i + 2], 'macro', ctx, body=self.file_of(i))
        end = self.pair[i + 3]
        if end is None:
            return i + 4
        # The transcribers are audited here too, with the names around the definition: a macro
        # that nothing invokes has no other check.
        outer, self.defining = self.defining, True
        for _, transcriber in self.rules(i + 3):
            self.scan(*transcriber, ctx)
        self.defining = outer
        return end + 1

    def item_use(self, i, j, ctx):
        t, k = self.t, i + 1
        while k < j and t[k] != ';':
            if t[k] == 'as' and k + 1 < j and is_name(t[k + 1]):
                self.define(t[k + 1], 'use_alias', ctx)
                if bare(t[k + 1]) in self.macros or bare(t[k + 1]) in self.shared:
                    self.define(t[k + 1], 'macro_call', ctx, 'a use gives this name to something else')
            k += 1
        return k + 1

    def item_extern(self, i, j, ctx):
        t, k = self.t, i + 1
        if k < j and t[k] == 'crate':
            return self.item_use(i, j, ctx)
        if k < j and t[k] == '0':
            k += 1
        if k < j and t[k] == '{' and self.pair[k] is not None:
            self.scan(k + 1, self.pair[k], dataclasses.replace(ctx, extern=True))
            return self.pair[k] + 1
        return None

    def item_let(self, i, j, ctx):
        t, k = self.t, i + 1
        while k < j and t[k] not in ('=', ':', ';'):
            k = self.skip(k)
        for name in self.bindings(i + 1, k, ctx, refutable=i > 0 and t[i - 1] in ('if', 'while', '&&')):
            self.define(name, 'local', ctx)
        return k

    def item_for(self, i, j, ctx):
        t, k = self.t, i + 1
        if k >= j or t[k] == '<':
            return None
        while k < j and t[k] != 'in':
            k = self.skip(k)
        if k >= j:
            return None
        for name in self.bindings(i + 1, k, ctx):
            self.define(name, 'local', ctx)
        return k + 1

    def item_match(self, i, j, ctx):
        t, k = self.t, i + 1
        while k < j and t[k] != '{':
            k = self.skip(k)
        if k >= j or self.pair[k] is None:
            return None
        self.scan(i + 1, k, ctx)
        end, k = self.pair[k], k + 1
        while k < end:
            k = self.skip_attrs(k, end)
            a = k
            while k < end and t[k] not in ('=>', 'if'):
                k = self.skip(k)
            for name in self.bindings(a, k, ctx, refutable=True):
                self.define(name, 'local', ctx)
            if k < end and t[k] == 'if':
                g = k + 1
                while k < end and t[k] != '=>':
                    k = self.skip(k)
                self.scan(g, k, ctx)
            k += 1
            # A block body (`{`, `'label: {`, `unsafe {`, `loop {`) needs no comma.
            body = k
            if body + 2 < end and t[body].startswith("'") and t[body + 1] == ':':
                self.define(t[body][1:], 'label', ctx)
                body += 2
            if body + 1 < end and t[body] in ('unsafe', 'loop') and t[body + 1] == '{':
                body += 1
            if body < end and t[body] == '{' and self.pair[body] is not None:
                self.scan(body + 1, self.pair[body], ctx)
                k = self.pair[body] + 1
                if k < end and t[k] == ',':
                    k += 1
            else:
                b = k
                while k < end and t[k] != ',':
                    k = self.skip(k)
                self.scan(b, k, ctx)
                k += 1
        return end + 1


ITEMS = {'fn': RustScan.item_fn, 'struct': RustScan.item_composite, 'union': RustScan.item_composite,
         'enum': RustScan.item_composite, 'trait': RustScan.item_composite, 'impl': RustScan.item_impl,
         'mod': RustScan.item_mod, 'const': RustScan.item_const, 'static': RustScan.item_const,
         'type': RustScan.item_type, 'macro_rules': RustScan.item_macro, 'use': RustScan.item_use,
         'extern': RustScan.item_extern, 'let': RustScan.item_let, 'for': RustScan.item_for,
         'match': RustScan.item_match}


# Audit ----------------------------------------------------------------------

class Registry:
    def __init__(self, document):
        self.document = document
        self.files = document.get('auxiliary_files', [])
        self.names = document.get('names', [])
        self.system = set(document.get('system_names', []))

    def auxiliary_file(self, path):
        for entry in self.files:
            if fnmatch.fnmatchcase(path, entry['glob']):
                return entry['reason']
        return None

    def registered(self, name, path):
        path = getattr(name, 'path', path)     # registered for the file that writes it, also in an expansion
        return any(entry['name'] == name and fnmatch.fnmatchcase(path, entry.get('glob', '*'))
                   for entry in self.names)


class Unit:
    """One Rust file and the original vocabulary it is compared with."""

    def __init__(self, path, originals, original, registry):
        self.path, self.originals, self.registry = path, sorted(originals), registry
        self.fortran = bool(originals) and all(o.lower().endswith(('.f90', '.f')) for o in originals)
        self.vocabulary = set(original.header_identifiers)
        self.globals = set(original.header_globals) | set(original.declarations)
        self.functions = collections.defaultdict(list)
        self.function_spellings = collections.defaultdict(set)
        related = set(self.originals)
        if self.fortran:
            # ELPA instantiates its templates by #include across the directory.
            for relative in self.originals:
                folder = (original.reference / relative).parent
                related |= {f.relative_to(original.reference).as_posix() for f in folder.iterdir()
                            if f.suffix.lower() in ('.f90', '.f')}
        for relative in sorted(related):
            self.vocabulary |= original.source(relative).identifiers
        for relative in self.originals:
            if self.fortran:
                procedures, scope = original.procedures(relative)
                self.globals |= scope
                for name, spellings in original.fortran_names[(original.reference / relative).parent].items():
                    self.function_spellings[name] |= spellings
                for name, definitions in procedures.items():
                    self.functions[name] += definitions
                continue
            parsed = original.source(relative)
            self.globals |= parsed.globals
            for name, definitions in parsed.functions.items():
                self.functions[name] += definitions
        self.normal = collections.defaultdict(set)
        for word in self.vocabulary:
            self.normal[normalized(word)].add(word)
        self.function_vocabulary = {}
        self.prototyped = set(self.functions)
        for relative in self.originals:
            self.prototyped |= set(original.source(relative).prototypes)
        stem = Path(path).name.split('.')[0]
        self.stem = stem
        self.binary = (stem in ('main', 'build') or '/bin/' in path or '/examples/' in path)
        self.aux_file = registry.auxiliary_file(path)
        self.declared_file = bool(PORT.fullmatch(stem)) or registry.registered(stem, path)

    def in_vocabulary(self, name):
        return name in self.vocabulary

    def vocabulary_of(self, fn):
        """Identifiers of the original function named fn plus globals; None if there is none."""
        fn = fn.lower() if self.fortran else fn
        if fn not in self.function_vocabulary:
            definitions = self.functions.get(fn)
            words = None
            if definitions:
                words = set(self.globals)
                for _, identifiers in definitions:
                    words |= identifiers
            self.function_vocabulary[fn] = words
        return self.function_vocabulary[fn]

    def declared(self, name):
        return (bool(PORT.fullmatch(bare(name))) or self.registry.registered(bare(name), self.path)
                or (bare(name) == 'main' and self.binary))


def classify(unit, original, name, kind, ctx):
    base = bare(name)
    if unit.aux_file:
        return 'auxiliary_file'
    if ctx.test:
        return 'test_only'
    if kind == 'macro_call':
        return 'macro_not_instantiated'
    if (unit.fortran and kind == 'fn' and base.lower() in unit.function_spellings
            and base not in unit.function_spellings[base.lower()]):
        return 'case_or_separator_changed'
    if kind in ('extern_fn', 'extern_static', 'extern_type', 'prototype_param'):
        if kind == 'extern_fn' and base in original.declarations:
            return 'original'
        if kind in ('extern_static', 'extern_type') and unit.in_vocabulary(base):
            return 'original'
        return 'extern_declaration'
    if kind == 'fn' and base == 'main' and unit.binary:
        return 'rust_required'
    if ctx.impl_direct and ctx.impl_trait and kind in ('fn', 'type', 'const'):
        if kind == 'fn' and base in unit.functions and ctx.impl_trait not in STD_TRAITS:
            return 'original'   # a required Rust trait must not hide an original C function
        return 'rust_required' if ctx.impl_trait in STD_TRAITS else 'trait_member'
    if kind in ('generic', 'lifetime'):
        return 'rust_type_parameter'
    if C2RUST.fullmatch(base):
        return 'c2rust_generated'
    if (ctx.fn and ctx.fn.startswith('_')) or (kind in ('fn', 'type', 'field', 'variant', 'const')
                                               and base.startswith('_')):
        return 'system_or_library_declaration'   # C reserves these names for the implementation
    if kind == 'module':
        if base in original.stems or (unit.fortran and unit.in_vocabulary(base)):
            return 'original'   # a source stem, or a Fortran `module` of the mapped source
        if unit.declared(base):
            return 'port_prefixed' if PORT.fullmatch(base) else 'registered_auxiliary'
        return 'module_not_original'
    words = unit.vocabulary_of(ctx.fn) if ctx.fn else None
    spelled = base
    if (words is not None and spelled in words) or (words is None and unit.in_vocabulary(base)):
        return 'original'
    if PORT.fullmatch(base):
        return 'port_prefixed'
    if unit.registry.registered(base, unit.path):
        return 'registered_auxiliary'
    if normalized(base) in unit.normal and not unit.in_vocabulary(base):
        return 'case_or_separator_changed'
    stem = re.fullmatch(r'(.+)_\d+', base)
    if stem and unit.in_vocabulary(stem[1]):
        return 'renamed_original'
    if words is not None and unit.in_vocabulary(base):
        return 'not_in_original_function'
    if kind in ('type', 'field', 'variant', 'const') and (SYSTEM.fullmatch(base) or base in unit.registry.system):
        return 'system_or_library_declaration'
    if ctx.aux or unit.declared_file:
        return 'inside_declared_auxiliary'
    return 'unregistered_auxiliary'


def check_c_entries(original, rust):
    """Check names and parameter positions of direct C definitions in a single Rust module."""
    from port2rust_pin import core

    functions = c_parse(original).functions
    if not functions or any(len(entries) != 1 for entries in functions.values()):
        raise ValueError('Expected distinct C function definitions')

    def declarations(name, parameters):
        yield dict(id=name, category='function', spelling=name)
        for position, parameter in enumerate(parameters):
            yield dict(id=f'{name}:{position}', category='argument', spelling=bare(parameter))

    required = [row for name, ((parameters, _),) in functions.items() for row in declarations(name, parameters)]
    provided = []
    # Rust accepts the parameter name self only for the receiver of an implementation.
    receivers = {name for name, ((parameters, _),) in functions.items() if 'self' in parameters}
    scan = RustScan(rust, lambda _: False, Ctx(), receivers, 'unit.rs')
    for i, (name, kind, ctx, params) in enumerate(scan.defs):
        name = bare(name)
        if kind != 'fn' or name not in functions or ctx.test or ctx.fn or i not in scan.bodies or i in scan.dropped:
            continue
        if name in receivers or not (ctx.impl_direct or ctx.impl_trait):
            if len(params) != len(functions[name][0][0]) or None in params:
                raise ValueError(f'Unexpected parameter list for {name}')
            provided.extend(declarations(name, params))
    results = core.check_bindings(required, provided, approved=[])
    for row, status in zip(required, results, strict=True):
        if status != 'match':
            raise ValueError(f"Declaration {row['id']} is {status}")
    return dict(functions=len(functions), arguments=len(required) - len(functions))


def parameter_check(unit, original, name, kind, params):
    """Return the original parameter list when the Rust parameters differ, else None."""
    base = bare(name)
    if unit.fortran:
        candidates = [p for p, _ in unit.functions.get(base.lower(), [])]
    elif kind == 'fn':
        candidates = [p for p, _ in unit.functions.get(base, [])] or original.declarations.get(base, [])
    else:
        candidates = original.declarations.get(base, [])
    if not candidates:
        return None
    rust = [None if p is None else bare(p) for p in params]
    # A C parameter named self cannot be spelled in a Rust foreign declaration
    # (self is valid only as a method receiver, and r#self is no identifier);
    # C2Rust's escape self_0, which restore_prototype_parameters keeps, stands
    # for it there. Definitions keep self as a raw-pointer receiver.
    def same(r, o):
        return r == o or (kind == 'extern_fn' and o == 'self' and r == 'self_0')
    if any(len(c) == len(rust) and all(same(r, o) for r, o in zip(rust, c)) for c in candidates):
        return None
    return candidates[0]


class Definition(typing.NamedTuple):
    """What a Rust path provides under one name: a row of the definition table.

    kind is fn, macro, const, type, use_alias or import, and category the class that the audit
    gives the name. body is, for fn and macro, the path that holds the body: another one than the
    row's own when a macro of that path makes the function, and None for a declaration. What only
    the arguments of a macro have, and no expansion, is not provided.
    """
    name: str
    kind: str
    category: str
    body: str


def audit_file(path, data, originals, original, registry, shared=None, definitions=None):
    """Audit one Rust file. shared: see shared_macros; definitions: a list that receives its Definitions."""
    unit = Unit(path, originals, original, registry)
    base = Ctx(aux=unit.declared_file)
    original_receivers = {name for name, definitions in unit.functions.items()
                          if any(params and params[0] == 'self' for params, _ in definitions)}
    scan = RustScan(data.decode(errors='replace'), unit.declared, base, original_receivers, path, shared)
    counted, violations = collections.Counter(), collections.defaultdict(set)
    candidates, mismatches = {}, []
    for index, (name, kind, ctx, params) in enumerate(scan.defs):
        category = classify(unit, original, name, kind, ctx)
        if (definitions is not None and kind in ('fn', 'macro', 'const', 'type', 'use_alias')
                and not ctx.test and index not in scan.dropped):
            definitions.append(Definition(bare(name), kind, category, scan.bodies.get(index)))
        if category == 'not_in_original_function':
            violations[category].add(f'{ctx.fn}.{bare(name)}')
        elif category == 'macro_not_instantiated':
            violations[category].add(f'{bare(name)}!: {params}')
        elif category in VIOLATIONS:
            violations[category].add(bare(name))
            if category == 'case_or_separator_changed':
                candidates[bare(name)] = sorted(unit.normal[normalized(bare(name))])
        else:
            counted[category] += 1
        # Prototypes of library functions follow the library; check those OpenMX owns.
        owned = bare(name) in original.defined or bare(name) in unit.prototyped
        checked = category == 'original' and (
            (kind == 'fn' and (bare(name).lower() in unit.functions if unit.fortran
                               else bare(name) in original.declarations))
            or (kind == 'extern_fn' and owned and not unit.fortran))
        if checked and params is not None:
            expected = parameter_check(unit, original, name, kind, params)
            if expected is not None:
                key = ('extern ' if kind == 'extern_fn' else '') + bare(name)
                violations['parameter_mismatch'].add(key)
                mismatches.append(dict(function=key, rust=params, original=expected))
    if not unit.aux_file and not unit.declared_file and unit.stem not in ('lib', 'mod', 'main', 'build') \
            and unit.stem not in original.stems and not unit.binary:
        violations['module_not_original'].add(f'file:{unit.stem}')
    row = dict(rust_path=path, rust_sha256=hashlib.sha256(data).hexdigest(), original_sources=unit.originals,
               auxiliary_file=unit.aux_file, counted=dict(sorted(counted.items())),
               violations={k: sorted(v) for k, v in sorted(violations.items())})
    if candidates:
        row['rename_candidates'] = dict(sorted(candidates.items()))
    if mismatches:
        row['parameter_mismatches'] = sorted(mismatches, key=lambda m: m['function'])
    if scan.warnings:
        row['unparsed_match_arms'] = scan.warnings
    if definitions is not None:     # a re-export provides the symbol from this path
        definitions += [Definition(name, 'import', None, None) for name in sorted(scan.imports)]
    return row, scan


def shared_macros(contents):
    """Name -> the Macros of the files that a path can name: those at the top level of a file or of a module in it."""
    shared = collections.defaultdict(list)
    for path, data in contents.items():
        if b'macro_rules' in data:
            text = RustScan(data.decode(errors='replace'), None, None, path=path)
            for name, macros in text.macros.items():
                shared[name] += [m for m in macros if m.scope == len(text.t)
                                 or text.t[text.pair[m.scope] - 2] == 'mod']
    return shared
