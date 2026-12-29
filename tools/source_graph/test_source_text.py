"""Positions, edits, brackets and tokens that the generation tools share."""
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from source_text import (block_end, braces, finish_declaration, function_names, function_span, matches,
                         original_inventory, original_tokens, place, position, replaced, replacements, scope_block,
                         substituted, tokens, tokens_pattern)


class Positions(unittest.TestCase):
    TEXT = 'fn f() {\n    x = y;\n}\n'

    def test_spans_of_the_parsers_and_of_the_C_tree(self):
        parser = dict(line=2, column=5, end_line=2, end_column=6)
        self.assertEqual(self.TEXT[position(self.TEXT, parser):position(self.TEXT, parser, True)], 'x')
        tree = dict(begin_line=2, begin_column=5, end_line=2, end_column=9)
        self.assertEqual(self.TEXT[position(self.TEXT, tree):position(self.TEXT, tree, True) + 1], 'x = y')

    def test_place_and_position_are_inverse(self):
        for text in (self.TEXT, self.TEXT.encode()):
            places = [place(text, offset) for offset in range(len(text))]
            self.assertEqual([position(text, dict(line=line, column=column)) for line, column in places],
                             list(range(len(text))))
        self.assertEqual((places[0], places[8], places[9]), ([1, 1], [1, 9], [2, 1]))


class Replacements(unittest.TestCase):
    def test_edits_are_made_at_once_in_any_order(self):
        self.assertEqual(replacements('a b c', [(4, 5, 'c', 'C'), (0, 1, 'a', 'long')]), 'long b C')
        self.assertEqual(replacements(b'a b', [(2, 3, b'b', b''), (1, 1, b'', b'+')]), b'a+ ')

    def test_overlapping_edits_are_refused(self):
        with self.assertRaises(AssertionError):
            replacements('abcd', [(0, 3, 'abc', 'x'), (2, 4, 'cd', 'y')])

    def test_a_replacement_given_twice_is_refused(self):
        with self.assertRaises(AssertionError):
            replacements('abcd', [(0, 2, 'ab', 'x'), (0, 2, 'ab', 'x')])

    def test_other_text_at_the_place_is_refused(self):
        with self.assertRaises(AssertionError):
            replacements('abcd', [(0, 2, 'ba', 'x')])

    def test_edits_that_say_how_often_they_apply(self):
        self.assertEqual(replaced('a a b', 'a', 'c', 2), 'c c b')
        self.assertEqual(substituted(r'^(\w)=1$', r'\1=2', 'a=1\nb=1', 2), 'a=2\nb=2')
        self.assertEqual([found.start() for found in matches('a', 'a b a', 2)], [0, 4])
        for edit in (lambda: replaced('a a', 'a', 'c'), lambda: substituted('a', 'c', 'b'), lambda: matches('a', 'a a')):
            with self.assertRaises(AssertionError):
                edit()


class Brackets(unittest.TestCase):
    TEXT = 'fn f(){let Port_a=r###"}{"###;let Port_b=b"{ }";let Port_c=\'}\';/* { /* } */ } */}'

    def test_strings_characters_and_nested_comments_hold_no_brackets(self):
        self.assertEqual(braces(self.TEXT), {6: len(self.TEXT) - 1})
        self.assertEqual(block_end(self.TEXT, 6), len(self.TEXT))
        self.assertEqual(block_end(self.TEXT, 4), 6)

    def test_missing_brackets_are_refused(self):
        for text in ('{ { }', '{ "}"'):
            with self.assertRaises(AssertionError):
                braces(text)
            with self.assertRaises(AssertionError):
                block_end(text, 0)
        with self.assertRaises(AssertionError):
            braces('{ } }')

    def test_the_block_of_a_C_statement(self):
        text = "f(); 'port_c_scope_7: { if ok { g('{'); } } 'port_c_scope_70: { }"
        start, end = scope_block(text, 7)
        self.assertEqual(text[start:end], "'port_c_scope_7: { if ok { g('{'); } }")
        self.assertEqual(block_end(text, text.index('g('), inside='{'), end - 2)

    def test_a_declaration_ends_at_its_own_semicolon(self):
        text = "static mut x: [c_char; 3] = [f(';'), { a; b }, \";\"]; static mut y: c_int = 0;"
        self.assertEqual(text[:finish_declaration(text, 0)], text[:text.index(' static mut y')])
        for text in ('static mut x: c_int', 'let x = [0);'):
            with self.assertRaises(AssertionError):
                finish_declaration(text, 0)


