"""Connect the library variants: originals that no makefile rule builds and that no other original source calls.

Several of them define external names of the built program again (Occupation_Number_LDA_U and Calc_dSxyz,
TRAN_Input_std_Atoms, Unfolding_Bands). So every function and file-scope object that a variant defines keeps its original
name in the module of the variant, without a C symbol:

- twelve variants of units of the program are modules of the program crate (runtime/source/program/<stem>.rs), under the
  feature source-variants. TRAN_Band compiles under port-test-tran-band alone, because no header of the reference
  declares 14 objects that it uses;
- Band_Dispersion, an older body of the BandDispersion of kSpin, is runtime/kSpin/Band_Dispersion.rs, a module of the
  -DSIGMAEK crate, whose main called it.

The objects that the headers declare belong to the units that are built. source_variants_identifiers.py says which
variants the frontend got as a copy. The optional module Port_test_probe exports a C symbol for every original external
function. This is a development step and no numerical acceptance.
"""
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import openmp_regions
import source_variants_openmp
import xc_grid_arguments
import occupation_providers
from cluster_matrices import VARIANT
from kSpin_identifiers import restore as restore_kSpin
from source_text import block_end, finish_declaration, forwarding_parameters, matches, substituted, tokens_pattern
from source_variants_identifiers import (BOUNDARIES, HIDDEN, UNDECLARED, UNITS, guard_mapr, lost_loop_bodies, restore_hidden,
                                         restore_loop_bodies, verified_scopes)
from unit_connection import (FOREIGN_FUNCTION, PACKAGE, PRIVATE, PROGRAM, Crate, arguments, connect_functions,
                             connect_native, export_name, generated_units, generation_record, module_name, original_source,
                             owners_in, program_files, program_functions, provided_functions, reused_unit, split_top,
                             typed_tree, write_connection)

PROGRAM_UNITS = ('Band_DFT_Col_NEGF', 'Cluster_DFT_OptOrb', 'Embedded_GFM', 'Hamiltonian_NC_Hs2',
                 'Occupation_Number_LDA_U-0', 'Occupation_Number_LDA_U-2', 'OutData_Binary', 'TRAN_Band',
                 'TRAN_Band_Col', 'TRAN_Calc_SurfGreen_Sanvito', 'TRAN_Input_std_Atoms0', 'Unfolding_Bands.c')
KSPIN_UNITS = ('Band_Dispersion',)
NOT_BUILT = ' (not built by the original makefile)'
COPIED = '.\n// This translation uses the source variant identified above'


def cluster_dos(text):
    """Use the sender's atom interval for all four DOS messages, including zero-count messages."""
    limits = '''    let tmp = atomnum as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
    let mut sAN = (tmp * myid as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    let mut eAN = (tmp * (myid + 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as ::core::ffi::c_int;
'''
    endpoints = '''    if myid == 0 as ::core::ffi::c_int {
        sAN = 1 as ::core::ffi::c_int;
    } else if myid == numprocs - 1 as ::core::ffi::c_int {
        eAN = atomnum;
    }
'''
    for suffix, num in (('', 'num0'), ('0', 'num1')):
        first, last = 'sAN' + suffix, 'eAN' + suffix
        rank = 'ID' if suffix else 'myid'
        # C2794-2797 and C3083-3086 omit the sender's endpoint correction.
        original = (limits if suffix else limits + endpoints).replace('let mut ', '').replace('let ', '')
        original = original.replace('atomnum', 'CGlobals::atomnum').replace('myid', rank)
        original = original.replace('sAN', first).replace('eAN', last)
        text = substituted(tokens_pattern(original),
                           f'(tmp, {first}, {last}) = Port_dos_interval(CGlobals::atomnum, numprocs, {rank});',
                           text, count=2)
        bounds = (f'wanA = *CGlobals::WhatSpecies.offset({last} as isize); '
                  'tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize); ')
        start = f'*MP.offset({first} as isize)'
        count = f'*MP.offset({last} as isize) + tnoA - {start}'
        for noncollinear in (False, True):
            length = f'2 as ::core::ffi::c_int * ({count})' if noncollinear else count
            offset = f'(2 as ::core::ffi::c_int * ({start} - 1 as ::core::ffi::c_int))' if noncollinear else start
            text = substituted(tokens_pattern(bounds + f'{num} = {length};'),
                               f'let Port_offset = Port_dos_offset(MP, {first}, {last}, &mut wanA, &mut tnoA, '
                               f'&mut {num}, {str(noncollinear).lower()});', text)
            text = substituted(tokens_pattern(f'SD.offset({offset} as isize)'), 'SD.offset(Port_offset)', text)
    return text + '''
// Save_DOS_Col C2737-2743 and Save_DOS_NonCol C2984-2990. The last
// product can round below atomnum. Use the sender's endpoints for the
// receive too, so the last atom cannot be lost to MPI truncation.
fn Port_dos_interval(
    atomnum: ::core::ffi::c_int,
    numprocs: ::core::ffi::c_int,
    myid: ::core::ffi::c_int,
) -> (::core::ffi::c_double, ::core::ffi::c_int, ::core::ffi::c_int) {
''' + limits + endpoints + '''    (tmp, sAN, eAN)
}

// Save_DOS_Col C2782-2804 and Save_DOS_NonCol C3072-3093. An empty
// partition can end at atom 0, where neither WhatSpecies nor MP is defined.
// Use SD itself with count zero on both sides, retaining the matching Wait.
unsafe fn Port_dos_offset(
    MP: *const ::core::ffi::c_int,
    sAN: ::core::ffi::c_int,
    eAN: ::core::ffi::c_int,
    wanA: &mut ::core::ffi::c_int,
    tnoA: &mut ::core::ffi::c_int,
    Port_num: &mut ::core::ffi::c_int,
    Port_noncollinear: bool,
) -> isize {
    if sAN > eAN {
        *Port_num = 0;
        return 0;
    }
    *wanA = *CGlobals::WhatSpecies.offset(eAN as isize);
    *tnoA = *CGlobals::Spe_Total_CNO.offset(*wanA as isize);
    let Port_count = *MP.offset(eAN as isize) + *tnoA - *MP.offset(sAN as isize);
    if Port_noncollinear {
        *Port_num = 2 * Port_count;
        (2 * (*MP.offset(sAN as isize) - 1)) as isize
    } else {
        *Port_num = Port_count;
        *MP.offset(sAN as isize) as isize
    }
}
'''


