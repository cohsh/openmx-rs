"""The steps that every connector shares, and the units that regenerate.py names."""
from pathlib import Path
from types import SimpleNamespace
import json
import re
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from unit_connection import (ELPA_WORKER_ENTRIES, NO_RESULT, PACKAGE, PORT_SHARED_PROGRAM_UNITS, PRIVATE, PROGRAM,
                             STORAGE, Crate, adapted_frontend, add_definitions, check_macros, common_constants,
                             common_extents, connect_functions, connect_globals, connect_mpi_start, connect_native,
                             dropped_scope, failing_boundaries, first_owner, generated_units, module_name, notice, opaque_types,
                             owners_in, program_files, refuse_program_units, require_single_worker, restore_array_macros,
                             restore_common_extents, restore_discarded_results, restore_keyword_names,
                             restore_loop_destinations, restore_prototype_parameters, restore_scope, reused_readers, unused_constants,
                             verify_array_macros, verify_constants)
import abc_col_connect
import abc_col_identifiers
import port_input
import regenerate
import source_variants_identifiers
from site_environment import allocated_step


class AllocationTests(unittest.TestCase):
    def test_slurm_requires_a_step(self):
        self.assertFalse(allocated_step({}, 'node'))
        self.assertFalse(allocated_step({'SLURM_JOB_ID': '1'}, 'node'))
        self.assertFalse(allocated_step({'SLURM_STEP_ID': '0'}, 'node'))
        self.assertTrue(allocated_step({'SLURM_JOB_ID': '1', 'SLURM_STEP_ID': '0'}, 'node'))

    def test_pbs_requires_a_local_allocation(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'nodes'
            job = {'PBS_JOBID': '1', 'PBS_NODEFILE': str(path)}
            self.assertFalse(allocated_step(job, 'node'))
            path.write_text('', encoding='ascii')
            self.assertFalse(allocated_step(job, 'node'))
            path.write_text('first\nnode.example\nnode.example\n', encoding='ascii')
            self.assertFalse(allocated_step({'PBS_NODEFILE': str(path)}, 'node'))
            self.assertFalse(allocated_step({'PBS_JOBID': '1'}, 'node'))
            self.assertFalse(allocated_step(job, 'other'))
            self.assertFalse(allocated_step(job, 'node.other'))
            self.assertTrue(allocated_step(job, 'node'))
            self.assertTrue(allocated_step(job, 'node.example'))
            self.assertTrue(allocated_step(job, 'first.example'))
            path.write_bytes(bytes([255]))
            self.assertFalse(allocated_step(job, 'node'))


def unit(*names):
    """A generated text whose storage namespace holds these globals."""
    return ('fn before() { }' + STORAGE
            + ''.join(f'#[no_mangle]\npub static mut {name}: [::core::ffi::c_int; 2] = [0; 2];\n' for name in names)
            + 'static mut hidden: ::core::ffi::c_int = 0;\n}\n')


class Owners(unittest.TestCase):
    def test_the_first_unit_that_defines_a_global_owns_it(self):
        owners = dict(earlier='src/DFT.rs')
        text, held = connect_globals(unit('earlier', 'shared'), first_owner(owners, 'program/a.rs'))
        self.assertEqual(held, dict(shared=[dict(name='earlier', owner='src/DFT.rs')], own=['shared'], private=[]))
        self.assertIn('unsafe extern "C" { pub(super) static mut earlier: [::core::ffi::c_int; 2]; }', text)
        self.assertIn('#[no_mangle]\npub static mut shared: [::core::ffi::c_int; 2] = [0; 2];', text)
        self.assertIn('\npub(super) static mut hidden: ', text)
        text, held = connect_globals(unit('shared'), first_owner(owners, 'program/b.rs'))
        self.assertEqual(held['shared'], [dict(name='shared', owner='program/a.rs')])
        self.assertNotIn('= [0; 2]', text)
        self.assertEqual(owners, dict(earlier='src/DFT.rs', shared='program/a.rs'))

    def test_a_program_of_its_own_exports_no_symbol(self):
        text, held = connect_globals(unit('Temp'), lambda name: PRIVATE)
        self.assertEqual(held['private'], ['Temp'])
        self.assertNotIn('no_mangle', text)
        self.assertIn('pub static mut Temp: [::core::ffi::c_int; 2] = [0; 2];', text)

    def test_owners_of_written_files(self):
        with tempfile.TemporaryDirectory() as folder:
            paths = [Path(folder) / 'program' / name for name in ('a.rs', 'b.rs')]
            paths[0].parent.mkdir()
            paths[0].write_text(unit('x'))
            paths[1].write_text(unit('x', 'y'))
            self.assertEqual(owners_in(paths), dict(x='program/a.rs', y='program/b.rs'))


class SharedProgramUnits(unittest.TestCase):
    def test_reader_metadata_preserves_ownership_and_target_notes(self):
        readers = reused_readers(Inputtools=dict(users=['dc']))
        self.assertEqual(readers['Inputtools']['path'], PORT_SHARED_PROGRAM_UNITS['Inputtools'])
        self.assertEqual(readers['Inputtools']['users'], ['dc'])
        self.assertEqual(readers['Inputtools']['owned_globals'], [])
        self.assertIn('atomnum', readers['read_scfout']['owned_globals'])
        self.assertNotIn('users', readers['read_scfout'])

    def test_replaced_units_have_no_existing_owner_in_either_folder(self):
        raw, built = program_files()
        raw.remove(PACKAGE / 'runtime/source/src/Dr_RadialF.rs')
        built.remove(PACKAGE / PROGRAM / 'Force.rs')
        built.remove(PACKAGE / PROGRAM / 'Unfolding_Bands.c.rs')
        self.assertEqual(program_files({'Dr_RadialF', 'Force', 'Unfolding_Bands.c'}), [raw, built])

    def test_a_unit_of_the_program_goes_into_no_other_crate(self):
        for folder in ('runtime/postprocess', 'runtime/dos', 'runtime/jx', 'runtime/analysis',
                       'runtime/standalone_tools', 'runtime/kSpin'):
            for name in (*PORT_SHARED_PROGRAM_UNITS, 'Force', 'DFT'):
                with self.assertRaisesRegex(SystemExit, name):
                    refuse_program_units(folder, ['polB', name])
        refuse_program_units(PROGRAM, ['Inputtools', 'Force'])
        refuse_program_units('runtime/postprocess', ['read_scfout', 'bin2txt'])

    def test_a_connector_stops_before_it_writes(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaisesRegex(SystemExit, 'Inputtools'):
                Crate(SimpleNamespace(output=Path(folder)), 'runtime/postprocess', ['Inputtools'])
            self.assertEqual(list(Path(folder).iterdir()), [])


class Steps(unittest.TestCase):
    def test_distributed_matrix_builders_share_the_index_map_and_stores(self):
        from cluster_matrices import (ASSEMBLY, CLUSTER, EXCHANGE, EXCHANGE_SHA256, INDICES, NONCOLLINEAR, UNITS,
                                      VARIANT, checked, definitions)
        from command_archive import file_sha
        from source_text import block_end, function_span, operation_text

        units = {name: (PACKAGE / PROGRAM / f'{name}.rs').read_text() for name in UNITS}
        for name, text in units.items():
            self.assertEqual(text.count(f'fn {INDICES}('), int(name == CLUSTER))
        for name in NONCOLLINEAR:
            body = units[name][slice(*function_span(units[name], name))]
            clear = 'false' if name == VARIANT else 'true'
            self.assertIn('Port_matrix::exchange(', body)
            self.assertIn(f',{clear})', operation_text(body))
            self.assertIn('Some(mpi_commWD)' if '_Band_' in name else 'None', body)
            module = definitions(PACKAGE / PROGRAM / f'{name}.rs')
            self.assertEqual(module.count(f'fn {INDICES}('), 1)
        self.assertEqual(file_sha(PACKAGE / EXCHANGE), EXCHANGE_SHA256)
        cluster = (PACKAGE / EXCHANGE).read_text()
        clear = cluster.index('{', cluster.index('if clear'))
        end = block_end(cluster, clear)
        self.assertIn('dcomplex { r: 0.0, i: 0.0 }', cluster[clear:end])
        self.assertNotIn('Rcv_Hs', cluster[clear:end])
        self.assertIn('Rcv_Hs.offset(', cluster[end:])
        overlap = units['Overlap_Cluster_Ss']
        self.assertIn('Hamiltonian_Cluster_Hs(OLP0,Ss,MP,myworld1,myworld1)', operation_text(overlap))
        name = 'Hamiltonian_Cluster_Hs'
        with self.assertRaisesRegex(AssertionError, 'Review changed operations'):
            checked(units[name].replace('spin == myworld1', 'spin != myworld1'), name, ASSEMBLY[name])

    def test_changed_matrix_provider_is_a_unit_declaration_failure(self):
        from cluster_matrices import CLUSTER, INDICES, definitions

        with tempfile.TemporaryDirectory(dir=Path.home()) as folder:
            consumer = Path(folder) / 'Overlap_Band_NC_Ss2.rs'
            consumer.write_text(f'fn overlap() {{ super::{CLUSTER}::Port_matrix::exchange(); }}')
            owner = consumer.with_name(CLUSTER + '.rs')
            owner.write_text(f'unsafe extern "C" fn {INDICES}() {{}}')
            with self.assertRaisesRegex(ValueError, INDICES):
                definitions(consumer)

    def test_notice_keeps_the_original_text(self):
        self.assertEqual(notice('source/a.c', '/***\n  A.c\n***/\nint a;'),
                         '// Original source: source/a.c.\n// /***\n//   A.c\n// ***/\n#![allow(clippy::missing_safety_doc)]\n')
        self.assertEqual(notice('source/a.c', 'int a;', lints=('unused_must_use',)),
                         '// Original source: source/a.c.\n\n#![allow(clippy::missing_safety_doc, unused_must_use)]\n')

    def test_incomplete_types_get_no_value(self):
        text, names = opaque_types('pub type Port_s;\npub type size_t = u64;\n')
        self.assertEqual(names, ['Port_s'])
        self.assertEqual(text, 'pub type size_t = u64;\n\n#[repr(C)]pub struct Port_s{_private:[u8;0]}\n')

    def test_parameters_get_the_spelling_of_one_original_declaration(self):
        text = 'extern "C" {\n    fn f(n_0: c_int, na_rows2_2: c_int, type_1: c_int);\n    fn g(n_0: c_int);\n}\n'
        text, restored = restore_prototype_parameters(text, {'f': {('n', 'na_rows2_2', 'type')}, 'g': {('m',)}})
        self.assertEqual(text, 'extern "C" {\n    fn f(n: c_int, na_rows2_2: c_int, r#type: c_int);\n    fn g(n_0: c_int);\n}\n')
        self.assertEqual([row['generated'] for row in restored], ['n_0', 'type_1'])

    def test_keywords_become_raw_names(self):
        self.assertEqual(restore_keyword_names('(*p).fn_0 = 1; in_0 = 2;', 'char fn[3]; int in_0; int in;'),
                         ('(*p).r#fn = 1; in_0 = 2;', [dict(generated='fn_0', original='r#fn')]))

    def test_only_named_functions_stay_symbols(self):
        text = '#[no_mangle]\npub unsafe extern "C" fn {}() {{ }}\n'
        both, private = connect_functions(text.format('a') + text.format('b'), ['a', 'b'], exported=['b'])
        self.assertEqual((both.count('#[no_mangle]'), private), (1, ['a']))
        with self.assertRaises(AssertionError):
            connect_functions(text.format('c'), ['a'])

    def test_native_functions_by_unit(self):
        text = '    fn dtime(t: *mut f64);\n    fn pow(x: f64, y: f64) -> f64;\n'
        self.assertEqual(connect_native(text, 'Force').count('link_name'), 1)
        self.assertIn('#[link_name = "port_Set_XC_Grid_pow"]', connect_native(text, 'Set_XC_Grid'))
        shared = connect_native('    fn free(p: *mut c_void);\n    fn exit(n: c_int);\n', 'malloc_multidimarray')
        self.assertEqual(shared, '    #[cfg_attr(port_system_boundary, link_name = "port_free")]\n'
                                 '    fn free(p: *mut c_void);\n    fn exit(n: c_int);\n')

    def test_solver_copies_only_the_active_matrix(self):
        from connect_program import eigen_active_block

        def copy(src, dest, label):
            return f"""'port_c_scope_{label}: {{
                i = 0 as ::core::ffi::c_int;
                while i < n + 1 as ::core::ffi::c_int {{
                    {{ {{ j = 0 as ::core::ffi::c_int;
                        while j < n + 1 as ::core::ffi::c_int {{
                            {{ *(*{dest}.offset(i as isize)).offset(j as isize) =
                                *(*{src}.offset(i as isize)).offset(j as isize); }}
                            j += 1;
                        }} }} }}
                    i += 1;
                }}
            }}"""
        src = 'unsafe extern "C" fn Eigen_lapack() {' + copy('a', 'b', 3)
        src += 'loop {' + copy('b', 'a', 5) + ' solve(); } }'
        result = eigen_active_block(src)
        self.assertEqual(result.count('port_copy_square('), 2)
        self.assertLess(result.index('(a, b, n)'), result.index('loop'))
        self.assertLess(result.index('(b, a, n)'), result.index('solve()'))
        self.assertNotIn('.offset(', result)
        with self.assertRaises(AssertionError):
            eigen_active_block(src.replace('j += 1', 'j += 2', 1))

    def test_only_scalar_callers_bind_the_bounded_fermi_entry(self):
        from connect_program import bind_scalar_fermi

        declaration = 'extern "C" {\n    fn FermiFunc(x: f64, spin: i32, orb: i32, index: *mut i32, popn: *mut f64) -> f64;\n}\n'
        calls = 'FermiFunc(x, spin, k, &raw mut k, &raw mut x); FermiFunc_NC(x, k);'
        original = declaration + calls
        self.assertEqual(bind_scalar_fermi(original), original.replace('FermiFunc(', 'port_FermiFunc_scalar('))
        self.assertEqual(bind_scalar_fermi(declaration), declaration)
        with self.assertRaises(AssertionError):
            bind_scalar_fermi(original.replace('&raw mut k', 'indices'))
        for unit, calls in [('Band_DFT_Col', 6), ('Band_DFT_Col_DMmu', 7), ('Band_DFT_Dosout', 4),
                            ('Cluster_DFT_Col', 3), ('Cluster_DFT_Col_DMmu', 3), ('Cluster_DFT_Col_LNO', 2)]:
            actual = (PACKAGE / PROGRAM / f'{unit}.rs').read_text()
            self.assertEqual(actual.count('port_FermiFunc_scalar('), calls + 1)
            self.assertNotIn('FermiFunc(', actual)

    def test_cluster_lno_stores_both_spins_only_on_the_atom_owner(self):
        from source_text import block_end, function_span, operation_text

        text = (PACKAGE / PROGRAM / 'Cluster_DFT_Col_LNO.rs').read_text()
        body = text[slice(*function_span(text, 'Calc_DM_Cluster_collinear_LNO'))]
        definition, local, received = body.split('Port_store_LNO_density!();')
        start = definition.index('{', definition.index('macro_rules! Port_store_LNO_density'))
        store = definition[start:block_end(definition, start)]
        self.assertIn('for GA_AN in 1..=CGlobals::atomnum', store)
        self.assertIn('let Port_owned = myid0 == ID;', store)
        copy, transform = [m.end() - 1 for m in re.finditer(r'if Port_owned \{', store)]
        self.assertIn('foriin0..tnoA{forjin0..tnoB{ifPort_owned', operation_text(store[:copy]))
        self.assertEqual(operation_text(store[block_end(store, copy):transform]), 'p+=1;}}ifPort_owned')
        self.assertEqual(operation_text(store).count('p+=1;'), 1)
        owned = operation_text(store[transform:block_end(store, transform)])
        packed = operation_text(store[copy:block_end(store, copy)])
        for matrix in ('CDM', 'EDM'):
            self.assertIn(f'{matrix}_LNO.offset((i*tnoB+j)asisize)', packed)
            self.assertIn(f'{matrix}.offset(spinasisize)', owned)
            self.assertEqual(operation_text(body).count(f'{matrix}.offset('), 1)
        self.assertEqual(owned.count('CGlobals::LNO_coes'), 4)
        self.assertEqual(body.count('CGlobals::LNO_coes'), 4)
        self.assertEqual(re.findall(r'for ([ijk]) in 0\.\.(tno[AB]0?) ', store[transform:]),
                         [('i', 'tnoA0'), ('j', 'tnoB'), ('k', 'tnoA'),
                          ('i', 'tnoA0'), ('j', 'tnoB0'), ('k', 'tnoB')])
        self.assertEqual(local.count('MPI_Bcast('), 2)
        for world in (0, 1):
            self.assertRegex(local, rf'if myworld1 == {world} as ::core::ffi::c_int \{{\s+spin = {1-world} as ')
        self.assertNotIn('MPI_Bcast(', received)

    def test_a_main_that_runs_elpa_threads_starts_mpi_for_them(self):
        text = '    fn MPI_Init(argc: *mut c_int) -> c_int;\n    fn {}(n: c_int) -> f64;\n'
        for entry in ELPA_WORKER_ENTRIES:
            self.assertEqual(connect_mpi_start(text.format(entry)),
                             '    #[link_name = "port_MPI_Init"]\n' + text.format(entry))
        self.assertEqual(connect_mpi_start(text.format('read_scfout')), text.format('read_scfout'))

    def test_boundaries_say_what_is_not_ported(self):
        text = require_single_worker('#[no_mangle]\npub unsafe extern "C" fn a(mut n: c_int) -> c_int {\n0 }\n', 'a')
        self.assertIn('-> c_int {\ncrate::port_boundary::port_require_single_worker("a");\n0 }', text)
        text = failing_boundaries('extern "C" {\n    fn missing(n: c_int) -> f64;\n    fn exit(n: c_int);\n}\n', {'missing'})
        self.assertIn('pub unsafe extern "C" fn missing(n: c_int) -> f64{crate::port_boundary::Port_unported('
                      '"unported original function: missing")}', text)
        self.assertNotIn('fn exit(n: c_int){', text)

    def test_the_product_stops_in_one_place_and_starts_mpi_in_one(self):
        stops, starts = [], {}
        for path in (PACKAGE / 'runtime').rglob('*.rs'):
            text = path.read_text()
            self.assertNotRegex(text, r'\bexit\s*\(\s*78\s*\)', str(path))
            stops.extend([path] * text.count('exit(PORT_UNPORTED_STATUS)'))
            if 'fn MPI_Init(' in text:
                starts[path.stem] = re.search(r'(?:#\[link_name = "(\w+)"\]\s+)?fn MPI_Init\(', text)[1]
        self.assertEqual(stops, [PACKAGE / 'runtime/port_boundary.rs'])
        self.assertIn('jx', starts)  # one of those that run no ELPA thread and keep MPI_Init
        self.assertEqual({name: symbol for name, symbol in starts.items() if symbol},
                         dict(dict.fromkeys(('openmx', 'example_openmx_api', 'elpa_col', 'elpa_noncol'), 'port_MPI_Init'),
                              example_openmx_api_f08='port_MPI_Init_f08'))

    def test_jumps_name_their_loop(self):
        text = 'pub unsafe fn f() { while a { { if b { break; } } } \'kept: loop { { continue; } } }'
        text, records = restore_loop_destinations(text, 'port_')
        self.assertEqual(text, 'pub unsafe fn f() { \'port_f_0: while a { { if b { break \'port_f_0; } } } '
                               '\'kept: loop { { continue \'kept; } } }')
        self.assertEqual([row['target'] for row in records], ['port_f_0', 'kept'])
        text, _ = restore_loop_destinations('unsafe fn f() { let mut r#loop: c_int = 0; while r#loop < 1 { break; } }', '')
        self.assertEqual(text, 'unsafe fn f() { let mut r#loop: c_int = 0; \'f_1: while r#loop < 1 { break \'f_1; } }')

    def test_a_block_gets_its_braces_back(self):
        text = 'pub unsafe fn f() { while a { i = 1; if b { continue; } i += 1; } while a { while c { } break; } }'
        self.assertEqual(restore_scope(text, 'f', r'while a \{(?= i)', 7, ('port_f', 'continue', 1), 'i += 1;'),
                         "pub unsafe fn f() { 'port_f: while a {\n'port_c_scope_7: { i = 1; if b { continue 'port_f; } }\n"
                         'i += 1; } while a { while c { } break; } }')
        self.assertEqual(restore_scope(text, 'f', r'while a \{(?= while)', 8, ('port_g', 'break', 1)).count(
                         "'port_g: while a {\n'port_c_scope_8: { while c { } break 'port_g; }\n} }"), 1)
        # Restore the scope in the enclosing block after the nested block in the matched prefix closes.
        self.assertIn("loop { if g() { break; }\n'port_c_scope_9: { h(); }\n}",
                      restore_scope('unsafe fn f() { loop { if g() { break; } h(); } }', 'f', r'loop \{ if g\(\) \{ break; \}', 9))
        inner = 'unsafe fn f() { while a { while c { break; } } }'
        for text, head, jump, step in ((text, r'while a \{', None, ''), (text, r'while a \{(?= i)', ('l', 'continue', 2), ''),
                                       (text, r'while a \{(?= i)', ('l', 'break', 1), ''), (inner, 'while a \\{', ('l', 'break', 1), ''),
                                       (text, r'while a \{(?= i)', ('l', 'continue', 1), 'i = 1;')):
            with self.assertRaises(AssertionError):
                restore_scope(text, 'f', head, 7, jump, step)

    def test_a_loop_must_end_its_original_scope(self):
        loop = "f(); 'port_c_scope_7: { i = 0; while i < n { 'port_c_scope_9: { g('{'); } i += 1; } } 'port_c_scope_70: { }"
        head = r'while i < n \{'
        self.assertIn("while i < n {\n'port_c_scope_8: { 'port_c_scope_9: { g('{'); } }\ni += 1; }",
                      restore_scope(loop, 7, head, 8, step='i += 1;'))
        for text, scope, pattern in ((loop, 6, head), (loop * 2, 7, head), (loop, 7, r'while i < m \{'),
                                     (loop.replace('} } ', '} f(); } '), 7, head)):
            with self.assertRaises(AssertionError):
                restore_scope(text, scope, pattern, 8)

    def test_a_for_increment_in_the_else_of_an_exiting_branch(self):
        raw = 'i = 1; while i <= n { if ok { break; } else { i += 1; } }'

        def restore(text, step='i += 1;'):
            text = restore_scope(text, None, r'i = 1; while i <= n \{', 1, around=True)
            text = restore_scope(text, 1, r'while i <= n \{', 2, step=step, exit_arm=r'\bbreak;', separate_lines=True)
            return restore_scope(text, 2, r'if ok \{', 3, (1, 'break', 1))

        compact = raw.replace('i += 1;', 'i+=1;')
        self.assertEqual(restore(compact), "\n'port_c_scope_1: {i = 1; while i <= n {\n'port_c_scope_2: {\n if ok {"
                                           "\n'port_c_scope_3: { break 'port_c_scope_1; }\n}\n}\ni += 1;\n}}\n")
        self.assertTrue(restore(compact, re.compile(r'\bi\+=1;')).endswith("}\n\n}\ni+=1; }}\n"))
        for broken in (raw.replace('break;', 'break; f();'), raw.replace('break;', 'break; break;'),
                       raw.replace('i += 1;', 'i += 2;'), raw.replace('+=', '+ ='), raw.replace('else', '')):
            with self.assertRaises(AssertionError):
                restore(broken)

    def test_a_lowered_guard_precedes_the_original_body(self):
        text = 'unsafe fn f() { loop { c = g(); if eof { h(); break; } k(); } }'
        guard = r'if eof \{'
        self.assertIn("break; }\n'port_c_scope_5: {\n k(); \n}\n}",
                      restore_scope(text, 'f', r'loop \{', 5, guard=guard, separate_lines=True))
        with self.assertRaises(AssertionError):
            restore_scope(text.replace('if eof', 'if bad'), 'f', r'loop \{', 5, guard=guard)

    def test_the_scope_that_the_frontend_left_out(self):
        row = lambda local, function='f', found=(1,): dict(function=function, binding=dict(original=local),
                                                           expected_original_scope_ids=[1, 5],
                                                           actual_original_scope_ids=list(found))
        self.assertEqual(dropped_scope([row('t'), row('s')], 'f', 's', 't'), 5)
        for rows, function in (([row('s')], 'f'), ([row('s'), row('t', 'g')], 'f'), ([row('s'), row('t')], 'g'),
                               ([row('s'), row('t', found=())], 'f')):
            with self.assertRaises(AssertionError):
                dropped_scope(rows, function, 's', 't')

    def test_a_result_that_no_caller_takes(self):
        source = 'double f(void);\nvoid g() { f(); if (a) f(); }\ndouble f() { h(); }\n'
        caller = 'unsafe fn g() { f(); if a { f(); } }\n'
        text = caller + '#[no_mangle]\npub unsafe extern "C" fn f() -> c_double {\n    h();\n' + NO_RESULT + '\n}\n'
        made, record = restore_discarded_results(text, source, ['f'])
        self.assertEqual(made, caller + '#[no_mangle]\npub unsafe extern "C" fn f() -> ::core::mem::MaybeUninit<c_double> {\n    h();\n'
                               '    // Every original caller discards this non-void fallthrough result.\n'
                               '    ::core::mem::MaybeUninit::uninit()\n}\n')
        self.assertEqual(record['f']['original_calls'], 2)
        made, _ = restore_discarded_results(text.replace('if a { f(); }', ''), source.replace('if (a) f();', ''), ['f'])
        self.assertIn('// The original caller discards', made)
        for broken in (text.replace('h();', 'return 1.0;'), text.replace(NO_RESULT, '    0.0'), text.replace('f();', '', 1),
                       text + text[len(caller):].replace('fn f', 'fn other')):
            with self.assertRaises(AssertionError):
                restore_discarded_results(broken, source, ['f'])

    def test_diff_geo_requires_the_original_statement_call_on_both_sides(self):
        for name in port_input.WITHOUT_RESULT['diff_geo']:
            call = name + '();'
            source = f'double {name}(); void g() {{ {call} }} double {name}() {{ h(); }}'
            text = (f'unsafe fn g() {{ {call} }}\npub unsafe extern "C" fn {name}() -> ::core::ffi::c_double {{\n'
                    '    h();\n' + NO_RESULT + '\n}\n')
            self.assertEqual(restore_discarded_results(text, source, [name])[1][name]['original_calls'], 1)
            for change in ('', 'x = ' + call, 'return ' + call, name + '(1);', name + '() + 1;', call * 2):
                c = source.replace('{ ' + call, '{ ' + change)
                rust = text.replace(call, change)
                for before, original in ((text, c), (rust, source), (rust, c)):
                    with self.subTest(name=name, change=change), self.assertRaises(AssertionError):
                        restore_discarded_results(before, original, [name])
            with self.assertRaises(AssertionError):
                restore_discarded_results(text, source.replace('h();', 'return 1;'), [name])
            with self.assertRaises(AssertionError):
                restore_discarded_results(text, source.replace('{ ' + call, '{ for (; ' + call + ' ) {}'), [name])


class AbcCol(unittest.TestCase):
    TYPEDEF = 'int a;\n' + abc_col_identifiers.TYPEDEF + '\n'

    def test_the_generator_uses_the_connector_versions(self):
        versions = abc_col_connect.UNITS
        self.assertIs(port_input.ADAPTED_UNITS['abc_col_identifiers'], versions)
        self.assertEqual([name for name in versions if name in port_input.WITHOUT_RESULT], list(versions[2:]))

    def test_rval_calls_can_have_arguments_and_repeat(self):
        caller = 'g() { rval(next(i)); rval(j); }\n'
        source = 'dcomplex rval(int i); void ' + caller + 'dcomplex rval(int i) { h(); }'
        text = 'unsafe fn ' + caller + 'unsafe fn rval(i: c_int) -> dcomplex {\n    h();\n' + NO_RESULT + '\n}\n'
        self.assertEqual(restore_discarded_results(text, source, ['rval'])[1]['rval']['original_calls'], 2)
        with self.assertRaises(AssertionError):
            restore_discarded_results(text.replace('rval(j);', 'x = rval(j);'), source, ['rval'])

    def test_markers_stand_for_what_the_frontend_drops(self):
        source = 'void f() { if (0){ g(); } if (measure_time) h(); exit(0); g(); } /* exit(0); g(); */ void k() { exit(0); }\n'
        copy, uses = abc_col_identifiers.marked(source)
        self.assertEqual(list(uses.values()), [1, 1, 1])
        self.assertEqual(copy, 'void f() { if (Port_abc_col_if0_marker()){ g(); } if (Port_abc_col_measure_time_marker()) h(); '
                               'Port_abc_col_exit_marker(0); g(); } /* exit(0); g(); */ void k() { exit(0); }\n')
        rust = ('extern "C" {\n    fn Port_abc_col_exit_marker(_: ::core::ffi::c_int);\n'
                '    fn Port_abc_col_if0_marker() -> ::core::ffi::c_int;\n'
                '    fn Port_abc_col_measure_time_marker() -> ::core::ffi::c_int;\n}\n'
                'if Port_abc_col_if0_marker() != 0 { } if Port_abc_col_measure_time_marker() != 0 { }\n'
                'Port_abc_col_exit_marker(0 as ::core::ffi::c_int);')
        self.assertEqual(abc_col_identifiers.restore_markers(rust, source)[0],
                         'extern "C" {\n}\nif 0 as ::core::ffi::c_int != 0 { } if measure_time != 0 { }\n'
                         'exit(0 as ::core::ffi::c_int);')
        with self.assertRaises(AssertionError):
            abc_col_identifiers.restore_markers(rust, source.replace('exit(0); g(); }', 'exit(0); }'))

    def test_the_copy_declares_what_the_original_calls_undeclared(self):
        with tempfile.TemporaryDirectory() as folder:
            made = abc_col_identifiers.prepare_frontend('abc_col-v1', self.TYPEDEF.encode(), Path(folder))
            first, second = made['active_data'].decode().splitlines()
            self.assertEqual(first, 'int a;')
            self.assertTrue(second.startswith(abc_col_identifiers.TYPEDEF + ' int zgemm_(') and 'int MPI_Init(' in second)
            self.assertNotIn('marker', second)
            made = abc_col_identifiers.prepare_frontend('abc_col-v5', ('#include "mpi.h"\n' + self.TYPEDEF).encode(), Path(folder))
            self.assertNotIn(b'MPI_Init', made['active_data'])

    def test_index_macro_in_the_order_of_the_original(self):
        source = '#define Aref(i,j,k) ((i)*MatDim*MatDim+(k)*MatDim+(j))\nx = A[Aref(0,m,n+No[spin])]; y = A[Aref(p, n, m)];\n'
        text = ('A.offset((0 as ::core::ffi::c_int * CGlobals::MatDim * CGlobals::MatDim\n + (n + CGlobals::No[spin as usize])'
                ' * CGlobals::MatDim + m) as isize) A.offset((p * CGlobals::MatDim * CGlobals::MatDim + m * CGlobals::MatDim'
                ' + n) as isize)')
        made, uses = abc_col_identifiers.restore_aref(text, source)
        self.assertEqual(made, 'A.offset(Aref!(0 as ::core::ffi::c_int, m, n + CGlobals::No[spin as usize]) as isize) '
                               'A.offset(Aref!(p, n, m) as isize)')
        self.assertEqual(len(uses), 2)
        with self.assertRaises(AssertionError):
            abc_col_identifiers.restore_aref(text.replace('p *', 'q *'), source)

    def test_a_call_that_the_frontend_dropped_is_found(self):
        source = ['void', 'f', '(', ')', '{', 'g', '(', ')', ';', 'if', '(', 'a', ')', 'h', '(', ')', ';', '}']
        text = 'pub unsafe extern "C" fn f() { g(); if a != 0 { h(); } p.offset(1); Some(q); }'
        self.assertEqual(abc_col_identifiers.compare_calls(text, source), 2)
        with self.assertRaises(AssertionError):
            abc_col_identifiers.compare_calls(text.replace('h();', ''), source)


class Constants(unittest.TestCase):
    HEADER = '#define PI 3.1415926535897932384626\n#define YOUSO10 500\n#define fp_bsize 2097152\n'
    C = '#define knum 3\n#define eV2Hartree 27.2113845 /* eV */\nvoid f(void) { char buf[YOUSO10]; g(PI*eV2Hartree, PI); }\n'
    RUST = ('pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;\n'
            'fn f() { let mut buf: [::core::ffi::c_char; 500] = [0; 500]; g(PI * 27.2113845f64, PI); }\n')

    def test_an_original_defines_a_constant_once(self):
        check_macros(self.C, {'knum': 3, 'eV2Hartree': '27.2113845'})
        check_macros('#define BUFSIZE 200\n#define BUFSIZE 4096\n', {'BUFSIZE': 4096})
        for source, values in ((self.C, {'knum': 4}), (self.C, {'PI': '3.14'}), (self.C + '#define knum 3\n', {'knum': 3})):
            with self.assertRaises(AssertionError):
                check_macros(source, values)

    def test_an_unused_constant_is_added_in_the_spelling_of_the_frontend(self):
        self.assertEqual(unused_constants(self.RUST, self.C, {'knum': 3}),
                         ['pub const knum: ::core::ffi::c_int = 3 as ::core::ffi::c_int;'])
        self.assertEqual(unused_constants('', self.HEADER, {'PI': '3.1415926535897932384626'}), [self.RUST.splitlines()[0]])
        for text, values in ((self.RUST, {'eV2Hartree': '27.2113845'}), (self.RUST + 'knum', {'knum': 3})):
            with self.assertRaises(AssertionError):
                unused_constants(text, self.C, values)
        self.assertEqual(add_definitions(self.RUST, ['pub const a: i32 = 1;', 'pub const b: i32 = 2;'], 'pub const PI:'),
                         'pub const a: i32 = 1;\npub const b: i32 = 2;\n' + self.RUST)

    def test_names_that_the_frontend_kept(self):
        self.assertEqual(common_constants(self.RUST, self.C, self.HEADER, 'PI', 'fp_bsize'),
                         {'PI': dict(value='3.1415926535897932384626', original_uses=2, retained_uses=2)})
        for text in (self.RUST.replace(', PI)', ', 3.14)'), self.RUST.replace('8462', '8463'), self.RUST + self.RUST):
            with self.assertRaises(AssertionError):
                common_constants(text, self.C, self.HEADER, 'PI')

    def test_arrays_of_a_size_that_the_header_defines(self):
        extents = common_extents(self.C)
        self.assertEqual(extents, {'YOUSO10': 500})
        text, record = restore_array_macros(self.RUST, self.C, extents, self.HEADER)
        self.assertIn('let mut buf: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];', text)
        verify_constants(text, extents, {'YOUSO10': 2})
        self.assertEqual(verify_array_macros(text, self.C, extents, self.HEADER), record)
        with self.assertRaises(AssertionError):
            restore_array_macros(self.RUST, self.C, extents)
        self.assertEqual(restore_common_extents(self.RUST, self.C, self.HEADER, YOUSO10=({'buf': 1}, 3)), (text, record))
        for expected in (dict(YOUSO10=({'buf': 2}, 3)), dict(YOUSO10=({'buf': 1}, 5)), {}):
            with self.assertRaises(AssertionError):
                restore_common_extents(self.RUST, self.C, self.HEADER, **expected)


class Generation(unittest.TestCase):
    def files(self, folder, *rows):
        paths = []
        for i, row in enumerate(rows):
            paths.append(Path(folder) / f'{i}.json')
            paths[-1].write_text(json.dumps(dict(units=[row])))
        return paths

    def test_exactly_the_named_units_with_all_their_scopes(self):
        good = dict(name='a', status='generated', details=dict(unrestored=[]))
        gap = dict(name='b', status='generated', details=dict(unrestored=['scope']))
        failed = dict(name='c', status='generation-failed', error='why')
        with tempfile.TemporaryDirectory() as folder:
            paths = self.files(folder, good, gap, failed)
            self.assertEqual(list(generated_units(paths, 'abc', gaps='b', failed='c')), ['a', 'b', 'c'])
            for files, names, gaps, failures in ((paths, 'abc', 'b', ''), (paths, 'abc', '', 'c'), (paths[:1], 'ab', '', ''),
                                                 (paths[:2], 'a', 'b', ''), (paths[:1] * 2, 'a', '', '')):
                with self.assertRaises(AssertionError):
                    generated_units(files, names, gaps, failures)

    def test_krylov_uses_vector_declarations_without_the_mmx_header(self):
        from Krylov_openmp import prepare_frontend, share_products

        # A changed loop must fail before a shared product can replace it.
        with self.assertRaisesRegex(AssertionError, 'Review changed Krylov operations'):
            share_products('fn changed() {}')
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)
            source = b'#include <emmintrin.h>\n__m128d v;\n'
            header = ''.join(f'extern __m128d sample{i}(void);\n' for i in range(7)).encode()
            with patch('Krylov_openmp.upstream_bytes', return_value=header):
                result = prepare_frontend('Krylov', source, path, path)
            self.assertEqual(result['active_data'], b'\n__m128d v;\n')
            self.assertIn('vector_size(16)', result['declarations'])
            self.assertEqual(result['declarations'].splitlines()[1:], header.decode().splitlines())

    def test_krylov_preserves_storage_types_and_the_reviewed_helper(self):
        from Krylov_openmp import PRODUCTS, PRODUCTS_SHA256, shared_types
        from command_archive import file_sha

        self.assertEqual(file_sha(PACKAGE / PRODUCTS), PRODUCTS_SHA256)
        source = ('pub const WIDTH: ::core::ffi::c_int = 7;\n'
                  '#[no_mangle] pub(crate) static mut rows: [*mut *mut f64; super::WIDTH as usize] = init();\n')
        self.assertEqual(shared_types(source), {'rows': '[*mut*mutf64;7]'})
        with self.assertRaises(AssertionError):
            shared_types(source + source)

    def test_a_translation_copy_keeps_the_original_lines(self):
        with tempfile.TemporaryDirectory() as folder:
            made = adapted_frontend('a', b'int a;\n', Path(folder), {}, 'int f(void);', b'int f(int);\n')
            self.assertEqual(made['header'].read_text(), 'int f(void);\n')
            self.assertEqual(made['flags'], ['-include', str(made['header'])])
            self.assertEqual(made['translation_source'].read_bytes(), b'int f(int);\n')
            same = adapted_frontend('b', b'int b;\n', Path(folder), {}, None, b'int b;\n')
            self.assertEqual((same['flags'], same['header'], same['translation_source']), ([], None, None))
            with self.assertRaises(AssertionError):
                adapted_frontend('c', b'int c;\n', Path(folder), {}, None, b'\nint c;\n')


class SourceVariants(unittest.TestCase):
    def test_a_stem_that_is_no_identifier(self):
        names = ('Unfolding_Bands.c', 'Occupation_Number_LDA_U-0', 'abc_col-v1', '1d_periodic_well')
        self.assertEqual([module_name(name) for name in names],
                         ['Unfolding_Bands_c', 'Occupation_Number_LDA_U_0', 'abc_col_v1', '1d_periodic_well'])

    def test_the_marker_of_a_constant_leaves_nothing_behind(self):
        original = '#define  Host_ID  0\n#define  measure_time  0\nvoid f() { if (measure_time) g(); }\n'
        text = ('extern "C" {\n    fn g();\n    fn Port_measure_time() -> ::core::ffi::c_int;\n}\n'
                'pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;\n'
                'unsafe extern "C" fn f() {\n    if Port_measure_time() != 0 {\n        g();\n    }\n}\n')
        made = source_variants_identifiers.restore_hidden('TRAN_Band_Col', text, original)
        self.assertNotIn('Port_', made)
        self.assertIn('\npub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;\n', made)
        self.assertIn('if measure_time != 0 {', made)
        with self.assertRaises(AssertionError):  # the frontend dropped one use
            source_variants_identifiers.restore_hidden('TRAN_Band_Col', text, original + 'void h() { if (measure_time) g(); }')

    def test_the_body_of_a_loop_that_a_break_leaves(self):
        text = ("unsafe extern \"C\" fn f() { 'port_c_scope_1: { i = 0; while i < n {\n"
                "if g(i) != 0 { break; }\n'port_c_scope_3: { j = 0; while j < n {\n"
                "let mut x: c_int = j; if g(x) != 0 { h(); break; } else { j += 1; } } } i += 1; } } }")
        expected = ("unsafe extern \"C\" fn f() { 'port_c_scope_1: { i = 0; 'port_f_0: while i < n {\n"
                    "'port_c_scope_2: {\nif g(i) != 0 { break 'port_f_0; }\n"
                    "'port_c_scope_3: { j = 0; 'port_f_1: while j < n {\n"
                    "'port_c_scope_4: {\nlet mut x: c_int = j; if g(x) != 0 { h(); break 'port_f_1; }\n"
                    "}\nj += 1;\n} } \n}\ni += 1;\n} } }")
        for bodies in ({2: 1, 4: 3}, {4: 3, 2: 1}):
            made, jumps = source_variants_identifiers.restore_loop_bodies('f', text, bodies)
            self.assertEqual(made, expected)
            self.assertEqual([jump['target'] for jump in jumps], ['port_f_0', 'port_f_1'])
        with self.assertRaises(AssertionError):
            source_variants_identifiers.restore_loop_bodies('f', text.replace('h(); break;', 'h();'), {4: 3})


class NamedTypes(unittest.TestCase):
    def test_same_header_and_distinct_bodies(self):
        from identifier_audit import RustScan, Ctx
        text = ('struct Pair<T> { left: T } union Slot<U> { raw: U } '
                'enum Value<V> { Wrap { item: V } } trait Read<W> { fn read(w: W); }')
        scan = RustScan(text, lambda _: False, Ctx())
        names = {(name, kind) for name, kind, _, _ in scan.defs}
        self.assertEqual({name for name, kind in names if kind == 'type'}, {'Pair', 'Slot', 'Value', 'Read'})
        self.assertEqual({name for name, kind in names if kind == 'generic'}, set('TUVW'))
        self.assertEqual({name for name, kind in names if kind == 'field'}, {'left', 'raw', 'item'})
        self.assertIn(('Wrap', 'variant'), names)
        self.assertIn(('read', 'fn'), names)


class Targets(unittest.TestCase):
    # The frontend cannot read these three originals.
    PORTED_BY_HAND = ('exx_step1', 'exx_step2', 'Expand_ReCoulomb_Kernel')

    def test_every_unit_of_the_program_crate_is_generated_by_one_target(self):
        paths = []
        for target in regenerate.targets():
            files = [path for _, _, path in target.products()]
            if target.name == 'kSpin':
                # Only the four C sources with two object recipes have two inputs for one Rust file.
                self.assertEqual((len(files), len(set(files))), (18, 14))
                for name in ('BandDispersion', 'FermiLoop', 'GridCalc', 'MulPOnly', 'kSpin'):
                    path = f'runtime/kSpin/{name}.rs'
                    if name != 'kSpin':
                        self.assertEqual(target.units[name], (path, ()))
                    self.assertEqual(target.units['SIGMAEK/' + name], (path, ('--define', 'SIGMAEK')))
                files = set(files)
            paths.extend(files)
        self.assertEqual(len(paths), len(set(paths)))
        self.assertEqual([path for path in paths if not (PACKAGE / path).is_file()], [])
        program = {f'{PROGRAM}/{path.name}' for path in (PACKAGE / PROGRAM).glob('*.rs')}
        by_hand = {f'{PROGRAM}/{name}.rs' for name in self.PORTED_BY_HAND}
        self.assertEqual(program - by_hand, {path for path in paths if path.startswith(PROGRAM + '/')})

    def test_ordered_plan_and_distinct_source_directories(self):
        targets = regenerate.targets()
        requests = list(regenerate.generation_plan(targets))
        self.assertEqual(len(requests), 375)
        self.assertEqual(len({target.units[key][0] for target, key in requests}), 371)
        products = list(regenerate.product_plan(targets))
        self.assertEqual(len(products), 376)
        self.assertEqual(len({path for _, _, _, path in products}), 372)
        mpao = {regenerate.source_of(target.units[key]) for target, key in requests if key == 'mpao'}
        self.assertEqual(mpao, {'source/mpao.c', 'DFT_DATA19/PAO/mpao.c'})

    def test_header_must_match_the_inventory_and_have_its_own_output(self):
        target, = regenerate.chosen(['jx'])
        for source, path in [('source/missing.h', 'runtime/jx/jx_total_mem.rs'), ('source/jx.h', 'runtime/jx/jx.rs')]:
            target.headers = {source: path}
            with self.assertRaises(ValueError):
                list(regenerate.generation_plan([target]))

    def test_jx_header_is_compared_and_installed_without_a_frontend_request(self):
        target, = regenerate.chosen(['jx_total_mem'])
        header, path = 'source/jx_total_mem.h', 'runtime/jx/jx_total_mem.rs'
        self.assertEqual(target.headers, {header: path})
        requests = list(regenerate.generation_plan([target]))
        self.assertEqual(len(requests), 8)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            checkout = root / 'checkout'
            run = SimpleNamespace(output=root, tool=Mock())
            folder = target.folder(root, 'connected')
            (checkout / path).parent.mkdir(parents=True)
            (folder / path).parent.mkdir(parents=True)
            for _, key in requests:
                record = target.folder(root, 'raw') / key / 'generation.json'
                record.parent.mkdir(parents=True)
                record.write_text(json.dumps(dict(units=[dict(status='generated')])))
                (folder / target.units[key][0]).touch()
                (checkout / target.units[key][0]).touch()
            (checkout / path).write_text('old')
            self.assertIn('did not write ' + path, regenerate.Run.connect(run, target))
            (folder / path).write_text('new')
            made = regenerate.Run.connect(run, target)
            (folder / path).with_name('extra.rs').touch()
            self.assertIn('unexpected output', regenerate.Run.connect(run, target))
            changes = {}
            with patch.object(regenerate, 'PACKAGE', checkout):
                rows = list(regenerate.Run.compare(run, target, made, changes))
                self.assertEqual([row['path'] for row in rows if row.get('header') == header], [path])
                self.assertEqual(list(changes), [path])
                self.assertEqual((checkout / path).read_text(), 'old')
                regenerate.install(changes)
                self.assertEqual((checkout / path).read_text(), 'new')

    def test_names_select_groups_and_units(self):
        names = ['kSpin', 'polB', 'abc_col-v3', 'Force', 'Unfolding_Bands.c']
        found = {target.name: target for target in regenerate.chosen(names)}
        self.assertEqual(set(found), {'kSpin', 'analysis', 'abc_col', 'program', 'source_variants'})
        self.assertEqual((list(found['program'].units), found['program'].options), (['Force'], ('--existing-program',)))
        variants = found['source_variants']
        self.assertEqual(len(variants.units), 13)
        self.assertEqual(variants.units['Unfolding_Bands.c'], (f'{PROGRAM}/Unfolding_Bands.c.rs', ()))
        self.assertEqual(variants.units['Band_Dispersion'], ('runtime/kSpin/Band_Dispersion.rs', ()))
        self.assertIs(port_input.ADAPTED_UNITS['source_variants_identifiers'], source_variants_identifiers.UNITS)
        with self.assertRaisesRegex(SystemExit, 'Forces'):
            regenerate.chosen(['Forces'])


if __name__ == '__main__':
    unittest.main()
