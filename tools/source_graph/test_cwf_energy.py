"""Check the fixed-size CWF sums against the CPU source and the connected Rust scopes."""
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from Total_Energy_openmp import guard_cwf_energy
from openmp_regions import Unit
from site_environment import PACKAGE, reference, upstream_bytes
from source_text import block_end, function_span, matches, operation_text, replaced, replacements, scope_block


GUARD = r'\bif i < CGlobals::TNum_CWFs\s*\{'


def unwrap(text, guards):
    """Recover the frontend loop bodies from a connected function, preserving their labels."""
    edits = []
    for guard in guards:
        end = block_end(text, guard.end() - 1)
        edits.append((guard.start(), end, text[guard.start():end], text[guard.end():end - 1].strip()))
    return replacements(text, edits)


class CwfEnergy(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        source = 'source/Total_Energy.c'
        cls.original = upstream_bytes(reference(), source).decode()
        product = (PACKAGE / 'runtime/source/program/Total_Energy.rs').read_text()
        start, end = function_span(product, 'Energy_Decomposition_CWF')
        cls.function = product[start:end]
        # The main program can be regenerated before or after this rule is tested.
        guards = list(re.finditer(GUARD, cls.function))
        assert len(guards) in (0, 2)
        cls.raw = unwrap(cls.function, guards)
        labels = matches(r"'port_c_scope_(\d+):\s*\{\s*(?=let mut sp1:|(?:sp1|d1) \+=)", cls.raw, 3)
        cls.scopes = [int(m[1]) for m in labels]
        spans = [(4313, 4333), (4319, 4323), (4328, 4332)]
        cls.tree = dict(nodes=[(['stmt', scope], dict(source='/' + source, kind_debug='Compound([])',
                                                     span=dict(begin_line=a, end_line=b)))
                               for scope, (a, b) in zip(cls.scopes, spans, strict=True)])

    def unit(self, text=None, original=None):
        return Unit('Total_Energy', text or self.raw, original or self.original, '', self.tree)

    def test_only_the_two_read_groups_are_conditional(self):
        unit = self.unit()
        record = guard_cwf_energy(unit)
        self.assertEqual(record['unused_sums'], ['sp1', 'sp2', 'd1', 'd2', 'Csp', 'Cd'])
        self.assertEqual(record['guarded_scopes'], self.scopes[1:])
        self.assertIn('TNum_CWFs < 10', record['undefined_reference'])
        guards = matches(GUARD, unit.text, 2)
        for guard, scope in zip(guards, self.scopes[1:], strict=True):
            start, end = scope_block(self.raw, scope)
            close = block_end(unit.text, guard.end() - 1)
            self.assertEqual(unit.text[guard.end():close - 1].strip(), self.raw[start:end])
            self.assertTrue(unit.text[close:].lstrip().startswith('i += 1;'))
        # This also checks the entire output path, including all later sums.
        self.assertEqual(unwrap(unit.text, guards), self.raw)
        if self.function != self.raw:
            self.assertEqual(operation_text(unit.text), operation_text(self.function))
        with self.assertRaises(AssertionError):
            guard_cwf_energy(unit)

    def test_all_four_row_extents(self):
        reader = upstream_bytes(reference(), 'source/Input_std.c').decode()
        for array in ('CWF_Energy', 'CWF_Charge', 'CWF_Energy2', 'CWF_Energy3'):
            text = reader if array in ('CWF_Energy', 'CWF_Charge') else self.original
            allocation = f'{array}[spin] = (double*)malloc(sizeof(double)*TNum_CWFs);'
            self.assertIn(operation_text(allocation), operation_text(text))

    def test_later_uses_in_either_language_are_rejected(self):
        _, end = scope_block(self.raw, self.scopes[0])
        for name in ('sp1', 'sp2', 'Csp', 'd1', 'd2', 'Cd'):
            use = f'consume({name});'
            changed = dict(text=self.raw[:end] + use + self.raw[end:],
                           original=replaced(self.original, 'sprintf(file_CWF,', use + 'sprintf(file_CWF,'))
            for side, text in changed.items():
                with self.subTest(side=side, name=name), self.assertRaisesRegex(AssertionError, 'later use'):
                    guard_cwf_energy(self.unit(**{side: text}))

    def test_a_changed_read_or_side_effect_stops_before_either_edit(self):
        start, end = scope_block(self.raw, self.scopes[0])
        sums = self.raw[start:end]
        for before, after in [('sp2 +=', 'sp2 -='), ('while i <= 4', 'while i <= 5'),
                              ('while i < 10', 'while i < 11'), ('Cd +=', 'consume(&Cd); Cd +='),
                              ('d2 +=', 'sumE[0] += d1; d2 +=')]:
            unit = self.unit(text=self.raw[:start] + replaced(sums, before, after) + self.raw[end:])
            unchanged = unit.text
            with self.subTest(change=after), self.assertRaises(AssertionError):
                guard_cwf_energy(unit)
            self.assertEqual(unit.text, unchanged)
        for before, after in [('Csp +=', 'Cd +='), ('Cd +=', 'consume(d1); Cd +='),
                              ('d1 += 2.0*CWF_Energy[0][i]', 'd1 += 2.0*CWF_Energy[1][i]')]:
            original = replaced(self.original, before, after)
            with self.subTest(change=after), self.assertRaises(AssertionError):
                guard_cwf_energy(self.unit(original=original))


if __name__ == '__main__':
    unittest.main()
