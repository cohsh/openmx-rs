"""Generate original-name input/entry Rust bodies using the existing frontend.

Generation and name/scope correspondence are development steps, not numerical
or whole-program acceptance. All source preparation and builds run in the
scheduler allocation. The pinned original is never modified.
"""
from importlib import import_module
from pathlib import Path
import json
import re
import shlex
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from source_text import original_inventory, place, position, walk
import complex_lowering
import omp_reduction
from abc_col_connect import UNITS as ABC_COL
from command_archive import sha
from reference_tests_identifiers import UNITS as REFERENCE_TESTS
from site_environment import setting, step_environment, upstream_bytes
from source_variants_identifiers import UNITS as SOURCE_VARIANTS
from unit_connection import (DIFF_GEO_FALLTHROUGH, arguments, binary, module_name, restore_bindings,
                             restore_discarded_results, typed_data)

# Units whose C99 complex arithmetic is lowered with complex_lowering.py.
COMPLEX_ARITHMETIC = ('Band_DFT_Col_CWF', 'Band_DFT_NonCol_CWF', 'Cluster_DFT_NonCol_CWF', 'Cluster_DFT_ON2',
                      'RestartFileDFT')
# Each module supplies extra declarations or a marked copy through prepare_frontend.
# The connectors use the same module to restore the original source constructs.
ADAPTED_UNITS = {'spectrum_utilities_identifiers': ('spectra', 'zero_fermi'),
                 'exx_identifiers': ('ker_cp_decomp', 'ker_cp_decomp2', 'ker_cp_decomp3'),
                 'analysis_identifiers': ('calB', 'Z2FH', 'analysis_cwf_col', 'analysis_cwf_noncol'),
                 'standalone_tools_identifiers': ('check_lead', 'dc'),
                 'Krylov_openmp': ('Krylov',),
                 'abc_col_identifiers': ABC_COL,
                 'source_variants_identifiers': SOURCE_VARIANTS,
                 'reference_tests_identifiers': REFERENCE_TESTS}
# Functions that are declared with a result and never give one (restore_discarded_results).
WITHOUT_RESULT = {'diff_geo': DIFF_GEO_FALLTHROUGH,
                  **dict.fromkeys(ABC_COL[2:], ('rval', 'rval_gg'))}


class Frontend:
    """Run the translator and its C fixtures with the same Clang AST and lowering rules."""

    def __init__(self, out, env):
        self.out, self.env = out, env

    def execute(self, *command):
        result = subprocess.run(command, cwd=self.out, env=self.env, stdin=subprocess.DEVNULL, capture_output=True)
        if result.returncode:
            raise RuntimeError(f'{Path(command[0]).name} failed: {result.stderr[-2000:]!r}')
        return result.stdout.decode(), result.stderr.decode()

    def syntax(self, path, flags, *, lowered=False):
        stdout, _ = self.execute(self.env['CLANG_PATH'], *flags, '-fsyntax-only', '-Xclang', '-ast-dump=json', path)
        tree = json.loads(stdout)
        if lowered:
            residual = complex_lowering.residual(tree)
            if residual:
                raise ValueError(f'Unlowered complex expressions: {residual[:20]}')
        return tree

    def lower_complex(self, source, flags, data, folder):
        copy, report = complex_lowering.lower(self.syntax(source, flags), data)
        (folder / 'complex-lowering.json').write_text(json.dumps(report, indent=1) + '\n')
        return copy, report


