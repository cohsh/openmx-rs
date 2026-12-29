"""Lower the C99 complex arithmetic of an original C unit for the translator.

C2Rust has no `_Complex` support. The translation copy of the unchanged
original keeps every declaration, branch, index, identifier and line:
`double complex` becomes the layout-identical OpenMX `dcomplex`, and each
complex operation a call to a helper of runtime/source/port_complex.rs with the
semantics of the original build (GCC 13 C front end and -O2 complex lowering,
C99 rules, -ffp-contract=off), as recorded by complex_lowering_dump.sh:

* A real or integer operand stays real (C99 Annex G; GCC splits the
  operation): r+c, c+r, r-c (imaginary part -c.i), c-r, r*c, c*r, c/r.
* complex+complex and complex-complex are componentwise.
* complex*complex is (ar*br-ai*bi, ar*bi+ai*br), recomputed by libgcc's
  __muldc3 when either part is a NaN.
* A real value converted to complex is (x, +0.0) and `I` is (0.0, 1.0);
  creal/cimag select a part, conj negates the imaginary part and unary minus
  both parts.

The clang JSON AST of the original supplies the type of every expression and
the implicit conversions. Clang converts an integer operand to complex where
GCC converts it to the real type only; that conversion is undone. Every other
complex construct fails rather than being approximated.
"""
import re

from source_text import replacements, walk

TYPES = ('_Complex double', '_Complex float')
# <complex.h> functions; only creal, cimag and conj are lowered.
LIBRARY = {name + suffix for name in (
    'creal', 'cimag', 'conj', 'cabs', 'carg', 'cproj', 'cexp', 'clog', 'cpow', 'csqrt',
    'csin', 'ccos', 'ctan', 'casin', 'cacos', 'catan', 'csinh', 'ccosh', 'ctanh',
    'casinh', 'cacosh', 'catanh') for suffix in ('', 'f', 'l')}
CASTS = {'FloatingRealToComplex', 'FloatingComplexCast', 'FloatingComplexToReal',
         'FloatingComplexToBoolean', 'FloatingComplexToIntegralComplex', 'IntegralRealToComplex',
         'IntegralComplexCast', 'IntegralComplexToReal', 'IntegralComplexToBoolean',
         'IntegralComplexToFloatingComplex'}
# (operator, left operand complex, right operand complex) -> helper.
ARITHMETIC = {
    ('+', True, True): 'Port_cadd', ('-', True, True): 'Port_csub', ('*', True, True): 'Port_cmul',
    ('+', False, True): 'Port_rcadd', ('-', False, True): 'Port_rcsub', ('*', False, True): 'Port_rcmul',
    ('+', True, False): 'Port_cradd', ('-', True, False): 'Port_crsub', ('*', True, False): 'Port_crmul',
    ('/', True, False): 'Port_crdiv'}
PARAMETERS = {'Port_c': 'double, double', 'Port_cneg': 'dcomplex', 'Port_conj': 'dcomplex'}
for (_, left, right), helper in ARITHMETIC.items():
    PARAMETERS[helper] = ', '.join('dcomplex' if c else 'double' for c in (left, right))
STATEMENTS = {'CompoundStmt', 'ForStmt', 'IfStmt', 'WhileStmt', 'DoStmt', 'LabelStmt',
              'CaseStmt', 'DefaultStmt'}


class Unsupported(Exception):
    pass


def complex_type(node):
    t = node.get('type') or {}
    for key in ('desugaredQualType', 'qualType'):
        if t.get(key) in TYPES:
            return t[key]
    return None


def place(loc, end):
    """Byte offset in the main file: the expansion, or the spelling of a macro argument."""
    if 'expansionLoc' in loc:
        expansion = loc['expansionLoc']
        loc = loc['spellingLoc'] if expansion.get('isMacroArgExpansion') else expansion
    if 'offset' not in loc or 'includedFrom' in loc:
        raise Unsupported('location outside the main file: %r' % (loc,))
    return loc['offset'] + (loc['tokLen'] if end else 0)


def extent(node):
    return place(node['range']['begin'], False), place(node['range']['end'], True)


def callee(node):
    c = node['inner'][0]
    while c['kind'] in ('ImplicitCastExpr', 'ParenExpr'):
        c = c['inner'][0]
    return c['referencedDecl'].get('name') if c['kind'] == 'DeclRefExpr' else None


