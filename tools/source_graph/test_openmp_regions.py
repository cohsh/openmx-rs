"""The shared steps that put OpenMP regions back, on a small unit: they stop when a table, the original or the text is
not what the others say."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from Band_DFT_Dosout_openmp import ordered_scopes
from openmp_regions import Unit, c_spelling, plain, restore, serialized, team, tested_call, through_pointer
from source_text import replaced

ORIGINAL = '''#include "openmx_common.h"
#define measure_time 0
void Small(int N, double *a)
{
  int i,OMPID,Nthrds;
  double sum,stime,etime,time1;
  if (measure_time) dtime(&stime);
#pragma omp parallel shared(N,a,sum) private(i,OMPID,Nthrds)
  {
    OMPID = omp_get_thread_num();
    Nthrds = omp_get_num_threads();
    for (i=OMPID; i<N; i+=Nthrds){
      a[i] = 2.0*i;
    }
    sum += a[0];
#pragma omp barrier
  }
  if (measure_time){ dtime(&etime); time1 += etime - stime; }
#pragma omp parallel for reduction(+:sum) private(i) schedule(static,2)
  for (i=0; i<N; i++){
    sum += a[i];
  }
  MPI_Bcast(a, N, MPI_DOUBLE, 0, comm);
  PrintMemory("Small: a", 8, NULL);
  if ((fp = fopen("a","r")) != NULL) fclose(fp);
  if (N==0 && measure_time){ dtime(&stime); }
}
'''
GENERATED = '''#[no_mangle]
pub unsafe extern "C" fn Small(mut N: ::core::ffi::c_int, mut a: *mut ::core::ffi::c_double) {
    let mut i: ::core::ffi::c_int = 0;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    'port_c_scope_10: {
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        'port_c_scope_11: {
            i = OMPID;
            while i < N {
                'port_c_scope_12: {
                    *a.offset(i as isize) = 2.0f64 * i as ::core::ffi::c_double;
                }
                i += Nthrds;
            }
        }
        sum += *a.offset(0 as ::core::ffi::c_int as isize);
    }
    'port_c_scope_20: {
        let mut Port_omp_sum: ::core::ffi::c_double = sum;
        sum = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
        'port_c_scope_21: {
            i = 0 as ::core::ffi::c_int;
            while i < N {
                'port_c_scope_22: {
                    sum += *a.offset(i as isize);
                }
                i += 1;
            }
        }
        sum = Port_omp_sum + sum;
    }
    MPI_Bcast(
        a as *mut ::core::ffi::c_void, N,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        0 as ::core::ffi::c_int, comm,
    );
    PrintMemory(b"Small: a\\0" as *const u8 as *const ::core::ffi::c_char, 8, ::core::ptr::null_mut::<::core::ffi::c_char>());
    fp = fopen(b"a\\0" as *const u8 as *const ::core::ffi::c_char, b"r\\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        fclose(fp);
    }
    if N == 0 as ::core::ffi::c_int && measure_time != 0 {
        'port_c_scope_31: {
            dtime(&raw mut stime);
        }
    }
}
pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
'''
LOOP = 'parallel for reduction(+:sum) private(i) schedule(static,2)'
# Identity: kind, first and last line, and the statements in it.
STATEMENTS = {1: ('Compound([])', 4, 27, 2, 10, 4, 20, 30), 2: ('If { }', 7, 7, 3), 3: ('Expr(CExprId(1))', 7, 7),
              10: ('Compound([])', 9, 17, 11), 11: ('ForLoop { body: CStmtId(12) }', 12, 14, 12),
              12: ('Compound([])', 12, 14), 4: ('If { }', 18, 18, 5), 5: ('Compound([])', 18, 18),
              20: ('Compound([])', 20, 22, 21), 21: ('ForLoop { body: CStmtId(22) }', 20, 22, 22),
              22: ('Compound([])', 20, 22), 30: ('If { }', 26, 26, 31), 31: ('Compound([])', 26, 26)}
SOURCE = '/original/source/Small.c'
TREE = dict(nodes=[*(
    [['stmt', identity], dict(kind_debug=kind, source=SOURCE, span=dict(begin_line=first, end_line=last),
                              children=[dict(kind='stmt', id=child) for child in inside])]
    for identity, (kind, first, last, *inside) in STATEMENTS.items()),
    [['decl', 1], dict(kind_debug='Function { }', name='Small', source=SOURCE, span=dict(begin_line=3),
                       semantic=dict(body=1))]])


def restored(original=ORIGINAL, text=GENERATED, tree=TREE, **table):
    """Restore the small unit; table changes one entry of what its own module would say."""
    row = dict(line=8, scope=10, private='i,OMPID,Nthrds', writes=['sum'], sums=1, barrier=16, text='barrier', timing=7,
               kept=[26], loop=LOOP, wrapper=20, divided=True, handles=1, memory=1, tests={'fp': 1}, own=['Small'])
    assert set(table) <= set(row)
    row.update(table)

    def parts(unit):
        unit.expect([row['line'], 19], {row['barrier']: row['text'], **({19: row['loop']} if row['loop'] else {})})
        unit.restore_timing([('Small', row['timing'], 'before', 10), ('Small', 18, 'after', 10)], retained=row['kept'])
        region = unit.region(row['line'], 'Small', row['scope'], private=row['private'], writes=row['writes'])
        region.serialize(r'sum \+= [^;]*;', row['sums'])
        region.finish(row['barrier'])
        region.share('sum')
        region.join(iteration=region.stride())
        region = unit.region(19, 'Small', 21, private='i', wrapper=row['wrapper'])
        region.views['Port_sum'] = 'sum'
        region.copies.insert(0, 'let mut sum: ::core::ffi::c_double = 0 as ::core::ffi::c_int as ::core::ffi::c_double;')
        region.text = (unit.divided(region.text, 19) if row['divided'] else region.text) + '\n' + region.added
        region.join()
        unit.handles(MPI_DOUBLE=row['handles'])
        unit.null({'PrintMemory': row['memory']}, row['tests'])
        unit.measure_time()
        return dict(functions=unit.functions(*row['own']))

    return restore('Small', text, original, '', tree, parts)


class SmallUnit(unittest.TestCase):
    def test_shifted_statements_retain_directives_edges_and_scope_references(self):
        from unittest.mock import patch
        import statement_numbers as numbering
        from unit_connection import typed_nodes
        offset = 71
        moved = numbering.statements(typed_nodes(TREE), offset)
        self.assertIn('CStmtId(83)', moved['stmt', 82]['kind_debug'])
        self.assertEqual(moved['stmt', 82]['children'][0]['id'], 83)
        self.assertEqual(numbering.statements(moved, -offset), typed_nodes(TREE))
        shifted = dict(nodes=list(moved.items()))
        with patch.dict(numbering.PARALLEL, Small=(8, 10)):
            expected, original = restored()
            text, record = restored(text=numbering.labels(GENERATED, offset), tree=shifted)
            self.assertEqual(record.pop('statement_offset'), -offset)
            self.assertEqual(record, original)
            self.assertEqual(numbering.labels(text, -offset), expected)
            with self.assertRaises(AssertionError):
                restored(text=numbering.labels(GENERATED, offset + 1), tree=shifted)
        source = """'port_c_scope_1: { print!("'port_c_scope_1"); break 'port_c_scope_1; }"""
        self.assertEqual(numbering.labels(source, offset),
                         """'port_c_scope_72: { print!("'port_c_scope_1"); break 'port_c_scope_72; }""")

    def test_dosout_scopes_follow_unique_typed_blocks_in_source_order(self):
        def scopes(text, nodes):
            unit = Unit('Small', text, ORIGINAL, '', dict(nodes=nodes))
            return ordered_scopes(unit, [8, 17])

        def compound(number, line):
            return [['stmt', number], dict(kind_debug='Compound([])', source=SOURCE,
                                           span=dict(begin_line=line, end_line=line), children=[])]

        first, second = "'port_c_scope_91: { a(); }", "'port_c_scope_43: { b(); }"
        nodes = [compound(91, 9), compound(43, 18)]
        self.assertEqual(scopes(first + second, nodes), [91, 43])
        for text, tree in [(second + first, nodes), (first + second, nodes + [compound(34, 9)]),
                           (first, nodes), (first + second, [compound(91, 10), compound(43, 18)])]:
            with self.subTest(text=text), self.assertRaises(AssertionError):
                scopes(text, tree)

    def test_regions_branches_and_names_come_back(self):
        text, record = restored()
        text = ' '.join(text.split())
        for words in (
                'let sum = &raw mut sum; crate::port_openmp::parallel(&|| { let mut i: ::core::ffi::c_int = 0; '
                'let mut OMPID: ::core::ffi::c_int = 0; let mut Nthrds: ::core::ffi::c_int = 0; \'port_c_scope_10: {',
                'crate::port_openmp::port_critical(|| { (*sum) += *a.offset(0 as ::core::ffi::c_int as isize); }); '
                'crate::port_openmp::port_barrier(); } }); }',
                "'port_c_scope_20: { let Port_sum = &raw mut sum; crate::port_openmp::parallel(&|| { let mut sum: "
                '::core::ffi::c_double = 0 as ::core::ffi::c_int as ::core::ffi::c_double; let mut i: ',
                'port_for_static_chunk(0, N as ::core::ffi::c_long, 1, 2, |port_first, port_last| {',
                'port_critical(|| { *Port_sum = *Port_sum + sum; });',
                'if measure_time != 0 { dtime(&raw mut stime); } { let sum = &raw mut sum;',
                "}); } if measure_time != 0 { 'port_c_scope_5: { dtime(&raw mut etime); time1 += etime - stime; } }",
                'pub const MPI_DOUBLE: MPI_Datatype =', 'N, MPI_DOUBLE, 0', ', 8, NULL.cast())', 'if fp != NULL.cast() {'):
            self.assertIn(words, text)
        first, second = record['regions']
        self.assertEqual((first['function'], first['original_pragma_line'], first['original_scope'], first['shared'],
                          first['private'], first['iteration']),
                         ('Small', 8, 10, ['N', 'a', 'sum'], ['i', 'OMPID', 'Nthrds'], 'i=OMPID; i<N; i+=Nthrds'))
        self.assertEqual((second['original_scope'], second['shared'], second['private']), (21, [], ['i']))
        self.assertEqual([(row['original_line'], row['insertion']) for row in record['restored_timing']],
                         [(7, 'before'), (18, 'after'), (26, 'retained by the frontend')])
        self.assertEqual(record['constants']['NULL'], dict(
            original_uses=2, restored_uses=2, arguments={'PrintMemory': 1}, comparisons={'fp': 1},
            tests_turned_round_by_the_frontend=0))
        self.assertEqual((record['explicit_barriers'], record['explicit_flushes'], record['functions']), (1, 0, ['Small']))

    def stops(self, **changes):
        with self.assertRaises(AssertionError, msg=changes):
            restored(**changes)

    def test_a_wrong_entry_of_the_table_stops_it(self):
        for table in (dict(line=9), dict(scope=11), dict(private='i,OMPID'), dict(writes=[]), dict(writes=['sum', 'N']),
                      dict(sums=2), dict(barrier=17), dict(text='flush'), dict(timing=8), dict(kept=[]), dict(loop=''),
                      dict(loop=LOOP.replace('2', '1')), dict(wrapper=None),
                      dict(divided=False), dict(handles=2), dict(memory=2), dict(tests={}), dict(tests={'fp': 2}),
                      dict(own=['Small', 'Other'])):
            self.stops(**table)

    def test_another_original_stops_it(self):
        for before, after in ((',Nthrds)\n', ')\n'), ('shared(N,a,sum)', 'shared(N,a,sum) firstprivate(N)'),
                              ('shared(N,a,sum)', 'shared(N,a,sum) default(shared)'),
                              ('shared(N,a,sum)', 'shared(N,a) shared(sum)'),
                              ('#pragma omp barrier', ''), ('  int i,OMPID,Nthrds;', '#pragma omp flush'),
                              ('i+=Nthrds', 'i++'), ('i=OMPID', 'i=OMPID+1'), ('i=0; i<N', 'i=1; i<N'),
                              ('reduction(+:sum)', ''), ('reduction(+:sum)', 'reduction(*:sum)'),
                              ('schedule(static,2)', 'schedule(dynamic,2)'),
                              ('OMPID = omp_get_thread_num();', ''), ('      a[i] =', 'MPI_Barrier(comm); a[i] ='),
                              ('MPI_DOUBLE', 'MPI_INT'), ('8, NULL', '8, 0'), ('!= NULL', ''),
                              ('#define measure_time 0', '#define measure_time 1')):
            self.stops(original=replaced(ORIGINAL, before, after))

    def test_a_block_may_have_a_local_with_the_name_of_a_shared_one(self):
        before = '        sum += *a.offset(0 '
        own = '        { let mut N: ::core::ffi::c_int = 0; N += 1; }\n' + before
        restored(text=replaced(GENERATED, before, own))
        self.stops(text=replaced(GENERATED, before, own.replace('}', '} N += 1;')))

    def test_another_text_stops_it(self):
        for before, after in (("'port_c_scope_10: {", '{'), ('while i < N {\n                \'port_c_scope_12',
                                                             'while i <= N {\n                \'port_c_scope_12'),
                              ('i += Nthrds;', 'i += 1;'), ('i = OMPID;', 'i = 0;'),
                              ('        sum += *a.offset(0 ', '        N += 1; sum += *a.offset(0 '),
                              ('i += 1;', 'i += 2;'), ('i += 1;', 'i += 1; i += 1;'),
                              ('sum = Port_omp_sum + sum;', ''), ('Nthrds = omp_get_num_threads();', ''),
                              ('ompi_mpi_double', 'ompi_mpi_int'), ('!fp.is_null()', 'fp.is_null()'),
                              ('8, ::core::ptr::null_mut::<::core::ffi::c_char>()', '8, a'), ('const NULL:', 'const NIL:'),
                              ('N == 0 as ::core::ffi::c_int && ', ''), ('dtime(&raw mut stime);', 'dtime(&raw mut etime);'),
                              ('measure_time: ::core::ffi::c_int = 0', 'measure_time: ::core::ffi::c_int = 1')):
            self.stops(text=replaced(GENERATED, before, after))


