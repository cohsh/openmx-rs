"""What every original C unit goes through between the translator's output and its Rust file in a crate.

port_input.py gives the translated text its original names and scopes back (restore_bindings). A connector then
joins the units of one crate (Crate). It holds only what is particular to them: which unit owns a global, the
restorations of single sources, and its own fields of the record. Nothing here is a numerical acceptance.

Where to change what:
- a unit that more than one crate uses: PORT_SHARED_PROGRAM_UNITS and REUSED_UNITS;
- a C function that Rust serves itself: NATIVE_ALIASES and UNIT_ALIASES;
- how a main program starts MPI: ELPA_WORKER_ENTRIES;
- what the product does where something is not ported: require_single_worker() and failing_boundaries();
- a crate of separate executables: Crate.executables(); of units with shared globals: Crate.join() and Crate.finish();
- a constant whose name the frontend loses: ARRAY_MACROS or COMMON_MACROS, and the functions beside
  restore_array_macros().
A new or changed unit also needs its row in regenerate.py, which generates every unit again.
"""
from collections import Counter, defaultdict
from functools import lru_cache
from pathlib import Path
import argparse
import json
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
HELPER = 'tools/source_graph/unit_connection.py'  # this file, as the records name it
sys.path[:0] = [str(HERE), str(HERE.parent)]
import porting_line_progress as lexical
import cluster_matrices
from command_archive import sha
from identifier_audit import C_TOKEN, KEYWORDS, bracket_pairs, c_macros, rust_tokens, strip_c
from site_environment import PACKAGE, binary, check_arguments
from source_text import (FUNCTION, block_end, finish_declaration, function_span, matches, original_tokens, position,
                         replacements, scope_block, substituted, tokens, tokens_pattern)

PROGRAM = 'runtime/source/program'
# Units of the program that other original executables link as well.
PORT_SHARED_PROGRAM_UNITS = {unit: f'{PROGRAM}/{unit}.rs' for unit in ('Inputtools', 'malloc_multidimarray')}
# The units that the crates of the distribution tools use from another crate (reused_unit).
REUSED_UNITS = {'read_scfout': 'runtime/postprocess/read_scfout.rs',
                'Inputtools': PORT_SHARED_PROGRAM_UNITS['Inputtools']}

# C functions that the program crate serves itself, with the name under which runtime/source/native.rs exports them.
NATIVE_ALIASES = {name: 'port_' + name for name in (
    'dtime', 'PrintMemory', 'malloc', 'free', 'fopen', 'fclose', 'fread', 'fwrite',
    'MPI_Barrier', 'MPI_Comm_rank', 'MPI_Comm_size', 'MPI_Bcast')}
# In one unit only: pow keeps the libm calls of the original where LLVM unrolls its integer exponent loops.
UNIT_ALIASES = {'Set_XC_Grid': {'pow': 'port_Set_XC_Grid_pow'}}
# Functions of the program crate that run ELPA2's worker threads, which communicate. A main program of any crate that
# calls one starts MPI with port_MPI_Init of runtime/source/native.rs; MPI_Init promises these threads nothing.
ELPA_WORKER_ENTRIES = {'DFT', 'openmx_api', 'elpa_solve_evp_real_2stage_double_impl_',
                       'elpa_solve_evp_complex_2stage_double_impl_'}

# Macros of openmx_common.h that the restorations of the program's units name, as that header defines them.
COMMON_MACROS = {'YOUSO10': 500, 'fp_bsize': 2097152, 'Supported_MaxL': 4, 'GL_Mesh': 300, 'Host_ID': '0',
                 'PI': '3.1415926535897932384626', 'BohrR': '0.529177249', 'eV2Hartree': '27.2113845',
                 'Threshold_OLP_Eigen': '1.0e-9', 'Shift_K_Point': '1.0e-12', 'MPI_Type_DS_VNA': 'MPI_FLOAT'}
# Macros of its own source that size arrays, for the units without a restorer of their own.
ARRAY_MACROS = {'Inputtools': {'MAXNEST': 14, 'BUFSIZE': 4096, 'SIZE_LOGICAL_DEFAULT': 10}, 'cohp': {'YOUSO10': 500},
                'DosMain': {'YOUSO10': 500, 'fp_bsize': 1048576},
                'OpticalConductivityMain': {'YOUSO10': 500, 'fp_bsize': 1048576},
                'md2axsf': {'strsize': 600}, 'bandgnu13': {'MAXBUF': 1024, 'fp_bsize': 1048576, 'MUNIT': 2}}

# Open MPI's handle macros: the predefined object that the handle points at, and the type of the handle.
MPI_HANDLES = {'MPI_COMM_WORLD': ('ompi_mpi_comm_world', 'MPI_Comm'), 'MPI_INT': ('ompi_mpi_int', 'MPI_Datatype'),
               'MPI_DOUBLE': ('ompi_mpi_double', 'MPI_Datatype'), 'MPI_SUM': ('ompi_mpi_op_sum', 'MPI_Op'),
               'MPI_MIN': ('ompi_mpi_op_min', 'MPI_Op'), 'MPI_MAX': ('ompi_mpi_op_max', 'MPI_Op'),
               'MPI_PROD': ('ompi_mpi_op_prod', 'MPI_Op'), 'MPI_FLOAT': ('ompi_mpi_float', 'MPI_Datatype')}

NULL_DEFINITION = 'pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();'
# printf and fflush(stdout) in one block, as the do-while(0) of the original macro.
PRINTFF_RULES = ('macro_rules! PRINTFF {\n'
                 '    ($($__VA_ARGS__:expr),+ $(,)?) => {{\n'
                 '        printf($($__VA_ARGS__),+);\n'
                 '        fflush(CGlobals::stdout);\n'
                 '    }};\n'
                 '}\n')
# #define MIN(x)  ( ( (x) ) < MIN_VAL ? MIN_VAL : (x) ), which dc.c and two of the abc_col programs define and never use.
MIN_RULES = ('macro_rules! MIN {\n'
             '    ($x:expr) => {\n'
             '        if $x < MIN_VAL {\n'
             '            MIN_VAL\n'
             '        } else {\n'
             '            $x\n'
             '        }\n'
             '    };\n'
             '}\n')
# What the frontend puts at the end of a function that is declared with a result and gives none there.
NO_RESULT = '    panic!("Reached end of non-void function without returning");'
# The two double functions that diff_geo's main calls once each without arguments.
DIFF_GEO_FALLTHROUGH = ('minimize_rmsd', 'minimize_md')

RUST_KEYWORDS = KEYWORDS | {'gen'}
NOT_RAW = {'self', 'Self', 'crate', 'super', '_'}  # these cannot be written r#name
C_TYPE_WORDS = {'int', 'char', 'double', 'float', 'long', 'short', 'unsigned', 'signed', 'void',
                'const', 'struct', 'union', 'enum', 'volatile', 'register', 'restrict'}
NOT_TYPES = {'return', 'else', 'case', 'goto', 'if', 'while', 'for', 'do', 'sizeof', 'switch'}

