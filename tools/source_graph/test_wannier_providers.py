"""Check the two public mesh entry points and their private CWF callers."""
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import regenerate
import wannier_providers as mesh
from occupation_providers import definitions
from source_text import forwarding_parameters, function_span, operation_text, replaced
from unit_connection import PACKAGE, PROGRAM


class WannierMesh(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.root = PACKAGE / PROGRAM
        cls.owner, cls.consumer = (cls.root / f'{u}.rs' for u in mesh.UNITS)
        cls.source = cls.owner.read_text(encoding='utf-8')
        cls.client = cls.consumer.read_text(encoding='utf-8')

    def test_one_connector_for_either_request(self):
        for selected in ([mesh.OWNER], [mesh.CONSUMER], mesh.UNITS):
            target, = regenerate.chosen(selected)
            self.assertEqual(set(target.units), set(mesh.UNITS))
        with self.assertRaises(AssertionError):
            mesh.connect({mesh.CONSUMER: self.client}, {})

    def test_header_audit_uses_the_provider(self):
        expanded = definitions(self.consumer)
        for name in mesh.SHAPES:
            function_span(expanded, name)
        self.assertNotIn('Ascend_Ordering', self.client)
        self.assertNotIn('fn Shell_Structure(', self.client)
        with self.assertRaises(ValueError):
            mesh.definitions(self.consumer, replaced(self.client, mesh.IMPORT, ''))

    def test_counter_reaches_only_the_private_caller(self):
        for name, (_, _, counted) in mesh.SHAPES.items():
            if not counted:
                continue
            with self.subTest(name=name):
                start, end = function_span(self.source, 'Port_' + name)
                shared = self.source[start:end]
                self.assertEqual(operation_text(shared).count(operation_text(mesh.COUNT)), 1)
                self.assertNotIn('CGlobals::error_counter', shared)
                for text, prefix, counter in (
                    (self.source, '', '::core::ptr::null_mut()'),
                    (self.client, 'super::Generate_Wannier::', '&raw mut CGlobals::error_counter'),
                ):
                    first, last = function_span(text, name)
                    header, body = text[first:last].split('{', 1)
                    args = re.findall(r'^    (\w+): ', forwarding_parameters(header), re.M)
                    call = prefix + 'Port_' + name + '(' + ', '.join([*args, counter]) + ')}'
                    self.assertEqual(operation_text(body), operation_text(call))

    def test_changed_ordering_is_rejected(self):
        broken = replaced(self.source, 'fn Ascend_Ordering(', 'fn Ascend_Ordering(' + '\n    extra: i32,')
        with self.assertRaises(AssertionError):
            mesh.checked(broken, mesh.OWNER, mesh.declarations(broken), 'Ascend_Ordering')
