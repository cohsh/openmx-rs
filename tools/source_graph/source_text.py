"""Positions, edits, tokens and brackets of Rust and C source text, and the inventory of a Clang syntax tree.

The generation tools take line/column positions, edits, block ends and tokens
from here only. The lexical rules are those of the identifier audit; a literal
is the lexeme '0', as in its rust_tokens. The lexer of Rust also reads the
bodies of the original C functions.
"""
from bisect import bisect_right
from functools import lru_cache
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from identifier_audit import BLOCK_EDGE, C_DIRECTIVE, C_TOKEN, OPEN, TOKEN, cpp_active, strip_c

CLOSE = set(OPEN.values())
FUNCTION = r'\b(?:pub )?unsafe (?:extern "C" )?fn '


@lru_cache(maxsize=8)
def line_offsets(text):
    offsets = [0]
    for row in text.splitlines(keepends=True):
        offsets.append(offsets[-1] + len(row))
    return offsets


def position(text, span, end=False):
    """Offset of the begin or the end of a span of the binding parsers or of the typed C tree.

    The parsers' end is exclusive. The C tree's end is where the last lexeme starts.
    """
    side = 'end_' if end else 'begin_' if 'begin_line' in span else ''
    return line_offsets(text)[span[side + 'line'] - 1] + span[side + 'column'] - 1


def place(text, offset):
    """Line and column of an offset, both from 1."""
    offsets = line_offsets(text)
    line = bisect_right(offsets, offset)
    return [line, offset - offsets[line - 1] + 1]


def replacements(text, edits):
    """Apply (begin, end, before, after) edits of a str or bytes text at once.

    Overlapping edits are refused, and so is one replacement given twice.
    Insertions at one offset are made in sorted order.
    """
    edits = sorted(edits)
    assert all(a[1] <= b[0] for a, b in zip(edits, edits[1:])), 'overlapping edits'
    pieces, cursor = [], 0
    for a, b, before, after in edits:
        assert text[a:b] == before, (text[a:b], before)
        pieces.extend((text[cursor:a], after))
        cursor = b
    pieces.append(text[cursor:])
    return text[:0].join(pieces)


def matches(pattern, text, count=1):
    """The matches of a pattern in the text, with ^ and $ at every line; exactly so many are there."""
    found = list(re.finditer(pattern, text, re.M))
    assert len(found) == count, (pattern, len(found), count)
    return found


def replaced(text, before, after, count=1):
    """The text with another wording at each of exactly so many places."""
    assert text.count(before) == count, (before, text.count(before), count)
    return text.replace(before, after)


def substituted(pattern, after, text, count=1):
    """replaced(), for a pattern."""
    matches(pattern, text, count)
    return re.sub(pattern, after, text, flags=re.M)


def tokens(text, start=0):
    """(offset, lexeme) of the text from start on, without white space and comments."""
    at = start
    while at < len(text):
        match = TOKEN.match(text, at)
        if match is None:
            at += 1
        elif match['block']:
            depth, at = 1, match.end()
            while depth:
                edge = BLOCK_EDGE.search(text, at)
                assert edge is not None, 'unterminated comment'
                depth += 1 if edge[0] == '/*' else -1
                at = edge.end()
        elif match['raw']:
            close = '"' + match['hashes']
            end = text.find(close, match.end())
            assert end >= 0, 'unterminated raw string'
            yield at, '0'
            at = end + len(close)
        else:
            if not match['skip']:
                yield at, '0' if match['lit'] else match['tok']
            at = match.end()


def forwarding_parameters(signature):
    """Leave pointer targets mutable without assigning to the parameter itself."""
    return re.sub(r'\bmut (?=\w+\s*:)', '', signature)


def operation_text(body):
    """Ignore scope numbers, formatting and trailing argument commas in a generated operation check."""
    return re.sub(r"'port_c_scope_\d+:|\s+|,(?=\s*\))", '', body)


def scope_ids(text):
    """Only unreferenced definitions can be renumbered, each with one original statement identity."""
    labels = {}
    for at, lexeme in tokens(text):
        if lexeme.startswith("'port_c_scope_"):
            assert re.fullmatch(r"'port_c_scope_\d+", lexeme) and text.startswith(': {', at + len(lexeme)), lexeme
            assert lexeme not in labels, lexeme
            labels[lexeme] = at
    return labels


def align_scope_ids(text, reference):
    """Pair unique C scope definitions in source order, preserving every other character."""
    labels, other = scope_ids(text), scope_ids(reference)
    assert len(labels) == len(other), 'different scope counts'
    mapping = dict(zip(labels, other))
    edits = [(at, at + len(label), label, mapping[label]) for label, at in labels.items()]
    return replacements(text, edits), mapping


def braces(text):
    """Offset of the closing brace of every opening brace of the text."""
    pairs, stack = {}, []
    for at, lexeme in tokens(text):
        if lexeme == '{':
            stack.append(at)
        elif lexeme == '}':
            assert stack, 'unopened brace'
            pairs[stack.pop()] = at
    assert not stack, 'unterminated brace'
    return pairs