STORAGE_MODULE = 'pub mod CGlobals {'
STORAGE = '\n// Additional Rust storage namespace; original C variable names/symbols unchanged.\n' + STORAGE_MODULE + '\n'
EXPORTED_STATIC = re.compile(r'#\[no_mangle\]\s+pub(?:\([^)]*\))?\s+static\s+mut\s+(\w+)\s*:')
EXPORTED_FUNCTION = re.compile(r'#\[no_mangle\](?:\s*#\[[\s\S]*?\]|\s*///[^\n]*)*\s*pub\s+unsafe\s+extern\s+"C"\s+fn\s+(\w+)')
FOREIGN_FUNCTION = re.compile(r'(?m)^\s*fn\s+(\w+)\s*\(')
PRIVATE = 'its own program'  # the owner of a global that no other unit of the crate may see as a C symbol
PROBE = ('\n// Rust-only optional test access; original private functions/bodies unchanged.\n'
         '#[cfg(feature = "port-test-probes")]\npub mod port_test_probe;\n')


# Tools and records of a run.

def parsed(parser, path):
    """What a source parser reports about one Rust file."""
    return json.loads(subprocess.check_output([str(parser), str(path)], text=True))


def rustfmt(*paths):
    subprocess.run(['rustfmt', '--edition', '2021', *map(str, paths)], check=True)