class Lowering:
    def __init__(self, data):
        self.data = data
        self.memo = {}
        self.used = set()

    def text(self, node):
        a, b = extent(node)
        return self.data[a:b]

    def line(self, node):
        return self.data.count(b'\n', 0, extent(node)[0]) + 1

    def fail(self, node, why):
        try:
            where = 'line %d: %s: %s' % (self.line(node), why, self.text(node)[:160].decode(errors='replace'))
        except Unsupported:
            where = why
        raise Unsupported(where)

    def is_I(self, node):
        """The <complex.h> `I`, (__extension__ 1.0iF): float complex (0.0, 1.0)."""
        while node['kind'] == 'ParenExpr':
            node = node['inner'][0]
        if node['kind'] != 'UnaryOperator' or node['opcode'] != '__extension__':
            return False
        imaginary = node['inner'][0]
        if imaginary['kind'] != 'ImaginaryLiteral' or complex_type(imaginary) != '_Complex float':
            return False
        value = imaginary['inner'][0]
        return value['kind'] == 'FloatingLiteral' and float(value['value']) == 1.0

    def own(self, node):
        """Whether this node itself is rewritten (its children may be in any case)."""
        kind, inner = node.get('kind'), node.get('inner', [])
        if kind == 'BinaryOperator':
            if node['opcode'] in ('+', '-', '*', '/') and complex_type(node):
                return True
            if node['opcode'] not in ('=', ',') and any(complex_type(c) for c in inner):
                self.fail(node, 'complex operand of ' + node['opcode'])
            return False
        if kind == 'CompoundAssignOperator':
            # A real target with a complex operand computes in complex too.
            return bool(complex_type(inner[0]) or complex_type(inner[1])
                        or (node.get('computeResultType') or {}).get('qualType') in TYPES)
        if kind == 'UnaryOperator':
            if node['opcode'] in ('__real', '__imag') and complex_type(inner[0]):
                return True
            if complex_type(node) and node['opcode'] not in ('__extension__', '*', '&'):
                return True
            if node['opcode'] == '!' and complex_type(inner[0]):
                self.fail(node, 'complex logical negation')
            return False
        if kind == 'CallExpr':
            return callee(node) in LIBRARY
        if kind in ('ImplicitCastExpr', 'CStyleCastExpr'):
            return node['castKind'] in CASTS
        return kind == 'ImaginaryLiteral'

    def needs(self, node):
        key = id(node)
        if key not in self.memo:
            self.memo[key] = self.own(node) or any([self.needs(c) for c in node.get('inner', ())])
        return self.memo[key]

    def helper(self, name, *arguments):
        self.used.add(name)
        return name.encode() + b'(' + b','.join(arguments) + b')'

    def operand(self, node):
        # GCC keeps an integer operand real (converted to double only).
        if node['kind'] == 'ImplicitCastExpr' and node['castKind'] == 'FloatingRealToComplex':
            return node['inner'][0], False
        kind = complex_type(node)
        if kind == '_Complex float':
            self.fail(node, 'float complex arithmetic')
        return node, bool(kind)

    def arithmetic(self, node, op, left, right, left_text=None):
        left, lc = self.operand(left)
        right, rc = self.operand(right)
        name = ARITHMETIC.get((op, lc, rc))
        if not name:
            self.fail(node, 'complex operation %r' % ((op, lc, rc),))
        return self.helper(name, left_text if left_text is not None else self.lower(left), self.lower(right))

    def pure(self, node):
        for n in walk(node):
            if (n['kind'] in ('CallExpr', 'CompoundAssignOperator', 'StmtExpr')
                    or (n['kind'] == 'BinaryOperator' and n['opcode'] in ('=', ','))
                    or (n['kind'] == 'UnaryOperator' and n['opcode'] in ('++', '--'))):
                self.fail(node, 'compound assignment target with side effects')

    def lower(self, node, statement=False):
        if not self.needs(node):
            return self.text(node)
        kind, inner = node['kind'], node.get('inner', [])
        if self.is_I(node):
            self.fail(node, 'float complex I outside a conversion to double complex')
        if kind == 'BinaryOperator' and self.own(node):
            return self.arithmetic(node, node['opcode'], inner[0], inner[1])
        if kind == 'CompoundAssignOperator' and self.own(node):
            # E1 op= E2 is E1 = E1 op E2 with E1 evaluated once (a pure target).
            target, value = inner
            self.pure(target)
            lhs = self.lower(target)
            value = self.arithmetic(node, node['opcode'][:-1], target, value, lhs)
            if not complex_type(target):
                value = b'(' + value + b').r'   # converted back to the real target
            expression = lhs + b' = ' + value
            return expression if statement else b'(' + expression + b')'
        if kind == 'UnaryOperator' and self.own(node):
            op, sub = node['opcode'], inner[0]
            if op in ('__real', '__imag'):
                return b'(' + self.lower(sub) + (b').r' if op == '__real' else b').i')
            if op == '-':
                return self.helper('Port_cneg', self.lower(sub))
            if op == '+':
                return b'(' + self.lower(sub) + b')'
            self.fail(node, 'complex unary ' + op)
        if kind == 'CallExpr' and self.own(node):
            name, arguments = callee(node), inner[1:]
            if name in ('creal', 'cimag') and len(arguments) == 1:
                return b'(' + self.lower(arguments[0]) + (b').r' if name == 'creal' else b').i')
            if name == 'conj' and len(arguments) == 1:
                return self.helper('Port_conj', self.lower(arguments[0]))
            self.fail(node, 'complex library function ' + str(name))
        if kind in ('ImplicitCastExpr', 'CStyleCastExpr') and self.own(node):
            cast, sub = node['castKind'], inner[0]
            if cast == 'FloatingRealToComplex':
                return self.helper('Port_c', self.lower(sub), b'0.0')
            if cast == 'FloatingComplexCast' and self.is_I(sub):
                return self.helper('Port_c', b'0.0', b'1.0')   # (0.0f, 1.0f) widened exactly
            if cast == 'FloatingComplexToReal':
                return b'(' + self.lower(sub) + b').r'
            self.fail(node, 'complex conversion ' + cast)
        if kind == 'ImaginaryLiteral':
            self.fail(node, 'imaginary literal')
        return self.splice(node)

    def splice(self, node):
        a, b = extent(node)
        pieces, cursor = [], a
        for child in sorted((c for c in node.get('inner', ()) if self.needs(c)), key=lambda c: extent(c)[0]):
            ca, cb = extent(child)
            if not cursor <= ca <= cb <= b:
                self.fail(node, 'child outside its parent')
            pieces += [self.data[cursor:ca], self.lower(child)]
            cursor = cb
        pieces.append(self.data[cursor:b])
        return b''.join(pieces)