def main():
    args = arguments(
        __doc__,
        ('--source-directory', dict(type=Path, default=Path('source'),
            help='Original relative source directory; preserve the source stem for parallel versions.')),
        ('--serial-openmp', dict(action='store_true',
            help='Explicit one-worker profile; connection must reject multiple workers.')),
        ('--implicit-int', dict(action='store_true',
            help='Accept original pre-C99 implicit int without editing the fixed source.')),
        ('--define', dict(action='append', default=[], metavar='NAME[=VALUE]',
            help='Pass an explicit preprocessor definition to the original frontend; repeat for multiple definitions.')),
        ('units', dict(nargs='+')), generation=False)
    assert len(args.units) == len(set(args.units))
    assert not args.source_directory.is_absolute() and '..' not in args.source_directory.parts
    assert all(re.fullmatch(r'[A-Za-z_]\w*(?:=[^\0\r\n]*)?', value) for value in args.define)
    out = args.output
    out.mkdir(parents=True, exist_ok=False)
    tool, parser = binary('c2rust', args.runs), binary('binding-parser-v4', args.runs)
    env = step_environment(args.runs)
    fftw = setting('OPENMX_FFTW').resolve(strict=True)
    if not (fftw / 'include/fftw3.h').is_file():
        raise ValueError('expected include/fftw3.h in OPENMX_FFTW')

    frontend = Frontend(out, env)
    execute = frontend.execute

    def inventory(path):
        """What the binding parser finds in a Rust file."""
        return json.loads(execute(parser, path)[0])[0]

    includes = shlex.split(execute('mpicc', '--showme:compile')[0])
    openmp = [] if args.serial_openmp else ['-fopenmp', '-fopenmp-version=45']
    flags = ['-std=gnu11', '-O0', '-fcommon', '-Wno-implicit-function-declaration', *openmp, *includes,
             '-I' + str(args.reference / 'source'),
             '-I' + str(args.reference / 'source/elpa-2018.05.001'), f'-I{fftw}/include']
    flags.extend('-D'+value for value in args.define)
    if args.implicit_int:
        flags.append('-Wno-implicit-int')
    rows = []
    try:
        for name in args.units:
            assert re.fullmatch(r'\w[\w.-]*', name)
            original_relativepath = (args.source_directory / (name + '.c')).as_posix()
            source = args.reference / original_relativepath
            data = upstream_bytes(args.reference, original_relativepath)
            folder = out / name
            folder.mkdir()
            row = {'name': name, 'original_sha256': sha(data), 'status': 'started'}
            if args.source_directory != Path('source'):
                row['original_relativepath'] = original_relativepath
            row['frontend_defines'] = list(args.define)
            row['serial_openmp_profile'] = args.serial_openmp
            row['original_omp_directives'] = [dict(line=i, text=line.strip()) for i, line in enumerate(data.decode().splitlines(), 1) if line.lstrip().startswith('#pragma omp')]
            rows.append(row)
            try:
                unit_flags = list(flags)
                if name == 'cohp':
                    # The original caller omits these prototypes. C2Rust needs
                    # their actual types; take the declarations verbatim from
                    # the original definition, without adding numerical bodies.
                    prototype_data = upstream_bytes(args.reference, 'source/Tetrahedron_Blochl.c')
                    declarations = []
                    for function in ('OrderE0', 'ATM_Dos'):
                        declaration = re.search(r'(?m)^void\s+'+function+r'\s*\([^)]*\)\s*(?=\{)',
                                                prototype_data.decode())
                        assert declaration, function
                        declarations.append(declaration[0].strip()+';')
                    header = folder / 'Port_Tetrahedron_Blochl_prototypes.h'
                    header.write_text('\n'.join(declarations)+
                                      '\nint Port_cohp_show_flag_marker(void);\n')
                    unit_flags += ['-include', str(header)]
                    row['legacy_implicit_call_prototypes'] = dict(
                        source='source/Tetrahedron_Blochl.c', source_sha256=sha(prototype_data),
                        declarations=declarations, header_sha256=sha(header.read_bytes()),
                        original_caller_unchanged=True)
                row['frontend_flags'] = unit_flags
                translation_source = source
                active_data = data

                def translate(copy):
                    """Give the frontend this copy instead of the original."""
                    nonlocal translation_source, active_data
                    translation_source, active_data = folder / (name + '.c'), copy
                    translation_source.write_bytes(copy)

                for module, units in ADAPTED_UNITS.items():
                    if name in units:
                        helper = import_module(module)
                        # check_lead lacks a declaration of openmx_common.h.
                        reference = [args.reference] if module in ('standalone_tools_identifiers', 'Krylov_openmp') else []
                        adaptation = helper.prepare_frontend(name, data, folder, *reference)
                        unit_flags += adaptation['flags']
                        header, helper = adaptation['header'], Path(helper.__file__)
                        translation_source = adaptation['translation_source'] or source
                        active_data = adaptation['active_data']
                        group = 'reference_tests' if units is REFERENCE_TESTS else 'utility'
                        row[group + '_frontend_adaptation'] = dict(
                            correspondence=adaptation['correspondence'],
                            helper=str(helper), helper_sha256=sha(helper.read_bytes()),
                            header=str(header) if header else None,
                            header_sha256=sha(header.read_bytes()) if header else None,
                            declarations=adaptation['declarations'],
                            translation_copy_sha256=sha(active_data),
                            original_source_unchanged=True)
                if name == 'cohp':
                    # Keep the original constant-false diagnostic branches in
                    # the Rust source. The connector removes this opaque marker
                    # and restores the original show_flag constant and uses;
                    # the marker has no implementation and is never executed.
                    copy, count = re.subn(
                        rb'(?m)^#define[ \t]+show_flag[ \t]+0[ \t]*$',
                        b'#define show_flag Port_cohp_show_flag_marker()', data)
                    assert count == 1
                    translate(copy)
                    row['constant_branch_preservation'] = dict(
                        name='show_flag', value=0, marker='Port_cohp_show_flag_marker',
                        translation_copy_sha256=sha(active_data),
                        restoration_required_before_compilation=True)
                if name == 'diff_geo':
                    from diff_geo_identifiers import translation_copy
                    copy, adaptation = translation_copy(data)
                    translate(copy)
                    row['legacy_no_prototype_call'] = dict(
                        adaptation, translation_copy_sha256=sha(active_data))
                if args.serial_openmp and omp_reduction.PRAGMA.search(data):
                    # One-thread OpenMP reductions combine a private partial sum
                    # into the shared variable (omp_reduction.py); the serial
                    # translation copy keeps that association.
                    assert name not in COMPLEX_ARITHMETIC
                    copy, reductions = omp_reduction.lower(frontend.syntax(source, unit_flags), data)
                    translate(copy)
                    (folder / 'omp-reduction.json').write_text(json.dumps(reductions, indent=1) + '\n')
                    row['openmp_reduction_lowering'] = dict(reductions=reductions['reductions'],
                        translation_copy_sha256=sha(active_data))
                if name in COMPLEX_ARITHMETIC:
                    # C99 complex arithmetic becomes calls with the original
                    # build's rules (complex_lowering.py) in a translation copy;
                    # the fixed reference is never edited.
                    copy, lowering = frontend.lower_complex(source, unit_flags, data, folder)
                    translate(copy)
                    row['language_lowering'] = dict(C99_complex_storage='dcomplex (two binary64 fields)',
                        complex_arithmetic='runtime/source/port_complex.rs helpers with the GCC C99 rules',
                        expressions=len(lowering['expressions']), helpers=lowering['helpers'],
                        products=lowering['products'], type_replacements=lowering['storage_replacements'],
                        translation_copy_sha256=sha(active_data), numerical_verification='pending')
                if name in ('SetPara_DFT', 'Free_Arrays', 'OutData'):
                    # Lower C99 complex representation in a translation copy;
                    # the fixed reference is never edited. Keep all original
                    # declarations, branches, indexing and source identifiers.
                    copy = data.replace(b'double complex', b'dcomplex')
                    if name == 'SetPara_DFT':
                        assert data.count(b'0.0 + 0.0*I') == 1
                        copy = copy.replace(b'0.0 + 0.0*I', b'Complex(0.0,0.0)')
                    if name == 'OutData':
                        for function, field in ((b'creal', b'r'), (b'cimag', b'i')):
                            copy = re.sub(function + rb'\(([^()\r\n]+)\)', lambda m: b'(' + m[1] + b').' + field, copy)
                    translate(copy)
                if name in COMPLEX_ARITHMETIC or name in ('SetPara_DFT', 'Free_Arrays', 'OutData'):
                    layout = folder / 'complex-layout.c'
                    layout.write_text('#include <stdio.h>\n#include <complex.h>\n#include <stddef.h>\n#include "openmx_common.h"\n'
                        '_Static_assert(sizeof(double complex)==sizeof(dcomplex),"complex size");\n'
                        '_Static_assert(_Alignof(double complex)==_Alignof(dcomplex),"complex alignment");\n'
                        '_Static_assert(offsetof(dcomplex,r)==0,"real offset");\n'
                        '_Static_assert(offsetof(dcomplex,i)==sizeof(double),"imaginary offset");\n')
                    execute(env['CLANG_PATH'], *unit_flags, '-fsyntax-only', layout)
                if name in ('SetPara_DFT', 'Free_Arrays', 'OutData'):
                    row['language_lowering'] = dict(C99_complex_storage='dcomplex (two binary64 fields)',
                        literal_zero='Complex(0.0,0.0)' if name == 'SetPara_DFT' else None,
                        component_projections='dcomplex.r/i' if name == 'OutData' else None,
                        type_replacements=data.count(b'double complex'),
                        translation_copy_sha256=sha(active_data), C_layout_static_asserts=True)
                tree = frontend.syntax(translation_source, unit_flags, lowered=name in COMPLEX_ARITHMETIC)
                original = original_inventory(tree, translation_source)
                nodes = {n['id']: n for n in walk(tree) if n.get('id')}
                functions = []
                for fn in original['functions']:
                    bindings = []
                    for binding in fn['bindings']:
                        pos = nodes[binding['clang_decl_id']]['range']['begin']
                        pos = pos.get('expansionLoc', pos.get('spellingLoc', pos))
                        bindings.append(dict(original=binding, source_range_start=place(active_data, pos['offset'])))
                    functions.append(dict(name=fn['name'], bindings=bindings))
                database = folder / 'compile_commands.json'
                database.write_text(json.dumps([dict(directory=str(translation_source.parent), file=str(translation_source),
                    arguments=[env['CLANG_PATH'], *unit_flags, '-c', str(translation_source), '-o', str(folder / 'source.o')])]))
                generated = folder / 'generated'
                _, stderr = execute(tool, 'transpile', '--preserve-unused-functions', '--fail-on-error',
                    '--emit-build-files', '--emit-modules', '--output-dir', generated, database)
                path = generated / 'src' / (module_name(name) + '.rs')
                row['generated_path'] = str(path)
                row['generated_before_sha256'] = sha(path.read_bytes())
                if any(fn['name'] == 'main' for fn in functions):
                    # C2Rust generates an argument wrapper named main and renames the C
                    # entry point to main_0. The executable supplies its own wrapper,
                    # so remove the generated wrapper and restore the original name.
                    shim = next(f for f in inventory(path)['functions'] if f['name'] == 'main')['item_position']
                    text = path.read_text()
                    text = text[:position(text, shim)] + text[position(text, shim, True):]
                    text, count = re.subn(r'\bunsafe fn main_0\b', 'pub unsafe fn main', text)
                    assert count == 1
                    path.write_text(text)
                    row['Rust_entry_shim_removed'] = True
                node_map, events, scopes = typed_data(stderr)
                (folder / 'typed-metadata.json').write_text(json.dumps(dict(nodes=list(node_map.items()), events=events, scopes=scopes)))
                (folder / 'original-bindings.json').write_text(json.dumps(dict(functions=functions)))
                if name == 'spectra':
                    from spectrum_utilities_identifiers import restore_generated_scopes
                    before = path.read_text()
                    text, adaptation = restore_generated_scopes(before, scopes)
                    (folder / 'before-scope-restoration.rs').write_text(before)
                    path.write_text(text)
                    row['utility_source_scope_restoration'] = adaptation
                if name in WITHOUT_RESULT:
                    before = path.read_text()
                    text, adaptation = restore_discarded_results(before, data.decode(), WITHOUT_RESULT[name])
                    (folder / 'before-unused-return-adaptation.rs').write_text(before)
                    path.write_text(text)
                    row['unused_nonvoid_fallthrough'] = adaptation
                details = restore_bindings(inventory, path, translation_source, functions, node_map, events, scopes)
                row.update(status='generated', original_functions=[fn['name'] for fn in functions],
                           details=details, generated_sha256=sha(path.read_bytes()), bytes=path.stat().st_size)
                (folder / 'original-inventory.json').write_text(json.dumps(original))
                print(name, row['status'], row['bytes'], 'unrestored', len(details['unrestored']), flush=True)
            except Exception as error:
                row.update(status='generation-failed', error=repr(error))
                print(name, row['status'], str(error)[:180], flush=True)
            assert source.read_bytes() == data
    finally:
        report = dict(units=rows, frontend_flags=flags, frontend_defines=args.define, numerical_acceptance=False)
        (out / 'generation.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    main()
