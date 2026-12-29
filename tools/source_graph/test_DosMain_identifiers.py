"""Check the DosMain connector against the fixed C source and the connected Rust scopes."""
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from DosMain_identifiers import XT3_LINES, restore_dos_xt3
from identifier_audit import rust_tokens
from openmp_regions import Unit
from site_environment import PACKAGE, reference, upstream_bytes
from source_text import block_end, matches, replaced, replacements, substituted
from unit_connection import share_setvbuf


class DosMainXt3(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        source = 'source/DosMain.c'
        cls.original = upstream_bytes(reference(), source).decode()
        cls.product = (PACKAGE/'runtime/dos/DosMain.rs').read_text()
        # Undo only the connector's edits. The default frontend sees 14 opens,
        # including the two unbuffered failures in Dos_Gaussian and Dos_NEGF.
        outer, = matches(r'// DosMain\.c:1868-1887[^\n]*\s*#\[cfg\(any\(\)\)\]\s*\{', cls.product)
        raw = cls.product[:outer.start()] + cls.product[block_end(cls.product, outer.end()-1):]
        cls.raw = substituted(r'#\[cfg\(xt3\)\]\s*crate::OpticalConductivityMain::setvbuf\([^;]+;', '', raw, 12)
        opens = (383, 504, 685, 857, 1004, 1280, 1381, 1631, 1728, 2069, 2173, 2382, 2481, 3072)
        labels = matches(r"if (?:fp_Dos|fp) == NULL\.cast\(\) \{\s*'port_c_scope_(\d+):", cls.raw, len(opens))
        cls.tree = dict(nodes=[(['stmt', int(m[1])], dict(source='/'+source, kind_debug='Compound([])',
                                                        span=dict(begin_line=line)))
                               for line, m in zip(opens, labels, strict=True)])

    def restored(self, text=None, original=None):
        unit = Unit('DosMain', text or self.raw, original or self.original, '', self.tree)
        restore_dos_xt3(unit)
        return unit

    def test_each_crate_shares_one_existing_declaration(self):
        for path in ('dos/OpticalConductivityMain.rs', 'postprocess/gcube2oned.rs'):
            text = (PACKAGE/'runtime'/path).read_text()
            private = replaced(text, 'pub(crate) fn setvbuf(', 'fn setvbuf(')
            self.assertEqual(share_setvbuf(private), text)
            with self.assertRaises(AssertionError):
                share_setvbuf(text)

    def test_only_twelve_of_thirteen_failure_calls_survive_the_outer_guards(self):
        unit = self.restored()
        record = unit.constants['xt3']
        self.assertEqual(record['original_setvbuf_calls'], 13)
        self.assertEqual(record['active_lines'], XT3_LINES)
        self.assertEqual(record['conditional_xt3_setvbuf_calls'], 12)
        self.assertEqual(record['disabled_by_if_0'], [1879])
        # rustfmt can add trailing commas inside calls.
        def tokens(text):
            return rust_tokens(re.sub(r',\s*\)', ')', text), literals=True)

        self.assertEqual(tokens(unit.text), tokens(self.product))
        calls = re.findall(r'#\[cfg\(xt3\)\]\s*crate::OpticalConductivityMain::setvbuf\(\s*(\w+)\.cast\(\),'
                           r'\s*fp_buf\.as_mut_ptr\(\),\s*crate::OpticalConductivityMain::_IOFBF,\s*'
                           r'fp_bsize as size_t,?\s*\);\s*printf\(', self.product)
        self.assertEqual(calls, ['fp_Dos']*12 + ['fp'])

    def test_changed_guard_stream_order_and_duplicate_restoration_are_rejected(self):
        for before, after in (('==NULL', '!=NULL'), ('setvbuf(fp,', 'setvbuf(fp_Dos,'),
                              ('#if 0\n  if (strlen(basename)', '#if 1\n  if (strlen(basename)'),
                              ('fp_buf,_IOFBF,fp_bsize', 'fp_buf,_IOFBF,1048576')):
            with self.subTest(change=before), self.assertRaises(AssertionError):
                self.restored(original=self.original.replace(before, after, 1))
        scopes = matches(r"if fp_Dos == NULL\.cast\(\) \{\s*('port_c_scope_\d+:)", self.raw, 13)
        first = scopes[0]
        for other in scopes[1:3]:
            swapped = replacements(self.raw, [(*first.span(1), first[1], other[1]), (*other.span(1), other[1], first[1])])
            with self.assertRaisesRegex(AssertionError, 'reordered DosMain scopes'):
                self.restored(text=swapped)
        for changed in (self.product, self.raw.replace('if fp == NULL.cast()', 'if fp != NULL.cast()'),
                        self.raw.replace(first[1]+' {', first[1]+' { exit(1);')):
            with self.assertRaises(AssertionError):
                self.restored(text=changed)


if __name__ == '__main__':
    unittest.main()
