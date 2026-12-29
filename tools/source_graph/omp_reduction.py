"""Keep the original build's OpenMP reduction rounding in the serial translation.

The original is compiled with -fopenmp. Even with one thread, a
`reduction(+:x)` clause gives its construct a private x that starts at 0 and is
added to the shared x when the construct ends (libgomp: x = x + private). The
serial profile ignores the directive, so x would instead accumulate term by
term: a different floating-point association whenever x is not 0 on entry
(Stress.c accumulates over the neighbours of an atom). The translation copy
therefore wraps the construct's statement, which stays unchanged:

    { T Port_omp_x = x; x = 0;  <statement>  x = Port_omp_x + x; }

on the statement's own lines, so every line keeps its original number. Only
`+` and `-` reductions occur in OpenMX; any other operator fails.
"""
import re

from source_text import replacements, walk
from complex_lowering import Unsupported, main_file, place

PRAGMA = re.compile(rb'(?m)^[ \t]*#[ \t]*pragma[ \t]+omp\b[^\n]*\breduction\b[^\n]*$')
CLAUSE = re.compile(rb'\breduction\s*\(\s*([^:()]+?)\s*:\s*([^()]*)\)')


def statements(tree):
    """Statement nodes of the main file's function bodies with their extents."""
    for node in tree['inner']:
        if node.get('kind') == 'FunctionDecl' and main_file(node):
            for n in walk(node):
                r = n.get('range')
                if r and 'valueCategory' not in n and n.get('kind', '').endswith('Stmt'):
                    try:
                        yield n, place(r['begin'], False), place(r['end'], True)
                    except Unsupported:
                        pass


def variable_type(statement, name):
    for n in walk(statement):
        if n.get('kind') == 'DeclRefExpr' and n['referencedDecl'].get('name') == name:
            return n['referencedDecl']['type']['qualType']
    raise Unsupported('reduction variable not used in its construct: ' + name)


def lower(tree, data):
    """Return the translation copy and a report; `tree` is the serial clang JSON AST of `data`."""
    nodes = sorted(statements(tree), key=lambda x: (x[1], -x[2]))
    edits, rows = [], []
    for m in PRAGMA.finditer(data):
        clauses = CLAUSE.findall(m[0])
        if not clauses:
            raise Unsupported('unparsed reduction directive: ' + m[0].decode())
        after = m.end()
        # The construct is the outermost statement that starts first after the directive.
        statement, a, b = next(x for x in nodes if x[1] > after)
        # Clang excludes the terminator of an unbraced expression statement.
        # Keep it inside the wrapper before adding the combine operation.
        terminator = re.match(rb'[ \t]*;', data[b:])
        if terminator:
            b += terminator.end()
        names = []
        for op, variables in clauses:
            if op.strip() not in (b'+', b'-'):
                raise Unsupported('reduction operator ' + op.decode())
            names += [v.strip().decode() for v in variables.split(b',') if v.strip()]
        types = [variable_type(statement, name) for name in names]
        prefix = '{ ' + ' '.join(f'{t} Port_omp_{n} = {n}; {n} = 0;' for n, t in zip(names, types)) + ' '
        suffix = ' ' + ' '.join(f'{n} = Port_omp_{n} + {n};' for n in names) + ' }'
        edits += [(a, a, b'', prefix.encode()), (b, b, b'', suffix.encode())]
        line = data.count(b'\n', 0, m.start()) + 1
        rows.append(dict(line=line, directive=m[0].decode().strip(), variables=names, types=types,
                         statement=statement['kind'], statement_lines=[data.count(b'\n', 0, a) + 1,
                                                                       data.count(b'\n', 0, b) + 1]))
    out = replacements(data, edits)
    assert out.count(b'\n') == data.count(b'\n'), 'line count changed'
    return out, dict(reductions=rows)