def block_end(text, start, *, inside=None):
    """Offset just after the closing bracket. Start at the opening bracket, or within it if inside gives its kind."""
    opening, depth = (text[start], 0) if inside is None else (inside, 1)
    for at, lexeme in tokens(text, start):
        depth += (lexeme == opening) - (lexeme == OPEN[opening])
        if not depth:
            return at + 1
    raise AssertionError('unterminated ' + opening)


def scope_block(text, scope):
    """Begin and end of the one block that the frontend made of the C statement with this identity, with its label."""
    found, = matches(rf"'port_c_scope_{scope}:\s*\{{", text)
    return found.start(), block_end(text, found.end() - 1)


def finish_declaration(text, start):
    """Offset just after the `;` that ends the item or statement at start."""
    closing = []
    for at, lexeme in tokens(text, start):
        if lexeme in OPEN:
            closing.append(OPEN[lexeme])
        elif lexeme in CLOSE:
            assert closing.pop() == lexeme, 'brackets of different kinds'
        elif lexeme == ';' and not closing:
            return at + 1
    raise AssertionError('unterminated declaration')


def function_names(text):
    """Names of the original functions in a generated text, without the inline ones of the system headers (__*)."""
    return [name for name in re.findall(FUNCTION + r'(\w+)\s*\(', text) if not name.startswith('__')]


def function_span(text, name):
    """Begin and end of the one generated Rust function of that name."""
    matches = list(re.finditer(FUNCTION + re.escape(name) + r'\s*\(', text))
    assert len(matches) == 1, (name, len(matches))
    # Parameters and return types have no braces.
    return matches[0].start(), block_end(text, text.index('{', matches[0].end()))


def tokens_pattern(text):
    """Pattern of one generated lexeme sequence, for any white space and trailing comma."""
    pieces = re.findall(r'::|->|\+=|[A-Za-z_]\w*|\d+(?:\.\d+)?(?:f64)?|\S', text)
    return r'\s*'.join(r'(?:,\s*)?\)' if piece == ')' else re.escape(piece) for piece in pieces)


def original_tokens(original, defines=None):
    """C tokens of an original source, without comments and preprocessor lines.

    With defines ({name: value}), only of the branches that these select.
    """
    source = strip_c(original)
    if defines is not None:
        source = cpp_active(source, dict(defines))[0]
    return C_TOKEN.findall(C_DIRECTIVE.sub(' ', source))


def walk(node):
    """A node of a Clang JSON syntax tree and all nodes below it."""
    yield node
    for child in node.get('inner', ()):
        yield from walk(child)


def original_location(node):
    """Where the node is in the original file; for the text of a macro, where the macro is used."""
    place = node.get('loc', {})
    return place.get('expansionLoc', place.get('spellingLoc', place))


def original_function(node):
    """Declarations and references of one function definition; references name them by their place in bindings."""
    bindings = [n for n in walk(node) if n.get('kind') in ('ParmVarDecl', 'VarDecl') and not n.get('isImplicit')]
    ids = {n['id']: i for i, n in enumerate(bindings)}
    references, functions = [], []
    for reference in walk(node):
        if reference.get('kind') != 'DeclRefExpr':
            continue
        declaration = reference['referencedDecl']
        row = dict(name=declaration['name'], declaration=declaration['id'], position=reference.get('range'))
        if declaration.get('kind') in ('ParmVarDecl', 'VarDecl'):
            references.append(dict(row, binding=ids.get(declaration['id'])))
        elif declaration.get('kind') == 'FunctionDecl':
            functions.append(dict(row, type=declaration.get('type')))
    kind = lambda n: ('parameter' if n['kind'] == 'ParmVarDecl' else
                      'local_static' if n.get('storageClass') == 'static' else 'local')
    return dict(name=node['name'], clang_decl_id=node['id'], storage=node.get('storageClass'), type=node.get('type'),
                location=original_location(node),
                parameters=[n['name'] for n in node.get('inner', ()) if n['kind'] == 'ParmVarDecl'],
                bindings=[dict(id=i, name=n['name'], type=n.get('type'), kind=kind(n), clang_decl_id=n['id'],
                               position=n.get('loc')) for i, n in enumerate(bindings)],
                references=references, function_references=functions)


def original_inventory(tree, source):
    """The functions that source defines, and all globals and function declarations of its translation unit."""
    current, definitions, globals_, declarations = None, [], [], []
    for node in tree.get('inner', ()):
        location = original_location(node)
        current = location.get('file') or current
        row = dict(name=node.get('name'), id=node.get('id'), type=node.get('type'), storage=node.get('storageClass'),
                   origin=current, location=location)
        if node.get('kind') == 'VarDecl':
            globals_.append(dict(row, init=node.get('init'), range=node.get('range')))
        elif node.get('kind') == 'FunctionDecl':
            body = any(n.get('kind') == 'CompoundStmt' for n in node.get('inner', ()))
            declarations.append(dict(row, body=body))
            if body and current == str(source):
                definitions.append(original_function(node))
    return dict(functions=definitions, global_declarations=globals_, function_declarations=declarations)