def main_file(node):
    loc = node.get('loc') or {}
    loc = loc.get('expansionLoc', loc)
    return 'offset' in loc and 'includedFrom' not in loc


def lower(tree, data):
    """Return the translation copy and a report; `tree` is the clang JSON AST of `data`.

    Every unsupported expression is collected before failing.
    """
    lowering = Lowering(data)
    edits, rows, errors = [], [], []

    def visit(node, parent):
        try:
            if 'valueCategory' in node:
                if lowering.needs(node):
                    a, b = extent(node)
                    after = lowering.lower(node, statement=parent in STATEMENTS)
                    # Line breaks between rewritten operands follow the expression,
                    # so the next source line keeps its original number.
                    missing = data.count(b'\n', a, b) - after.count(b'\n')
                    assert missing >= 0, 'lowering added a line'
                    after += b'\n' * missing
                    edits.append((a, b, data[a:b], after))
                    rows.append(dict(line=lowering.line(node), original=data[a:b].decode(),
                                     lowered=after.decode()))
                return
            if node.get('kind') == 'VarDecl' and node.get('storageClass') == 'static' and lowering.needs(node):
                lowering.fail(node, 'static complex initializer')
        except Unsupported as error:
            errors.append(str(error))
            return
        for child in node.get('inner', ()):
            visit(child, node.get('kind'))

    starts = []   # function definitions
    for node in tree['inner']:
        if not main_file(node) or node.get('isImplicit'):
            continue
        if node['kind'] == 'FunctionDecl':
            for child in node.get('inner', ()):
                if child['kind'] == 'CompoundStmt':
                    starts.append(place(node['range']['begin'], False))
                    visit(child, 'FunctionDecl')
        elif node['kind'] == 'VarDecl':
            visit(node, 'TranslationUnitDecl')
            if node.get('inner') and lowering.needs(node):
                errors.append('global complex initializer: ' + node.get('name', ''))
    if errors:
        raise Unsupported('\n'.join(errors))
    text = replacements(data, edits)
    text, storage = re.subn(rb'\bdouble\s+complex\b', b'dcomplex', text)
    if re.search(rb'\b_Complex\b|\bcomplex\s+double\b', text):
        raise Unsupported('other complex type spelling')
    lines = text.split(b'\n')
    directive = re.compile(rb'\s*#\s*include\s*<complex\.h>')
    header = [i for i, row in enumerate(lines) if directive.match(row)]
    if len(header) != 1:
        raise Unsupported('expected one #include <complex.h>')
    # The helpers take OpenMX's dcomplex, so they are declared on the blank line
    # after the last #include before the first function definition; the line
    # count stays the original's.
    start = data.count(b'\n', 0, min(starts))
    includes = [i for i, row in enumerate(lines[:start]) if row.lstrip().startswith(b'#include')]
    slot = includes[-1] + 1
    if lines[slot].strip():
        raise Unsupported('no blank line after the leading #include lines')
    lines[header[0]] = directive.sub(b'', lines[header[0]], count=1).strip()   # a trailing comment stays
    lines[slot] = b' '.join(b'dcomplex %s(%s);' % (name.encode(), PARAMETERS[name].encode())
                           for name in sorted(lowering.used))
    text = b'\n'.join(lines)
    assert text.count(b'\n') == data.count(b'\n'), 'line count changed'
    report = dict(expressions=rows, helpers=sorted(lowering.used), storage_replacements=storage,
                  products=sum(row['lowered'].count('Port_cmul(') for row in rows),
                  removed_include_line=header[0] + 1, prototype_line=slot + 1)
    return text, report


def residual(tree):
    """Complex-typed expressions or conversions left in the main file of an AST."""
    found = []
    for node in tree['inner']:
        if main_file(node):
            for n in walk(node):
                if complex_type(n) or (n.get('castKind') in CASTS):
                    found.append(n.get('kind'))
    return found