class Words(unittest.TestCase):
    def test_an_expression_of_the_frontend_reads_as_the_C_one(self):
        rust = ('(OMPID + 1 as ::core::ffi::c_int) * *(*CGlobals::EindB.offset(n1 as isize)).offset(\n (2 as '
                '::core::ffi::c_int * m) as isize,\n) / Nthrds')
        self.assertEqual(c_spelling(rust), plain('(OMPID+1)*EindB[n1][2*m]/Nthrds'))
        self.assertEqual(c_spelling('(i * n) as ::core::ffi::c_long'), plain('( i*n )'))
        self.assertNotEqual(plain('a-(b-c)'), plain('a-b-c'))

    def test_a_shared_local_is_used_through_its_pointer(self):
        text = 'k = k + 1; s[k] = f(k, b"k"); g(&raw mut k); p.k = k;'
        self.assertEqual(through_pointer(text, 'k'),
                         '(*k) = (*k) + 1; s[(*k)] = f(*k, b"k"); g(&raw mut *k); p.k = *k;')
        self.assertEqual(through_pointer('sum[i] += k; k = 0;', 'sum', bare=True), '(*sum)[i] += k; k = 0;')
        self.assertEqual(through_pointer('sum[i] += k; k = 0;', 'k', 'q', bare=True), 'sum[i] += *q; *q = 0;')
        with self.assertRaises(AssertionError):
            through_pointer('f(b"k");', 'k')

    def test_what_a_comparison_tests(self):
        self.assertEqual(tested_call('if ((fp = fopen(name,"r"))'), 'fp')
        self.assertEqual(tested_call('if (strstr(a, f(b))'), 'strstr(')

    def test_a_team_and_its_condition(self):
        self.assertEqual(team('x();', ['let mut i: c_int = 0;']),
                         'crate::port_openmp::parallel(&|| {\nlet mut i: c_int = 0;\nx();\n});')
        self.assertIn('port_parallel_if(n > 1, &|| {', team('x();', condition='n > 1'))
        with self.assertRaises(AssertionError):
            serialized('x(); x();', r'x\(\);')


if __name__ == '__main__':
    unittest.main()