def failing_boundary(text, marker, lines, reason):
    """Define the marker of the calls in these original lines, which the reference can neither compile nor link. The
    definition is weak, as that of EXX_Step1 (exx_step1.rs), so that a comparison can supply the callee."""
    declaration, = matches(rf'^\s*fn {marker}\s*\(', text)
    signature = text[declaration.start():finish_declaration(text, declaration.start()) - 1].strip()
    assert text.count(marker + '(') == len(lines) + 1, marker
    return text + f'''
/// Rust-only explicit failing boundary: {reason}.
/// It reports the original defect and never returns a value. {marker}
/// is its weak alias; a strong definition (test double) takes precedence.
#[no_mangle]
unsafe extern "C" {signature.replace(marker, marker + '_boundary')} {{
    crate::port_boundary::Port_unported("{reason}")
}}
::core::arch::global_asm!(
    ".weak {marker}",
    ".type {marker}, @function",
    ".set {marker}, {{0}}",
    sym {marker}_boundary,
);
'''


def test_probe(text, name, functions):
    """Export one optional test symbol for each original entry."""
    if name == VARIANT:
        # This entry already forwards to the common exchange. Give it the test
        # symbol directly and keep the Rust probe path as a re-export.
        assert functions == [name]
        symbol = export_name(name, name)
        entry = f'pub unsafe extern "C" fn {name}'
        text = substituted(re.escape(entry) + r'\b',
                           f'#[cfg_attr(feature = "port-test-probes", export_name = "{symbol}")]\n{entry}', text)
        text += ('\n#[cfg(feature = "port-test-probes")]\n'
                 f'pub mod Port_test_probe {{ pub use super::{name} as {symbol}; }}\n')
        return text
    module = module_name(name)
    items = []
    for name in functions:
        found, = matches(rf'^pub unsafe extern "C" fn {name}\s*\(', text)
        opening = found.end() - 1
        closing = block_end(text, opening)
        parameters = forwarding_parameters(text[opening:closing])
        values = ', '.join(parameter.split(':')[0].strip() for parameter in split_top(parameters[1:-1]))
        items.append(f'    #[no_mangle]\n    pub unsafe extern "C" fn {export_name(module, name)}{parameters}'
                     f'{text[closing:text.index("{", closing)]}{{\n        super::{name}({values})\n    }}')
    return text + ('\n// Rust-only optional test access (feature port-test-probes): a C symbol\n'
            '// Port_<module>_<function> for each original external function, which keeps\n'
            '// Rust module linkage above.\n'
            '#[cfg(feature = "port-test-probes")]\npub mod Port_test_probe {\n    use super::*;\n'
            + '\n'.join(items) + '\n}\n')


