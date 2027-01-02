"""Exercise the declaration comparison with small headers and Rust units."""
import json
from pathlib import Path
import shutil
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import reference_tree, workspace
import header_cases as cases
import regression

HEADER = '''#ifndef SHAPES_H
#define SHAPES_H
#define MESH 4   /* points */
#define SCALE 1.5e-3
#define sqr(x) ((x)*(x))
typedef struct { double r,i; } pair;
typedef struct Node Node_t;
struct Node { int id; char name[MESH]; Node_t *next; double (*weight)(int, const double *); };
double **Grid, Cell[MESH][3];
static int radix[2] = {2, 3};
int Order;
void Fill(int n, double tv[MESH][3], pair **z);
double Sum(const double *v, int n), Mean();
int Unused(void);
int Idle(double x);
void Log(const char *fmt, ...);
#endif
'''
UNIT = '''#include "shapes.h"
#include <stdio.h>
/* A comment with
#ifdef old_switch
and no end */
#define local_switch 0
#define Order 3   /* hides the variable of the header */
#include "part.c"
#include "eri.h"
#if 0
main() { return 0; }
#elif MESH == 4
#define FILLS
#endif
#ifdef FILLS
void Fill(int n, double tv[MESH][3], pair **z) { if (n) { Grid = 0; } }
#endif
int Idle(double x) { return x > 0; }
'''
RUST = '''//! A translated unit.
#![allow(non_snake_case)]
unsafe extern "C" {
    fn Sum(v: *const ::core::ffi::c_double, n: ::core::ffi::c_int) -> ::core::ffi::c_double;
    fn Mean() -> ::core::ffi::c_double;
    #[link_name = "port_malloc"]
    fn port_only(_: usize) -> *mut ::core::ffi::c_void;
    fn puts(_: *const ::core::ffi::c_uchar) -> i64;
}
pub mod shared {
    use super::{pair, Node_t};
    unsafe extern "C" {
        pub(super) static mut Grid: *mut *mut ::core::ffi::c_double;
        pub(super) static mut Cell: [[::core::ffi::c_double; 3]; 4];
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pair { pub r: ::core::ffi::c_double, pub i: ::core::ffi::c_double }
pub type Node_t = Node;
#[repr(C)]
pub struct Node {
    pub id: ::core::ffi::c_int,
    pub name: [::core::ffi::c_char; 4],
    pub next: *mut Node_t,
    pub weight: Option<unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_double) -> ::core::ffi::c_double>,
}
pub const MESH: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SCALE: ::core::ffi::c_double = 1.5e-3f64;
pub const local_switch: ::core::ffi::c_int = 0;
static mut radix: [::core::ffi::c_int; 2] = [2 as ::core::ffi::c_int, 3];
#[no_mangle]
pub static mut Order: ::core::ffi::c_int = { 0 };
unsafe extern "C" fn helper(mut a: ::core::ffi::c_int) {}
// Nothing else calls it.
unsafe extern "C" fn Idle(mut x: ::core::ffi::c_double) -> ::core::ffi::c_int { (x > 0.0) as _ }
#[no_mangle]
#[unsafe(naked)]
pub unsafe extern "C" fn Log(fmt: *const ::core::ffi::c_char) { ::core::arch::naked_asm!("ret") }
#[no_mangle]
pub unsafe extern "C" fn Fill(mut n: ::core::ffi::c_int, mut tv: *mut [::core::ffi::c_double; 3],
                              mut z: *mut *mut pair) {
    if n != 0 { shared::Grid = ::core::ptr::null_mut(); }
}
'''