def arguments(description, *extra, generation=True):
    """The command line of a generation tool. extra holds (name, options) of what one tool takes besides; without
    generation it does not read the units of port_input.py."""
    parser = argparse.ArgumentParser(description=description, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--reference', type=Path, required=True, help='directory of the pinned upstream files')
    parser.add_argument('--runs', type=Path, required=True, help='directory containing the checked tool receipt')
    if generation:
        parser.add_argument('--generation', type=Path, nargs='+', required=True, help='generation.json of port_input.py')
    parser.add_argument('--output', type=Path, required=True,
                        help='what to write. For a connector it stands for the repository: the units go to their folder '
                             'below it, beside connection.json')
    for name, options in extra:
        parser.add_argument(name, **options)
    args = parser.parse_args()
    check_arguments(args)
    return args


def write_connection(output, **content):
    """Write the record of a connector, and show the names of its units, owners and gaps."""
    (output / 'connection.json').write_text(json.dumps(content, separators=(',', ':')) + '\n')
    print(json.dumps({key: list(value) if isinstance(value, dict) else value for key, value in content.items()}))


# The units that port_input.py generated.

def generated_units(files, names=None, gaps=(), failed=()):
    """Rows of generation.json files by unit: exactly the named units, or all that are there.

    Every one is generated, with all original scopes unless it is in gaps (None: any unit may lack some).
    """
    rows = {}
    for path in files:
        for row in json.loads(path.read_bytes())['units']:
            assert row['name'] not in rows, row['name']
            rows[row['name']] = row
            if row['name'] not in failed:
                assert row['status'] == 'generated', (row['name'], row.get('error'))
                assert gaps is None or row['name'] in gaps or not row['details']['unrestored'], row['name']
    assert rows and (names is None or set(rows) == set(names)), sorted(set(rows) ^ set(names or ()))
    return rows


def module_name(name):
    """The Rust module of an original file stem. C2Rust gives its output for the file this name as well."""
    return re.sub(r'\W', '_', name)


def export_name(unit, function):
    """The name under which the tests call a function that other units also define or that its unit keeps private."""
    return f'Port_{module_name(unit)}_{function}'


def original_path(row):
    return row.get('original_relativepath', 'source/' + row['name'] + '.c')


def original_source(row, reference):
    """The original C file of a unit, still the one that was translated."""
    path = reference / original_path(row)
    assert sha(path.read_bytes()) == row['original_sha256'], path
    return path


def generated_text(row):
    data = Path(row['generated_path']).read_bytes()
    assert sha(data) == row['generated_sha256'], row['generated_path']
    return data.decode()


def typed_tree(row):
    """What the translator reported about the C tree of a unit (typed_data), as port_input.py saved it."""
    return json.loads((Path(row['generated_path']).parents[2] / 'typed-metadata.json').read_bytes())


def typed_nodes(typed):
    """The nodes of a C tree (typed_tree) by their kind and identity."""
    return {tuple(key): node for key, node in typed['nodes']}


def statement(nodes, file, identity, kind=''):
    """The C statement with this identity in the tree: it is of that kind, and stands in the original file whose path
    ends so."""
    node = nodes['stmt', identity]
    found = node['source'], node['kind_debug']
    assert found[0].endswith('/' + file) and found[1].startswith(kind), (identity, found[0], found[1][:40])
    return node


def generation_record(row):
    """The fields that a connection record keeps of a generated unit."""
    return dict(original_sha256=row['original_sha256'], generated_path=row['generated_path'],
                generated_sha256=row['generated_sha256'], original_functions=row['original_functions'],
                original_scope_count=len(row['details']['scope_events']))


def adapted_frontend(name, data, folder, correspondence, declarations, active):
    """Write what the frontend gets beside or instead of an original source: a header that only declares, unless
    declarations is None, and a translation copy when active differs from data. The original stays as it is."""
    header = translation_source = None
    if declarations is not None:
        header = folder / ('Port_' + name + '_declarations.h')
        lines = declarations.rstrip('\n')
        header.write_text(lines and lines + '\n')
    if active != data:
        assert active.count(b'\n') == data.count(b'\n'), 'every original line keeps its number'
        translation_source = folder / (name + '.c')
        translation_source.write_bytes(active)
    return dict(flags=['-include', str(header)] if header else [], header=header, declarations=declarations or '',
                translation_source=translation_source, active_data=active, correspondence=correspondence)


# Steps of a connector.

def program_files(replaced=()):
    """Raw source modules and generated program units in ownership order, excluding the stems being replaced."""
    crate = PACKAGE / PROGRAM
    return [[path for path in sorted(folder.glob('*.rs')) if path.stem not in replaced]
            for folder in (crate.parent / 'src', crate)]


def refuse_program_units(folder, units):
    """A unit of the program has one Rust file, in the program crate. No connector writes it into another crate."""
    if folder != PROGRAM:
        its_own = {path.stem for paths in program_files() for path in paths}
        second = (its_own | set(PORT_SHARED_PROGRAM_UNITS)) & set(units)
        if second:
            raise SystemExit(f'{folder} may not get {", ".join(sorted(second))}: use the unit of runtime/source')


def notice(path, original, condition='', lints=(), blank=True):
    """Head of a unit: where it comes from, and the original notice as comments, with a portable library path."""
    found = re.match(r'\s*(/\*[\s\S]*?\*/)', original)
    lines = ['// Original source: ' + path + condition + '.']
    header = found[1] if found else ''
    if path == 'source/zero_fermi.c':
        directory, = re.findall(r'in a directory, (/[^,\s]+), then compile\.', header)
        assert header.count(directory) == 2 and '-L' + directory in header
        header = header.replace(directory, '$ATLAS_LIB_DIR')
    lines += ['// ' + line for line in header.splitlines()] if header else [''] * blank
    return '\n'.join([*lines, '#![allow(' + ', '.join(('clippy::missing_safety_doc', *lints)) + ')]', ''])


def owners_in(paths):
    """The file that owns each exported global of these files, as folder/name.rs; the first one that defines it."""
    owners = {}
    for path in paths:
        for name in EXPORTED_STATIC.findall(path.read_text()):
            owners.setdefault(name, path.parent.name + '/' + path.name)
    return owners


def first_owner(owners, unit):
    """The owner of a global for connect_globals: the unit that owners names, else this one, which it then names."""
    return lambda name: None if owners.setdefault(name, unit) == unit else owners[name]


def reused_unit(name, **notes):
    """Record of a unit of another crate that a target links, with the globals that it owns there."""
    data = (PACKAGE / REUSED_UNITS[name]).read_bytes()
    return dict(path=REUSED_UNITS[name], sha256=sha(data), owned_globals=EXPORTED_STATIC.findall(data.decode()), **notes)


def reused_readers(**notes):
    """Report both shared readers and check that only read_scfout exports storage."""
    names = ('read_scfout', 'Inputtools')
    assert notes.keys() <= set(names)
    readers = {name: reused_unit(name, **notes.get(name, {})) for name in names}
    assert not readers['Inputtools']['owned_globals']
    return readers


def connect_globals(text, owner):
    """Leave every exported global with one owner.

    owner(name) is None for a global of this unit, PRIVATE for one that keeps its name and storage without a C
    symbol, and else the name of the owner: then only a declaration stays here.
    """
    edits, held = [], dict(shared=[], own=[], private=[])
    for found in EXPORTED_STATIC.finditer(text):
        name, holder, start = found[1], owner(found[1]), text.index('pub', found.start())
        if holder is None:
            held['own'].append(name)
        elif holder == PRIVATE:
            held['private'].append(name)
            edits.append((found.start(), start, text[found.start():start], ''))
        else:
            held['shared'].append(dict(name=name, owner=holder))
            end = finish_declaration(text, found.start())
            typed = re.sub(r'^pub(?:\([^)]*\))?', 'pub(super)', text[start:text.index('=', start)].strip())
            edits.append((found.start(), end, text[found.start():end], 'unsafe extern "C" { ' + typed + '; }'))
    head, marker, tail = replacements(text, edits).partition(STORAGE_MODULE + '\n')
    assert marker and marker not in tail
    # The unit itself reaches every static of its storage namespace.
    tail = re.sub(r'(?:(pub(?:\([^)]*\))?)\s+)?\bstatic\s+mut\b',
                  lambda m: (m[1] or 'pub(super)') + ' static mut', tail)
    return head + marker + tail, held


def opaque_types(text):
    """Incomplete C types, which are only pointed at, become structs without a value."""
    names = re.findall(r'(?m)^\s*pub type (\w+);$', text)
    text = re.sub(r'(?m)^\s*pub type \w+;\n', '', text)
    return text + '\n' + '\n'.join('#[repr(C)]pub struct ' + n + '{_private:[u8;0]}' for n in names) + '\n', names


def split_top(text, separator=','):
    """Split at top-level separators, ignoring (), [] and <> nesting (not ->)."""
    parts, depth, start = [], 0, 0
    for i, c in enumerate(text):
        if c in '([' or (c == '<'):
            depth += 1
        elif c in ')]' or (c == '>' and text[i - 1] != '-'):
            depth -= 1
        elif c == separator and depth == 0:
            parts.append(text[start:i])
            start = i + 1
    parts.append(text[start:])
    return parts


@lru_cache
def original_prototypes(reference):
    """Parameter names of every original C function declaration, by function name."""
    declaration = re.compile(r'(?m)^[ \t]*((?:[A-Za-z_]\w*[ \t\*]+)+)([A-Za-z_]\w*)\s*\(([^;{}]*)\)\s*[;{]')
    found = {}
    for path in sorted((reference / 'source').rglob('*')):
        if path.suffix not in ('.c', '.h') or not path.is_file():
            continue
        syntax = lexical.c_text(path.read_text(errors='replace'), False)
        for m in declaration.finditer(syntax):
            if set(re.findall(r'\w+', m[1])) & NOT_TYPES:
                continue
            names = []
            for parameter in split_top(m[3]):
                pointer = re.search(r'\(\s*\*\s*([A-Za-z_]\w*)\s*\)', parameter)
                words = re.findall(r'[A-Za-z_]\w*', re.sub(r'\[[^\]]*\]', ' ', parameter))
                if pointer:
                    names.append(pointer[1])
                elif len(words) >= 2 and words[-1] not in C_TYPE_WORDS:
                    names.append(words[-1])
                else:
                    names.append(None)
            found.setdefault(m[2], set()).add(tuple(names))
    return found


def rust_name(name):
    """The spelling of a C name in Rust: raw where it is a Rust keyword."""
    return 'r#' + name if name in RUST_KEYWORDS else name


def restore_prototype_parameters(text, prototypes):
    """Undo C2Rust's `name_N` renames of parameters in extern declarations.

    C2Rust suffixes a prototype parameter that collides with a visible global or
    a Rust keyword. Statics now live in `CGlobals`, so the original spelling is
    restored (as a raw identifier for keywords) when the generated `base_N`
    equals one original declaration's spelling at that position and arity.
    """
    edits, restored = [], []
    for block in re.finditer(r'extern\s+"C"\s*\{', text):
        for fn in re.finditer(r'\bfn\s+([A-Za-z_]\w*)\s*\(', text[block.end():block_end(text, block.end() - 1) - 1]):
            offset = block.end() + fn.end()
            parameters = split_top(text[offset:block_end(text, offset - 1) - 1])
            count = len(parameters) - (not parameters[-1].strip())  # trailing comma
            originals = {names for names in prototypes.get(fn[1], ()) if len(names) == count}
            for k, parameter in enumerate(parameters):
                m = re.match(r'(\s*)([A-Za-z_]\w*)(\s*:)', parameter)
                # Declarations may name a parameter differently; restore only
                # when the generated `base_N` matches one original spelling here.
                base = re.fullmatch(r'(.+)_\d+', m[2]) if m else None
                spellings = {names[k] for names in originals} if base else set()
                # `na_rows2_2` is itself an original spelling, not a C2Rust suffix.
                if base and base[1] in spellings - NOT_RAW and m[2] not in spellings:
                    spelling = rust_name(base[1])
                    a = offset + len(m[1])
                    edits.append((a, a + len(m[2]), m[2], spelling))
                    restored.append(dict(function=fn[1], position=k, generated=m[2], original=spelling))
                offset += len(parameter) + 1
    return replacements(text, edits), restored


def restore_keyword_names(text, original_text):
    """Undo C2Rust's `kw_N` renames of original identifiers that are Rust keywords.

    A C field such as `char fn[YOUSO10]` becomes `fn_0`; the original spelling is
    restored as a raw identifier when the original never spells `kw_N` itself.
    """
    restored = []
    for keyword in sorted(RUST_KEYWORDS - NOT_RAW):
        if not re.search(r'\b' + keyword + r'\b', original_text):
            continue
        for generated in sorted(set(re.findall(r'\b' + keyword + r'_\d+\b', text))):
            if re.search(r'\b' + generated + r'\b', original_text):
                continue
            text = re.sub(r'(?<![#\w])' + generated + r'\b', rust_name(keyword), text)
            restored.append(dict(generated=generated, original=rust_name(keyword)))
    return text, restored


def namespace_shadowed_statics(text, path, parser):
    """Rust forbids shadowing statics; preserve each original name and binding.

    The lexical binding parser distinguishes local-static references from the
    same-name nested locals. Only zero-initialized integer static items are
    moved into an explicit Port_ storage namespace. Other initializer
    dependencies require a separate source review rather than a blind rewrite.
    """
    edits, records = [], []
    for function in parsed(parser, path)[0]['functions']:
        locals_ = {b['name'] for b in function['bindings'] if b['kind'] != 'local_static'}
        statics = [b for b in function['bindings'] if b['kind'] == 'local_static' and b['name'] in locals_]
        if not statics:
            continue
        assert len({tuple(b['blocks']) for b in statics}) == 1
        namespace = 'Port_' + function['name'] + '_statics'
        declarations, moves = [], []
        for binding in statics:
            a = text.rfind('static mut ', 0, position(text, binding['position']))
            b = finish_declaration(text, a)
            declaration = text[a:b]
            assert re.fullmatch(r'static mut ' + binding['name'] + r':\s*::core::ffi::c_int\s*=\s*0\s*;', declaration)
            declarations.append('pub(super) ' + declaration)
            moves.append((a, b, declaration, ''))
            references = [r for r in function['references'] if r['binding'] == binding['id']]
            for reference in references:
                at = position(text, reference['position'])
                edits.append((at, position(text, reference['position'], True), binding['name'],
                              namespace + '::' + binding['name']))
            records.append(dict(function=function['name'], name=binding['name'], original_rust_binding_id=binding['id'],
                                references=len(references), namespace=namespace, original_blocks=binding['blocks']))
        a, b, before, _ = moves[0]
        moves[0] = (a, b, before, 'mod ' + namespace + ' {\n' + '\n'.join(declarations) + '\n}')
        edits += moves
    return replacements(text, edits), records


class Crate:
    """The units that a connector writes into one crate folder of the repository."""

    def __init__(self, args, folder, units):
        refuse_program_units(folder, units)
        self.units, self.reference, self.folder = units, args.reference, args.output / folder
        self.folder.mkdir(parents=True, exist_ok=True)
        self.prototypes = original_prototypes(args.reference)
        self.raw_parser = binary('raw-borrow-spans-v2', args.runs)
        self.binding_parser = binary('binding-parser-v4', args.runs)

    def path(self, name):
        return self.folder / (name + '.rs')

    def join(self, row, original, owner, text=None, **head):
        """The text of a unit after the steps that every unit takes, its globals by owner (connect_globals), and
        the record. head goes to notice(); text is given when it is not the one that port_input.py finished."""
        text = notice(original_path(row), original, **head) + (generated_text(row) if text is None else text)
        text, held = connect_globals(text, owner)
        text, opaque = opaque_types(text)
        text, places = self.raw_places(row['name'], text)
        text, parameters = restore_prototype_parameters(text, self.prototypes)
        text, keywords = restore_keyword_names(text, original)
        text = connect_mpi_start(text)
        if row['name'] in cluster_matrices.UNITS:
            path = self.path(row['name'])
            path.write_text(text)
            rustfmt(path)
            text = cluster_matrices.connect(row['name'], path.read_text())
        return text, held, dict(opaque_pointer_markers=opaque, raw_reference_temporary_count=places,
                                restored_prototype_parameters=parameters, restored_keyword_names=keywords)

    def executables(self, rows, restore, reader, linked, probed, lints={}):
        """Join and write the units of a crate of separate executables. Yields the name and the record of each.

        The globals and functions of a unit keep their original names in its module, without C symbols; a unit in
        linked shares the globals of the reader (a reused_unit). restore(name, text, original) makes the restorations
        of the unit. One in probed gets the optional test module. lints holds what a unit allows besides.
        """
        for name in self.units:
            row, probe, owned = rows[name], name in probed, reader['owned_globals'] if name in linked else ()
            original = original_source(row, self.reference).read_bytes().decode()
            text, held, record = self.join(row, original, lambda static: 'read_scfout' if static in owned else PRIVATE,
                                           lints=lints.get(name, ()))
            assert sorted(item['name'] for item in held['shared']) == sorted(owned), name
            text, functions = connect_functions(text, row['original_functions'])
            assert '#[no_mangle]' not in text, name
            text, specific = restore(name, text, original)
            yield name, dict(generation_record(row), **record, **self.finish(name, text, probe=probe),
                             shared_reader_globals=held['shared'],
                             original_name_globals_with_Rust_module_linkage=held['private'],
                             original_name_functions_with_Rust_module_linkage=functions,
                             frontend_adaptation=row.get('utility_frontend_adaptation'),
                             source_specific=specific, optional_test_probe=probe)

    def raw_places(self, name, text):
        """C2Rust binds a place with `ref mut freshN` before it takes its address; take the raw address at once."""
        path = self.path(name)
        path.write_text(text)
        rows, edits = parsed(self.raw_parser, path), []
        for row in rows:
            assert re.fullmatch(r'fresh\d+', row['name'])
            a, b, c = position(text, row['pattern']), position(text, row['pattern'], True), position(text, row['initializer'])
            edits += [(a, b, 'ref mut ' + row['name'], row['name']), (c, c, '', '&raw mut ')]
        text = replacements(text, edits)
        path.write_text(text)
        assert parsed(self.raw_parser, path) == [], path
        return text, len(rows)

    def finish(self, name, text, formatted=True, probe=False):
        """Write a unit after its own restorations. Returns the last fields of its record."""
        path = self.path(name)
        path.write_text(text)
        assert parsed(self.raw_parser, path) == [], path
        text, namespaces = namespace_shadowed_statics(text, path, self.binding_parser)
        path.write_text(text)
        if formatted:
            rustfmt(path)
        if probe:  # after rustfmt, which would look for the file of the optional module
            text = path.read_text()
            assert text.endswith('\n') and 'port_test_probe' not in text
            path.write_text(text + PROBE)
        record = dict(static_storage_namespaces=namespaces, rust_sha256=sha(path.read_bytes()))
        return dict(record, formatting='rustfmt --edition 2021') if formatted else record


def connect_functions(text, functions, exported=()):
    """The original functions keep their names in their module; only the exported ones stay C symbols."""
    private = []

    def connect(found):
        assert found[2] in functions, found[2]
        if found[2] in exported:
            return found[0]
        private.append(found[2])
        return found[1]
    return re.sub(r'#\[no_mangle\]\s+(pub unsafe extern "C" fn (\w+))', connect, text), private


def link_name(text, name, symbol, condition='{}'):
    """Let the C function of this name be that symbol, where the unit declares it."""
    attribute = condition.format(f'link_name = "{symbol}"')
    return re.sub(r'(?m)^(\s*)(fn\s+' + name + r'\s*\()', r'\1#[' + attribute + r']\n\1\2', text)


def connect_mpi_start(text):
    """Let a main program that calls one of ELPA_WORKER_ENTRIES start MPI for their threads."""
    calls = ELPA_WORKER_ENTRIES & set(FOREIGN_FUNCTION.findall(text))
    return link_name(text, 'MPI_Init', 'port_MPI_Init') if calls else text


def counted_doubles(text, buffer):
    """Connect the matching size and data messages in the two per-atom writers."""
    for sending, peer in ((True, 'Host_ID'), (False, 'ID')):
        cast = '*const' if sending else '*mut'
        calls = []
        for address, count, datatype in (('&raw mut num', '1 as ::core::ffi::c_int', 'int'),
                                         (buffer, 'num', 'double')):
            args = (f'{address} as {cast} ::core::ffi::c_void, {count}, '
                    f'&raw mut CGlobals::ompi_mpi_{datatype} as *mut ::core::ffi::c_void as MPI_Datatype, '
                    f'{peer}, tag, CGlobals::mpi_comm_level1')
            if sending:
                calls.append(f'MPI_Isend({args}, &raw mut request); MPI_Wait(&raw mut request, &raw mut stat);')
            else:
                calls.append(f'MPI_Recv({args}, &raw mut stat);')
        call = (f'crate::native::port_transfer_doubles(CGlobals::mpi_comm_level1.cast(), '
                f'{peer}, tag, {str(sending).lower()}, &mut num, {buffer});')
        text = substituted(tokens_pattern(' '.join(calls)), call, text)
    return text


def connect_native(text, unit):
    """Let the unit call the functions that the program crate serves itself. A unit that other crates compile too
    does so only where the build script of the program crate sets the cfg port_system_boundary."""
    if unit == 'Calc_OLPexp':
        text = counted_doubles(text, 'Tmp_Vec')
    condition = 'cfg_attr(port_system_boundary, {})' if unit in PORT_SHARED_PROGRAM_UNITS else '{}'
    for name, alias in {**NATIVE_ALIASES, **UNIT_ALIASES.get(unit, {})}.items():
        text = link_name(text, name, alias, condition)
    return text


@lru_cache(maxsize=None)
def program_functions(runs):
    """Collect external definitions once from the unstripped, separately built upstream program."""
    listing = subprocess.check_output(
        ['nm', '--extern-only', '--defined-only', binary('openmx', runs)], text=True)
    names = {row[2] for row in map(str.split, listing.splitlines())
             if len(row) == 3 and row[1] in ('T', 'W')}
    if 'main' not in names:
        raise ValueError('the original program must have a readable symbol table')
    return frozenset(names)


def provided_functions(texts, replaced=()):
    """C symbols that the program crate implements: those of the given unit texts and of the committed rest of it,
    without the units in replaced."""
    source = PACKAGE / 'runtime/source'
    names = set(NATIVE_ALIASES)
    # Original bundled Fortran entries (ELPA-2018 and source/elpa1.f90 with its
    # solve_evp drivers) implemented in Rust, each with a separate compiler-ABI
    # adapter. These are not external numerical-library fallbacks.
    for path in [*(source / 'elpa2018').glob('*.rs'),
                 *(source / f'{name}.rs' for name in ('elpa1', 'solve_evp_real', 'solve_evp_complex'))]:
        names.update(re.findall(r'#\[unsafe\(export_name\s*=\s*"([A-Za-z_]\w*)"\)\]', path.read_text()))
    raw, _ = program_files(replaced)
    if 'native' not in replaced:
        raw.append(source / 'native.rs')
    texts = [*texts, *(path.read_text() for path in raw)]
    return names.union(*map(EXPORTED_FUNCTION.findall, texts))


def require_single_worker(text, unit):
    """Stop the unit when OpenMP has more threads than the one that its regions were translated for."""
    entry = r'(?m)(pub unsafe extern "C" fn {}\s*\([^;]*?\)\s*(?:->[^{{}}]+)?\s*\{{)'
    call = r'\1\ncrate::port_boundary::port_require_single_worker("' + unit + '");'
    text, count = re.subn(entry.format(unit), call, text, count=1)
    if count == 0:
        # The entry is not named after its file (NBO_Krylov.c defines
        # Calc_NAO_Krylov), so every exported entry carries the guard.
        text, count = re.subn(entry.format(r'\w+'), call, text)
    assert count >= 1
    return text


def failing_boundaries(text, missing):
    """Original functions that nothing provides yet: each says so and exits, and never returns a value."""
    boundaries = {}
    for found in FOREIGN_FUNCTION.finditer(text):
        name = found[1]
        if name in missing and name not in boundaries:
            signature = text[found.start():finish_declaration(text, found.start())].strip()[:-1]
            assert '...' not in signature, name
            boundaries[name] = ('#[no_mangle]pub unsafe extern "C" ' + signature + '{crate::port_boundary::'
                                'Port_unported("unported original function: ' + name + '")}')
    if not boundaries:
        return text
    return (text + '\n// Explicit failing boundaries; never implementations or success.\nmod PortUnported {use super::*;\n'
            + '\n'.join(boundaries.values()) + '\n}\n')


# Restorations that more than one group needs.

def constant_path(text, at):
    """How the item at this offset names a constant of its unit: the storage namespace is a module of the unit."""
    return 'super::' if 0 <= text.find(STORAGE_MODULE) < at else ''


def check_macros(source, values):
    """A C source defines each of these constants once, as this value."""
    macros = c_macros(strip_c(source))
    for name, value in values.items():
        # Inputtools.c defines BUFSIZE twice; the second value holds where it is used.
        spelled = ['200', '4096'] if (name, value) == ('BUFSIZE', 4096) else [str(value)]
        assert macros[name] == [(None, C_TOKEN.findall(text)) for text in spelled], (name, macros[name])


def constant_uses(original, values):
    """How often an original source uses each of these constants, which it defines itself."""
    check_macros(original, values)
    tokens = original_tokens(original)
    return {name: tokens.count(name) for name in values}


def constant_type(value):
    """The type of a constant by how the original spells its value, and what the frontend writes behind the value."""
    return ('c_int', ' as ::core::ffi::c_int') if str(value).isdigit() else ('c_double', 'f64')


def unused_constants(text, original, values):
    """Definitions, in the spelling of the frontend, of constants that the original (or its header) defines and never
    uses. The frontend leaves them out."""
    assert not any(constant_uses(original, values).values()) and not set(values) & set(rust_tokens(text)), values
    types = {name: constant_type(value) for name, value in values.items()}
    return [f'pub const {name}: ::core::ffi::{kind} = {values[name]}{suffix};' for name, (kind, suffix) in types.items()]


def add_definitions(text, definitions, anchor):
    """Put definitions, of one item each, before the one that begins with anchor."""
    assert text.count(anchor) == 1, anchor
    return text.replace(anchor, ''.join(definition + '\n' for definition in definitions) + anchor)


def definition_pattern(name, value):
    """Pattern of the definition of a constant with this value; not every restoration writes the suffix."""
    kind, suffix = constant_type(value)
    return (r'\bpub\s+const\s+' + name + r'\s*:\s*::core::ffi::' + kind + r'\s*=\s*' + re.escape(str(value))
            + '(?:' + suffix.replace(' ', r'\s+') + r')?\s*;')


def verify_constants(text, values, uses):
    """The text defines each of these constants once, with the value that the original spells, and has its name at
    every original use (uses, by name)."""
    found = Counter(rust_tokens(text))
    for name, value in values.items():
        assert len(re.findall(definition_pattern(name, value), text)) == 1, (name, value)
        assert found[name] == uses[name] + 1, (name, found[name], uses[name])


def common_macros(header, *names):
    """The values of these macros of openmx_common.h, checked against the text of that header."""
    values = {name: COMMON_MACROS[name] for name in names}
    check_macros(header, values)
    return values


def common_constants(text, original, header, *names):
    """Record of macros of openmx_common.h whose names the frontend kept: by name, the value and the original uses.
    One that the original does not use is left out."""
    uses = Counter(original_tokens(original))
    values = common_macros(header, *filter(uses.get, names))
    verify_constants(text, values, uses)
    return {name: dict(value=value, original_uses=uses[name], retained_uses=uses[name]) for name, value in values.items()}


def restore_mpi_handles(text, c_tokens, macros):
    """Give the handles that the frontend expanded the names of their macros back, at every use in the original.

    Returns the text, the definitions that it then needs, and the uses by macro.
    """
    definitions, uses = [], {}
    for macro in macros:
        symbol, kind = MPI_HANDLES[macro]
        target = '&raw mut CGlobals::' + symbol
        assert not re.search(r'\b' + macro + r'\b', text), macro
        text, uses[macro] = re.subn(target + r'\s+as\s+\*mut ::core::ffi::c_void\s+as\s+' + kind + r'\b', macro, text)
        assert uses[macro] == c_tokens.count(macro), (macro, uses[macro], c_tokens.count(macro))
        if uses[macro]:
            definitions.append('pub const ' + macro + ': ' + kind + ' = (' + target + ').cast();')
    return text, definitions, uses


def restore_timeval2(text, original):
    """Keep struct timeval2, which the original declares and never uses; the frontend drops such a type."""
    assert re.search(r'struct timeval2 \{\s*long tv_sec;[^\n]*\n\s*long tv_usec;', original)
    assert 'timeval2' not in text
    return text + ('#[derive(Copy, Clone)]\n#[repr(C)]\npub struct timeval2 {\n'
                   '    pub tv_sec: ::core::ffi::c_long,\n    pub tv_usec: ::core::ffi::c_long,\n}\n')


def sized_arrays(original, macro):
    """How often an original source declares each array that has this macro as its size, by the name of the array."""
    return Counter(re.findall(r'\b([A-Za-z_]\w*)\s*\[\s*' + macro + r'\s*\]', strip_c(original)))


def common_extents(original):
    """The macros of openmx_common.h that size arrays of an original source, for restore_array_macros()."""
    return {name: COMMON_MACROS[name] for name in ('YOUSO10', 'fp_bsize') if sized_arrays(original, name)}


def share_setvbuf(text):
    """Expose the crate's existing libc declaration to units with xt3-only calls."""
    assert 'pub(crate) fn setvbuf(' not in text
    return substituted(r'\bfn setvbuf\(', 'pub(crate) fn setvbuf(', text)


def xt3_setvbuf(stream, owner):
    """Use the declaring unit's FILE pointer type and _IOFBF with the caller's original buffer."""
    return (f'#[cfg(xt3)]\ncrate::{owner}::setvbuf({stream}.cast(), fp_buf.as_mut_ptr(), '
            f'crate::{owner}::_IOFBF, fp_bsize as size_t);\n')


def restore_array_macros(text, original, values, header='', *, fields=()):
    """Restore macro names at reviewed one-dimensional C array declarations. The original defines the macros, or the
    header that is given. Listed public struct fields end at the type and have no initializer here."""
    check_macros(header + '\n' + original, values)
    records = {}
    for name, value in values.items():
        declarations = sized_arrays(original, name)
        assert declarations, name
        edits = []
        for variable, count in declarations.items():
            prefix = r'\bpub\s+' if variable in fields else r'\b(?:let|static)\s+(?:mut\s+)?'
            pattern = prefix + variable + r'\s*:\s*\[[^\[\];]+;\s*' + str(value) + r'\s*\]'
            matches = list(re.finditer(pattern, text))
            assert len(matches) == count, (name, variable, len(matches), count)
            for match in matches:
                end = match.end() if variable in fields else finish_declaration(text, match.start())
                before = text[match.start():end]
                constant = constant_path(text, match.start()) + name + ' as usize'
                after, n = re.subn(r';\s*' + str(value) + r'\s*\]', '; ' + constant + ']', before)
                # A byte-string initializer also repeats the length in both
                # array types of its transmute, besides the declaration type.
                assert n in (1, 2, 3), (name, variable, n)
                edits.append((match.start(), match.start() + len(before), before, after))
        text = replacements(text, edits)
        defined = r'\bpub\s+const\s+' + name + r'\s*:'
        if not re.search(defined, text):
            text += '\npub const ' + name + ': ::core::ffi::c_int = ' + str(value) + ';\n'
        assert len(re.findall(defined, text)) == len(re.findall(definition_pattern(name, value), text)) == 1, name
        records[name] = dict(value=value, original_array_declarations=dict(declarations), restored_declarations=len(edits))
    return text, records


def restore_common_extents(text, original, header, **expected):
    """restore_array_macros() for the macros of openmx_common.h that size arrays of a unit of the program. expected
    gives, by macro, those arrays with their declarations, and how often the name then stands in the text."""
    text, records = restore_array_macros(text, original, common_extents(original), header)
    names = Counter(rust_tokens(text))
    found = {name: (record['original_array_declarations'], names[name]) for name, record in records.items()}
    assert found == expected, found
    return text, records


def verified_array_expansion(text, original, values, header='', *, fields=()):
    """Check actual named bounds after formatting by inverse restoration.

    Only array bounds are expanded. Restoring the reviewed declarations must
    recover every identifier token, so a named type with an inline initializer
    length cannot pass. Numeric definitions are checked by the same restorer.
    """
    expanded = text
    for name, value in values.items():
        expanded, n = re.subn(r';\s*(?:super::)?' + name + r'\s+as\s+usize\s*\]', '; ' + str(value) + ']', expanded)
        assert n, name
    restored, record = restore_array_macros(expanded, original, values, header, fields=fields)
    assert rust_tokens(restored) == rust_tokens(text), 'not all array bounds/initializers retain their original macro'
    return expanded, record


def verify_array_macros(text, original, values, header='', *, fields=()):
    """The correspondence alone for callers that do not need the checked ABI spelling."""
    return verified_array_expansion(text, original, values, header, fields=fields)[1]


def discarded_calls(words, functions, *, rust=False):
    """Count only direct statement calls. Reject any other use of a fallthrough function's name."""
    pairs, calls, definitions = bracket_pairs(words), Counter(), Counter()
    for_end = -1
    for i, name in enumerate(words):
        if not rust and name == 'for' and words[i + 1:i + 2] == ['(']:
            # The condition of a C for can also have semicolons on both sides.
            for_end = pairs[i + 1]
            assert for_end is not None, i
        if name not in functions:
            continue
        assert i and i > for_end and words[i + 1:i + 2] == ['('], name
        close = pairs[i + 1]
        assert close is not None and close + 1 < len(words), name
        before, after = words[i - 1], words[close + 1]
        if name in DIFF_GEO_FALLTHROUGH:
            assert close == i + 2, name
        if rust and before == 'fn':
            continue
        if not rust and before in ('double', 'dcomplex'):
            assert after in (';', '{') and (name not in DIFF_GEO_FALLTHROUGH or before == 'double'), name
            if after == '{':
                end = pairs[close + 1]
                assert end is not None and 'return' not in words[close + 2:end], name
                definitions[name] += 1
            continue
        # A C if without braces can also introduce a statement call.
        conditional = not rust and before == ')' and pairs[i - 1] and words[pairs[i - 1] - 1] == 'if'
        assert after == ';' and (before in ('{', '}', ';') or conditional), (name, before, after)
        calls[name] += 1
    if not rust:
        assert definitions == Counter(functions), definitions
    return calls


def restore_discarded_results(text, original, functions):
    """Let original functions return that are declared with a result and never give one.

    That is valid C as long as every caller discards the result, but the frontend ends them with a panic. MaybeUninit
    stands for the value that is not there, without making or reading one: a caller that used it would not compile.
    Nothing is said about how a C caller of the Rust function would see it.
    """
    original_calls = discarded_calls(original_tokens(original), functions)
    rust_calls = discarded_calls(rust_tokens(text), functions, rust=True)
    assert original_calls == rust_calls, (original_calls, rust_calls)
    records = {}
    for name in functions:
        start, end = function_span(text, name)
        found = re.fullmatch(r'([^{]*\) -> )([\w:]+)( \{[\s\S]*)' + re.escape(NO_RESULT) + r'\n\}', text[start:end])
        assert found and 'return' not in rust_tokens(found[3]), name
        calls = original_calls[name]
        assert calls, name
        if name in DIFF_GEO_FALLTHROUGH:
            assert calls == 1 and found[2] == '::core::ffi::c_double', name
        text = (text[:start] + found[1] + '::core::mem::MaybeUninit<' + found[2] + '>' + found[3] + '    // '
                + ('The' if calls == 1 else 'Every') + ' original caller discards this non-void fallthrough result.\n'
                '    ::core::mem::MaybeUninit::uninit()\n}' + text[end:])
        records[name] = dict(result=found[2], original_return_statements=0, original_calls=calls)
    assert NO_RESULT not in text
    return text, records


def dropped_scope(unrestored, function, *bindings):
    """The one scope of a unit that the frontend left out, from what restore_bindings() reports: it is of this
    function, and holds these locals."""
    assert {row['function'] for row in unrestored} == {function}, unrestored
    assert sorted(row['binding']['original'] for row in unrestored) == sorted(bindings), unrestored
    return only(set().union(*(set(row['expected_original_scope_ids']) - set(row['actual_original_scope_ids'])
                              for row in unrestored)), function)


def restore_scope(text, function, head, scope, jump=None, step='', *, around=False, guard=None, exit_arm=None,
                  separate_lines=False):
    """Put the braces of a C block back where the frontend left them out.

    Match head once in the function, or in the whole text if already selected. An enclosing C statement ID in
    place of a function name requires this to be the last block of that statement. Restore the interior after
    head (and any lowered guard), or the whole statement including head and closing brace with around=True.

    A for step stays outside the body. Move it out of an else only when the true arm ends with exit_arm, with
    the supplied literal spelling or, for a compiled pattern, the original spacing.
    For jump=(label, statement, count), name the loop at head and its jumps. A statement
    ID as label targets an existing enclosing block. Units with many loops use restore_loop_destinations().
    separate_lines keeps the inner line breaks of units that record offsets or hashes before rustfmt.
    """
    if isinstance(function, int):
        start, stop = scope_block(text, function)
    elif function is None:
        start, stop = 0, len(text)
    else:
        start, stop = function_span(text, function)
    found, = matches(head, text[start:stop])
    begin, inside = start + found.start(), start + found.end()
    end = block_end(text, inside, inside='{') - 1
    assert end < stop, (function, head)
    if isinstance(function, int):
        assert end < stop - 1 and not text[end + 1:stop - 1].strip(), (function, head)
    if around:
        inside, end = begin, end + 1
    if guard:
        branch, = matches(guard, text[inside:end])
        inside = block_end(text, inside + branch.end() - 1)
    assert inside < end and f"'port_c_scope_{scope}:" not in text, (function, scope)
    body, label, tail = text[inside:end], '', ''
    if step:
        canonical = exit_arm and isinstance(step, str)
        if canonical:
            pattern = r'\b' + tokens_pattern(step)
        else:
            pattern = re.escape(step) if isinstance(step, str) else step.pattern
        if exit_arm:
            move = r'(' + exit_arm + r'\s*\})\s*else\s*\{\s*(' + pattern + r')\s*\}(?=\s*\Z)'
            body = substituted(move, r'\1\n\2', body)
        increment, = matches(pattern, body)
        assert increment.start() and not body[increment.end():].strip(), (function, step)
        body, tail = body[:increment.start()], body[increment.start():]
        if canonical:
            body, tail = body.rstrip(), step + '\n'
    if jump:
        name, statement, count = jump
        jumps = re.compile(r'\b(break|continue)\s*;')
        inner = [body[loop.start():block_end(body, body.index('{', loop.start()))]
                 for loop in re.finditer(r'\b(?:while|loop|for)\b', body)]
        assert jumps.findall(body) == [statement] * count and not any(map(jumps.search, inner)), function
        if isinstance(name, int):
            left, right = scope_block(text, name)
            assert statement == 'break' and left < inside < end < right, name
            name = f'port_c_scope_{name}'
        else:
            assert "'" + name not in text, name
            label = f"'{name}: "
        body = jumps.sub(f"{statement} '{name};", body)
    if separate_lines:
        body = '\n' + body + '\n'
    return text[:begin] + label + text[begin:inside] + f"\n'port_c_scope_{scope}: {{" + body + '}\n' + tail + text[end:]


def restore_loop_destinations(text, prefix):
    """Name the loop that every break and continue belongs to, by its place among the loops of the function.

    Rust E0695 requires a label where a C break/continue crosses a restored
    lexical block. All generated loop conditions and statements are retained;
    only the already determined target receives an explicit Rust label.
    """
    edits, records = [], []
    for function in re.finditer(FUNCTION + r'(\w+)\s*\(', text):
        loops, blocks, loop, jump = [], [], None, None
        for at, token in tokens(text, text.index('{', function.end())):
            if jump and token == ';':
                target = next(block for block in reversed(blocks) if block)
                if not target['label']:
                    target['label'] = prefix + function[1] + '_' + str(loops.index(target))
                    edits.append((target['start'], target['start'], '', "'" + target['label'] + ': '))
                edits.append((at, at, '', " '" + target['label']))
                records.append(dict(function=function[1], statement=jump[1], target=target['label'],
                                    scoped_generated_offset=jump[0], nearest_loop_offset=target['start']))
            jump = (at, token) if token in ('break', 'continue') else None
            if token in ('while', 'loop'):
                label = re.search(r"'(\w+):\s*$", text[max(0, at - 100):at])
                loop = dict(start=at, label=label[1] if label else None)
                loops.append(loop)
            elif token == 'r#loop' and text.endswith('let mut ', 0, at):
                loops.append(None)  # a C variable named loop takes a place too (DFT_DATA19/PAO/mpao.c)
            elif token == '{':
                blocks.append(loop)
                loop = None
            elif token == '}':
                blocks.pop()
                if not blocks:
                    break
    return replacements(text, edits), records


# The original names and scopes of the translator's output, from what the modified C2Rust reports beside it.

def typed_data(stderr):
    """The C tree, the names that C2Rust gave its declarations, and what became of its scopes."""
    nodes, events, scopes = {}, [], []
    for line in stderr.splitlines():
        kind, _, value = line.partition(' ')
        if kind == '@C2RUST_TYPED_NODE':
            row = json.loads(value)
            assert (row['node_type'], row['id']) not in nodes
            nodes[row['node_type'], row['id']] = row
        elif kind == '@C2RUST_DECL_MAP':
            events.append(json.loads(value))
        elif kind == '@C2RUST_SCOPE':
            scopes.append(json.loads(value))
    assert nodes and events
    return nodes, events, scopes


def only(rows, *context):
    rows = list(rows)
    assert len(rows) == 1, (*context, rows)
    return rows[0]


def children(node):
    return [(child['kind'], child['id']) for child in node['children'] if child['kind'] != 'type']


def descendants(nodes, start):
    seen, pending = set(), [start]
    while pending:
        key = pending.pop()
        if key not in seen:
            seen.add(key)
            pending.extend(children(nodes[key]))
    return seen


def original_declarations(nodes, events, source, functions):
    """For every named function its C declarations with their Rust names and scopes; the C globals by Rust name."""
    names = defaultdict(set)
    for event in events:
        if event['event'] == 'insert' and event['key_type'].endswith('::CDeclId'):
            names[int(re.fullmatch(r'CDeclId\((\d+)\)', event['key'])[1])].add(event['target'])
    defined = [row for (kind, _), row in nodes.items()
               if kind == 'decl' and (row.get('semantic') or {}).get('body') is not None]
    variable = lambda key: key[0] == 'decl' and nodes[key]['kind_debug'].startswith('Variable ')
    locals_, result = set(), {}
    for row in defined:
        body = descendants(nodes, ('stmt', row['semantic']['body']))
        locals_.update([key[1] for key in body if variable(key)], row['semantic']['parameters'])
    for original in functions:
        row = only((row for row in defined if row.get('source') == str(source) and row.get('name') == original['name']),
                   source, original['name'])
        body, parameters = row['semantic']['body'], set(row['semantic']['parameters'])
        inside = descendants(nodes, ('stmt', body))
        variables = {key[1] for key in inside if variable(key)} | parameters
        by_span = defaultdict(list)
        for declaration in variables:
            node = nodes['decl', declaration]
            if node.get('source') == str(source) and node['span']:
                by_span[node['name'], node['span']['begin_line'], node['span']['begin_column'],
                        declaration in parameters].append(declaration)
        bindings = []
        for binding in original['bindings']:
            name = binding['original']['name']
            place = name, *binding['source_range_start'], binding['original']['kind'] == 'parameter'
            declaration = only(by_span[place], source, original['name'], place)
            bindings.append(dict(original=name, decl=declaration, target=only(names[declaration], source, place)))
        paths = {}

        def walk(key, scopes):
            node = nodes[key]
            if key[0] == 'stmt' and node['kind_debug'].startswith(('Compound(', 'ForLoop ')):
                scopes = (*scopes, key[1])
            if key[0] == 'decl' and key[1] in variables:
                assert paths.setdefault(key[1], scopes) == scopes
            for child in children(node):
                walk(child, scopes)
        walk(('stmt', body), ())
        references = {nodes[key]['declref_target'] for key in inside
                      if key[0] == 'expr' and nodes[key].get('declref_target') is not None}
        result[original['name']] = dict(bindings=bindings, scope_paths=paths, body=body, source_global_refs=references)
    globals_ = defaultdict(list)
    for key, node in nodes.items():
        if variable(key) and key[1] not in locals_:
            for target in names[key[1]]:
                globals_[target].append(dict(decl=key[1], original=node['name']))
    assert all(len({row['original'] for row in rows}) == 1 for rows in globals_.values())
    return result, globals_


def original_scopes(function, declaration):
    """The C scopes inside a function body that enclose one of its declarations, from the outside."""
    path = function['scope_paths'].get(declaration, ())
    return list(path[1:] if path and path[0] == function['body'] else path)


def source_scopes(text, function, binding):
    """The C scopes whose labels enclose a binding of the Rust text, as the binding parser reports it."""
    blocks = {block['id']: block for block in function['blocks']}
    starts = [position(text, blocks[identity]['position']) for identity in binding['blocks']]
    labels = [re.search(r"'_?port_c_scope_(\d+):\s*$", text[max(0, start - 100):start]) for start in starts]
    return [int(label[1]) for label in labels if label]


def restore_bindings(parse, path, source, functions, nodes, events, scopes):
    """Give the locals, parameters and globals of the Rust file at path their C names.

    parse is the binding parser. The globals move into the module CGlobals, so that a local may have the name of a
    global. A scope of the original that the Rust text lacks is reported (unrestored), and not a success.
    """
    before = path.read_text()
    first = parse(path)
    originals, globals_ = original_declarations(nodes, events, source, functions)
    edits, bound, unrestored, qualified = [], {}, [], []

    def rename(row, name):
        a, b = position(before, row['position']), position(before, row['position'], True)
        edits.append((a, b, before[a:b], name))

    for function in first['functions']:
        name, original = function['name'], originals.get(function['name'])
        if original is None:
            continue
        targets = {binding['target']: binding for binding in original['bindings']}
        assert len(targets) == len(original['bindings'])
        if function['unparsed_macros']:
            unrestored.append(dict(function=name, reason='Generated arbitrary macro token scopes are not parsed.',
                                   macros=function['unparsed_macros']))
            continue
        local = {}
        for binding in function['bindings']:
            if binding['name'] in targets:
                row = targets[binding['name']]
                assert binding['id'] not in local
                local[binding['id']] = row
                rename(binding, rust_name(row['original']))
                actual, expected = source_scopes(before, function, binding), original_scopes(original, row['decl'])
                if actual != expected:
                    unrestored.append(dict(
                        function=name, binding=row, expected_original_scope_ids=expected, actual_original_scope_ids=actual,
                        reason='A lexical C scope is absent/moved; original-scope completeness is not claimed.'))
        assert len(local) == len(targets), (source, name, set(targets) - {row['target'] for row in local.values()})
        bound[name] = local
        for reference in function['references']:
            if reference['binding'] in local:
                rename(reference, rust_name(local[reference['binding']]['original']))
            elif reference['binding'] is None and reference['name'] in globals_:
                rows = globals_[reference['name']]
                declarations = [row['decl'] for row in rows]
                assert set(declarations) & original['source_global_refs'], (name, reference, rows)
                rename(reference, 'CGlobals::' + rust_name(rows[0]['original']))
                qualified.append(dict(function=name, original=rows[0]['original'], actual_global_decl_ids=declarations,
                                      position=reference['position']))
    text = replacements(before, edits)
    path.write_text(text)
    second = parse(path)
    # A second independent lexical pass must retain each old local binding
    # identity after the exact identifier-token edits, including shadowed names.
    for old, new in zip(first['functions'], second['functions'], strict=True):
        assert old['name'] == new['name']
        for left, right in zip(old['references'], new['references'], strict=True):
            assert left['binding'] == right['binding'], (old['name'], left, right)
            if left['binding'] in bound.get(old['name'], {}):
                assert right['name'] == bound[old['name']][left['binding']]['original']
    # Move only actual variable items. Foreign functions stay at module scope;
    # this namespace is Rust ownership glue, not a new numerical implementation.
    moves, declarations = [], []
    for item in second['global_variables']:
        if item['name'] in globals_:
            assert item['name'] == globals_[item['name']][0]['original'], 'the suffix of a global definition is not restored'
            a, b = position(text, item['item_position']), position(text, item['item_position'], True)
            declarations.append('unsafe extern "C"{' + text[a:b] + '}' if item['kind'] == 'foreign' else text[a:b])
            moves.append((a, b, text[a:b], ''))
    types = set(re.findall(r'\bpub\s+(?:type|struct|union|enum)\s+(\w+)\b', text))
    needed = sorted(types & set(re.findall(r'\w+', '\n'.join(declarations))))
    imports = 'use super::{' + ','.join(needed) + '};\n' if needed else ''
    text = replacements(text, moves) + STORAGE + imports + '\n'.join(declarations) + '\n}\n'
    path.write_text(text)
    assert [row['name'] for row in first['functions']] == [row['name'] for row in parse(path)['functions']]
    return dict(token_edits=len(edits), qualified_globals=qualified, globals_moved=len(moves),
                original_bindings=sum(map(len, bound.values())), scope_events=scopes, unrestored=unrestored,
                before_sha256=sha(before.encode()), after_sha256=sha(text.encode()),
                scope='Source-DeclID-backed identifier tokens and explicit lexical block coverage only; no claim of general Rust HIR resolution or unsupported macro/CFG scopes.')