class Functions(unittest.TestCase):
    TEXT = ('extern "C" { fn malloc(size: size_t) -> *mut c_void; }\n'
            'unsafe extern "C" fn __bswap_16(x: c_ushort) -> c_ushort { x }\n'
            '#[no_mangle]\npub unsafe extern "C" fn first(mut a: c_int) -> c_int { if a != 0 { return 1; } 0 }\n'
            'pub unsafe fn main() -> c_int { first(1) }\n')

    def test_original_functions_and_their_extent(self):
        self.assertEqual(function_names(self.TEXT), ['first', 'main'])
        a, b = function_span(self.TEXT, 'first')
        self.assertTrue(self.TEXT[a:b].startswith('pub unsafe extern "C" fn first(') and self.TEXT[a:b].endswith(' 0 }'))
        for text, name in ((self.TEXT, 'second'), (self.TEXT * 2, 'first')):
            with self.assertRaises(AssertionError):
                function_span(text, name)


class Tokens(unittest.TestCase):
    def test_literals_and_comments(self):
        self.assertEqual([token for _, token in tokens('let a = "{"; // }\n b')], ['let', 'a', '=', '0', ';', 'b'])

    def test_a_pattern_allows_the_layout_of_rustfmt(self):
        pattern = tokens_pattern('exit(0 as ::core::ffi::c_int)')
        self.assertTrue(re.fullmatch(pattern, 'exit(\n    0 as ::core::ffi::c_int,\n)'))
        self.assertFalse(re.fullmatch(pattern, 'exit(\n    1 as ::core::ffi::c_int,\n)'))

    def test_original_tokens_of_the_selected_branches(self):
        original = '#define N 3\n/* N */\n#ifdef Port_x\nint a[N];\n#else\nint b;\n#endif\n'
        self.assertEqual(original_tokens(original), ['int', 'a', '[', 'N', ']', ';', 'int', 'b', ';'])
        self.assertEqual(original_tokens(original, {'Port_x': '1'}), ['int', 'a', '[', 'N', ']', ';'])


class Inventory(unittest.TestCase):
    def test_definitions_of_the_file_and_their_references(self):
        declaration = dict(kind='VarDecl', id='v', name='n', storageClass='static', loc={'line': 3})
        parameter = dict(kind='ParmVarDecl', id='p', name='x', loc={'line': 2})
        uses = [dict(kind='DeclRefExpr', referencedDecl=dict(kind=kind, id=identity, name=name))
                for kind, identity, name in (('ParmVarDecl', 'p', 'x'), ('VarDecl', 'g', 'total'), ('FunctionDecl', 'e', 'exit'))]
        body = dict(kind='CompoundStmt', inner=[dict(kind='DeclStmt', inner=[declaration]), *uses])
        tree = dict(inner=[
            dict(kind='FunctionDecl', id='h', name='inline_of_a_header', loc=dict(file='a.h'), inner=[dict(kind='CompoundStmt')]),
            dict(kind='VarDecl', id='g', name='total', loc=dict(file='a.c')),
            dict(kind='FunctionDecl', id='f', name='run', loc={}, inner=[parameter, body])])
        found = original_inventory(tree, 'a.c')
        function, = found['functions']
        self.assertEqual((function['name'], function['parameters']), ('run', ['x']))
        self.assertEqual([(b['name'], b['kind']) for b in function['bindings']], [('x', 'parameter'), ('n', 'local_static')])
        self.assertEqual([(r['name'], r['binding']) for r in function['references']], [('x', 0), ('total', None)])
        self.assertEqual([r['name'] for r in function['function_references']], ['exit'])
        self.assertEqual([g['name'] for g in found['global_declarations']], ['total'])
        self.assertEqual([f['name'] for f in found['function_declarations']], ['inline_of_a_header', 'run'])


if __name__ == '__main__':
    unittest.main()