@unittest.skipUnless(shutil.which('cc'), 'needs a C compiler')
class HeaderCases(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)
        tree, self.output = reference_tree(self, self.root)
        (tree / 'source/shapes.h').write_text(HEADER)
        (tree / 'source/unit.c').write_text(UNIT)
        (self.root / 'package').mkdir()
        (self.root / 'package/SOURCES.tsv').write_text(
            'upstream_file\tlocal_file\nsource/unit.c\tunit.rs\nsource/shapes.h\tunit.rs\n')

    def compared(self, rust=RUST, name='run'):
        (self.root / 'package/unit.rs').write_text(rust)
        output = self.output.with_name(name)
        error = None
        with patch.object(regression, 'PACKAGE', self.root / 'package'), \
                patch.object(regression, 'verify_sources'), patch.object(regression, 'require_step'):
            try:
                cases.headers(output, 'cc -std=gnu11')
            except ValueError as failure:
                error = str(failure)
        return json.loads((output / 'summary.json').read_text()), \
            json.loads((output / 'results.jsonl').read_text()), error

    def test_private_generic_does_not_hide_a_c_function(self):
        helper = 'unsafe fn Port_write<T, const N: usize>(data: *mut T) {}\n'
        _, row, error = self.compared(rust=helper + RUST)
        self.assertIsNone(error)
        self.assertIn('Port_write', row['private'])
        self.assertIn('Fill', row['compared']['function'])
        for label, prefix in (('collision', helper.replace('Port_write', 'Unused')),
                              ('export', '#[no_mangle]\n' + helper)):
            _, row, error = self.compared(name=label, rust=prefix + RUST)
            self.assertIsNotNone(error)
            self.assertIn(['function', 'Unused' if label == 'collision' else 'Port_write'], row['failed'])

    def test_every_item_reaches_the_compiler(self):
        summary, row, error = self.compared()
        self.assertIsNone(error)
        self.assertEqual(row['compared'], dict(function=['Fill', 'Idle', 'Log', 'Mean', 'Sum'],
                                               variable=['Cell', 'Grid', 'Order'], type=['Node_t'],
                                               record=['Node', 'pair'], macro=['MESH', 'SCALE', 'local_switch']))
        self.assertEqual((row['unrendered'], row['private']), ([], ['radix']))
        # Without the disabled main function.
        self.assertEqual(row['defined'], dict(functions=2, arguments=4))
        header = summary['headers']['shapes.h']
        self.assertEqual(header['declared'], dict(function=6, variable=4, type=2, record=1, macro=2))
        self.assertEqual(header['missing'], dict(function=['Unused'], variable=['radix']))
        self.assertEqual((header['functional'], header['empty']), (['sqr'], ['SHAPES_H']))

    def test_a_changed_declaration_is_named(self):
        changes = {
            ('variable', 'Cell'): ('c_double; 3]; 4]', 'c_double; 4]; 3]'),
            ('function', 'Sum'): ('v: *const', 'v: *mut'),
            ('macro', 'SCALE'): ('1.5e-3f64', '1.5000000000000002e-3f64'),
            ('macro', 'MESH'): ('const MESH: ::core::ffi::c_int', 'const MESH: ::core::ffi::c_long'),
            ('record', 'pair'): ('pub r: ::core::ffi::c_double, pub i', 'pub i: ::core::ffi::c_double, pub r'),
            ('record', 'Node'): ('pub id: ::core::ffi::c_int', 'pub id: ::core::ffi::c_uint'),
            ('function', 'Fill'): ('mut n: ::core::ffi::c_int, ', ''),
            ('function', 'Log'): ('#[unsafe(naked)]', ''),
            ('function', 'Idle'): ('mut x: ::core::ffi::c_double', 'mut x: ::core::ffi::c_float'),
            ('variable', 'Order'): ('mut Order: ::core::ffi::c_int', 'mut Order: ::core::ffi::c_long'),
        }
        for number, (item, (old, new)) in enumerate(changes.items()):
            with self.subTest(item=item):
                self.assertEqual(RUST.count(old), 1)
                summary, row, error = self.compared(RUST.replace(old, new), str(number))
                self.assertIn(list(item), row['failed'])
                self.assertIn('declarations differ', error)

    def test_the_defined_functions_keep_their_names_and_parameters(self):
        for number, (old, new, message) in enumerate((
                ('mut tv: *mut', 'mut TV: *mut', 'Declaration Fill:1'),
                ('fn Fill(mut n', 'fn fill(mut n', 'Declaration Fill is missing'))):
            with self.subTest(new=new):
                self.assertEqual(RUST.count(old), 1)
                _, row, error = self.compared(RUST.replace(old, new), f'defined-{number}')
                failure, = row['failed']
                self.assertEqual(failure[0], 'definition')
                self.assertIn(message, failure[1])
                self.assertIn('declarations differ', error)

    def test_a_header_that_the_unit_does_not_include(self):
        tree = self.root / 'reference/source'
        (tree / 'further.h').write_text('#define Count long   /* names a type */\nint Extra(Count n);\n')
        (tree / 'unit.c').write_text(UNIT + 'int Extra(long n) { return n > 1; }\n')
        rust = RUST + ('pub type Count = ::core::ffi::c_long;\n#[no_mangle]\n'
                       'pub unsafe extern "C" fn Extra(mut n: Count) -> ::core::ffi::c_int { (n > 1) as _ }\n')
        other = rust.replace('n: Count', 'n: ::core::ffi::c_int')
        further = dict(FURTHER={'source/unit.c': ('further.h',)})
        for name, unit, settings, compared in (
                ('absent', rust, dict(FURTHER={}), False), ('added', rust, further, True),
                ('different', other, further, None),
                ('contradicted', other, dict(further, CONTRADICTED={'source/unit.c': {'Extra'}}), False)):
            # The worker processes of headers() would not see these settings.
            with self.subTest(name=name), patch.multiple(cases, **settings):
                (self.root / 'unit.rs').write_text(unit)
                folder = self.root / name
                folder.mkdir()
                row, _ = cases.compare_unit(folder, tree.resolve(), ['cc', '-std=gnu11'],
                                            (1, 'source/unit.c', [self.root / 'unit.rs']))
                self.assertEqual(row['failed'], [('function', 'Extra')] if compared is None else [])
                self.assertEqual('Extra' in row['compared']['function'], compared is not False)

    def test_a_missing_header_fails_its_unit_alone(self):
        (self.root / 'reference/source/unit.c').write_text('#include "absent.h"\n' + UNIT)
        summary, row, error = self.compared()
        self.assertEqual(row['failed'][0][0], 'preprocessor')
        self.assertIn('absent.h', row['failed'][0][1])
        self.assertEqual(summary['units'], 1)
        self.assertIn('declarations differ', error)


if __name__ == '__main__':
    unittest.main()