def main():
    args = arguments(__doc__)
    rows = generated_units(args.generation, (*PROGRAM_UNITS, *KSPIN_UNITS), gaps=('Unfolding_Bands.c',))
    untranslated, built = program_files(PROGRAM_UNITS)
    owners = owners_in([*untranslated, *built])
    provided = provided_functions(path.read_text() for path in built)
    header, common = ((args.reference / 'source' / name).read_text() for name in ('Tools_BandCalc.h', 'openmx_common.h'))
    kSpin_owners = {**owners_in([PACKAGE / 'runtime/kSpin/Tools_BandCalc.rs']),
                    **dict.fromkeys(reused_unit('read_scfout')['owned_globals'], 'read_scfout')}
    records = {}
    for folder, names, owned in ((PROGRAM, PROGRAM_UNITS, owners), ('runtime/kSpin', KSPIN_UNITS, kSpin_owners)):
        crate = Crate(args, folder, names)
        for name in names:
            row, specific, bodies = rows[name], {}, {}
            original = original_source(row, args.reference).read_bytes().decode()
            text, held, record = crate.join(row, original, lambda static: owned.get(static, PRIVATE), blank=False,
                                            condition=NOT_BUILT + (COPIED if name in UNITS else ''))
            if folder == PROGRAM:
                text = connect_native(text, name)
            if row['original_omp_directives']:
                text, specific['openmp'] = openmp_regions.restore(name, text, original, common, typed_tree(row),
                                                                  source_variants_openmp.restore)
            text = xc_grid_arguments.connect(name, text, record)
            text, functions = connect_functions(text, row['original_functions'])
            assert '#[no_mangle]' not in text, name
            if folder == PROGRAM:
                unprovided = {*FOREIGN_FUNCTION.findall(text)} & program_functions(args.runs) - provided
                assert not unprovided, (name, unprovided)
            else:
                text, specific['kSpin'] = restore_kSpin(name, 'plain', text, original, header, row['details'],
                                                        typed_tree(row))
            if name == 'TRAN_Band':
                # Only the test that turns the feature on defines these objects.
                assert not {*UNDECLARED} & {*held['private']}
                specific['undeclared_external_objects'] = UNDECLARED
            if name == 'TRAN_Calc_SurfGreen_Sanvito':
                # &BWORK of `char BWORK[n]` is the address of its elements, which the frontend keeps in a Vec.
                text = substituted(r'&raw mut BWORK\.as_mut_ptr\(\)(\s+as \*mut ::core::ffi::c_void)',
                                   r'BWORK.as_mut_ptr()\1', text)
                specific['VLA_address'] = '&BWORK -> BWORK.as_mut_ptr() (zggevx_ BWORK argument)'
            if name in HIDDEN:
                text = restore_hidden(name, text, original)
            if name == 'Unfolding_Bands.c':
                text, specific['mapr_bounds'] = guard_mapr(text, original)
            if name == 'Cluster_DFT_OptOrb':
                text = cluster_dos(text)
                specific['dos_intervals'] = dict(
                    original_lines=[[2737, 2743], [2794, 2797], [2984, 2990], [3083, 3086]],
                    reason='Use the sender endpoints for both ranks to avoid rounding down the last receive count.')
                specific['empty_dos_intervals'] = dict(
                    original_lines=[[2782, 2787], [2799, 2804], [3072, 3076], [3088, 3093]],
                    reason='For sAN > eAN use zero MPI count and the SD base without reading atom 0.')
            if row['details']['unrestored']:
                bodies = lost_loop_bodies(row)
                text, jumps = restore_loop_bodies('buildtabr4RN', text, bodies)
            for marker, (unit, _, lines, reason) in BOUNDARIES.items():
                if unit == name:
                    text = failing_boundary(text, marker, lines, reason)
                    specific.setdefault('failing_boundaries', []).append(marker)
            text = test_probe(text, name, functions)
            text = xc_grid_arguments.formatted(name, crate.path(name), text, record)
            text = occupation_providers.connect(name, crate.path(name), text, record)
            records[name] = dict(
                generation_record(row), **record, **crate.finish(name, text), rust_path=f'{folder}/{name}.rs',
                module=module_name(name), shared_globals=held['shared'],
                original_name_globals_with_Rust_module_linkage=held['private'],
                original_name_functions_with_Rust_module_linkage=functions,
                frontend_adaptation=row.get('utility_frontend_adaptation'),
                frontend_unrestored=row['details']['unrestored'], source_specific=specific)
            if bodies:
                records[name]['connected_scope_restoration'] = dict(
                    loop_bodies=bodies, loop_destinations=jumps,
                    proof=verified_scopes('buildtabr4RN', row, crate.path(name), crate.binding_parser))
    write_connection(args.output, units=records, numerical_acceptance=False)


if __name__ == '__main__':
    main()
