"""Keep the four original spectrum utilities' declarations and source branches.

Numerical and I/O bodies are emitted by the existing original-name frontend.
The generation-only declarations below have no implementation: the spectra
markers are removed before compilation, and dsygv_ is the external LAPACK ABI.
"""
import hashlib
from pathlib import Path
import re

from source_text import block_end, function_names, original_tokens
from identifier_audit import rust_tokens
from unit_connection import adapted_frontend, constant_uses, only, restore_scope, source_scopes, verify_constants


SOURCE_SHA256 = {
    'spectra': '25d18ab5e80be7e1dca067ef3780451b9b8c58f010c1e45e88c648258df3bbfc',
    'intensity_map': 'e24574ccaac0cbc1a688da018227871371df2613c25321209bcf881969209205',
    'tp': '2ca534ee42d4144c98ff1f34ac1136caa172898e4cc83f286be956f1691523b4',
    'zero_fermi': '7fd63b6fda92a69414cdf38a34d006c0f32cc74d5a765ddfe601d6aba5872d7a',
}


def prepare_frontend(name, data, folder):
    """Give the frontend the missing declarations; markers keep the branches of spectra that it would drop."""
    assert name in ('spectra', 'zero_fermi')
    assert hashlib.sha256(data).hexdigest() == SOURCE_SHA256[name]
    source = data.decode()
    if name == 'zero_fermi':
        assert re.search(r'\bdsygv_\(\s*&itype,\s*&jobz,\s*&uplo,\s*&n,\s*a,\s*&lda,\s*b,\s*&ldb,\s*zp,\s*work,\s*&lwork,\s*&info\)', source)
        assert re.search(r'static long int itype=1;', source)
        assert re.search(r'static long int n,lda,ldb,lwork,info;', source)
        declarations = ('int dsygv_(long int *itype, char *jobz, char *uplo, '
                        'long int *n, double *a, long int *lda, double *b, '
                        'long int *ldb, double *zp, double *work, '
                        'long int *lwork, long int *info);\n')
        active = source
        correspondence = dict(
            external_function='dsygv_', original_implicit_return_type='int',
            arguments=['itype', 'jobz', 'uplo', 'n', 'a', 'lda', 'b', 'ldb', 'zp', 'work', 'lwork', 'info'],
            original_integer_storage='long int', numerical_body_edits=0,
            boundary='The original pointer storage is retained. This declaration does not convert the original long-int caller into an ILP64 LAPACK implementation.')
    else:
        declarations = ('int Port_spectra_diagnostic_marker(void);\n'
                        'void Port_spectra_comma_marker(char *port_value);\n')
        active, diagnostics = re.subn(r'\bif\s*\(0\)', 'if (Port_spectra_diagnostic_marker())', source)
        assert diagnostics == 2
        active, comma = re.subn(r'if\s*\(argv\[1\],"\.xanes"\)',
                               'if (Port_spectra_comma_marker(argv[1]),".xanes")', active)
        assert comma == 1
        correspondence = dict(
            constant_false_diagnostics=diagnostics, comma_left_operand=comma,
            markers_have_no_implementation=True,
            restoration_required_before_compilation=True,
            original_sscanf_format_and_five_actual_pointers_unchanged=True)
    return adapted_frontend(name, data, folder, correspondence, declarations, active.encode())


def restore_generated_scopes(text, scopes):
    """Put the body of the while that reads the rows of a file back into its scope."""
    missing = only((row for row in scopes if row['event'] == 'unrestored'), 'XANES')
    assert missing['kind'].startswith('Compound('), missing
    text = restore_scope(text, 'XANES', r'while !fgets\([^{}]*\)\s*\.is_null\(\)\s*\{(?=\s*let mut p\s*:)',
                         missing['stmt_id'], ('port_spectra_read_rows', 'continue', 1))
    return text, dict(original_frontend_scope_event=missing, loop_label='port_spectra_read_rows')


def restore(name, text, original):
    """Restore actual original macro uses and remove translation-only markers."""
    assert hashlib.sha256(original.encode()).hexdigest() == SOURCE_SHA256[name]
    tokens = original_tokens(original)
    functions = function_names(text)
    expected_functions = {
        'spectra': ['main', 'XANES'], 'intensity_map': ['main'],
        'tp': ['main', 'qsort_double_int', 'dlists_cmp'], 'zero_fermi': ['main'],
    }[name]
    assert functions == expected_functions, (name, functions)
    records = dict(original_sha256=SOURCE_SHA256[name], original_functions=functions,
                   helper_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest())
    if name == 'spectra':
        text, n = re.subn(r'\bfn\s+Port_spectra_diagnostic_marker\(\s*\)\s*->\s*::core::ffi::c_int\s*;', '', text)
        assert n == 1
        text, n = re.subn(r'\bPort_spectra_diagnostic_marker\(\s*\)', '0 as ::core::ffi::c_int', text)
        assert n == 2
        text, n = re.subn(r'\bfn\s+Port_spectra_comma_marker\([^;]*\);', '', text)
        assert n == 1
        pattern = (r'Port_spectra_comma_marker\(\s*'
                   r'(\*argv\.offset\(1 as ::core::ffi::c_int as isize\))\s*,?\s*\);')
        text, n = re.subn(pattern, r'let _ = \1;', text)
        assert n == 1
        assert 'Port_spectra_' not in text
        # The original comma condition is a non-null string literal. Keep it
        # verbatim as a condition, with a lint allowance on this statement only.
        text, n = re.subn(r'(    if !\(b"\.xanes\\0" as \*const u8 as \*const ::core::ffi::c_char\)\.is_null\(\) \{)',
                          r'    #[allow(useless_ptr_null_checks)]\n\1', text)
        assert n == 1
        assert len(re.findall(r'if 0 as ::core::ffi::c_int != 0', text)) == 2
        assert text.count('b"rEx=%15.12f rEy=%15.12f rEz=%15.12f\\n\\0"') == 2
        assert text.count('b"iEx=%15.12f iEy=%15.12f iEz=%15.12f\\n\\0"') == 2
        assert text.count('b"gwidth=%15.12f\\n\\0"') == 2
        uses = constant_uses(original, {'eV2Hartree': '27.2113845'})
        assert uses == {'eV2Hartree': 1}, uses
        verify_constants(text, {'eV2Hartree': '27.2113845'}, uses)
        records.update(constant_false_diagnostics=2, comma_left_operand=1,
                       eV2Hartree_actual_uses=1,
                       original_literal_pointer_condition=True,
                       original_sscanf_format_and_five_actual_pointers_unchanged=True)
    if name in ('spectra', 'intensity_map'):
        expected = 5 if name == 'spectra' else 2
        assert tokens.count('NULL') == expected
        # The frontend lowers pointer != NULL to a negated is_null call.
        text, direct = re.subn(r'!(fp[12])\.is_null\(\)', r'\1 != NULL.cast::<FILE>()', text)
        text, fgets = re.subn(r'!fgets\(([\s\S]*?)\)\s*\.is_null\(\)',
                             r'fgets(\1) != NULL.cast::<::core::ffi::c_char>()', text)
        assert direct + fgets == expected, (name, direct, fgets)
        assert rust_tokens(text).count('NULL') == expected + 1
        assert re.search(r'pub const NULL: \*mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>\(\);', text)
        records['NULL_actual_uses'] = expected
    if name == 'intensity_map':
        assert tokens.count('EOF') == 1 and rust_tokens(text).count('EOF') == 2
        assert re.search(r'pub const EOF: ::core::ffi::c_int = -\(1 as ::core::ffi::c_int\);', text)
        assert 'ret != EOF' in text
        records['EOF_actual_uses'] = 1
    if name == 'tp':
        assert re.search(r'fn dlists_cmp\(\s*mut x: \*const dlists,\s*mut y: \*const dlists,', text)
        assert re.search(r'\bqsort\(\s*AB as \*mut ::core::ffi::c_void,\s*n as size_t,\s*::core::mem::size_of::<dilists>\(\)', text)
        assert 'dlists_cmp as unsafe extern "C" fn(*const dlists, *const dlists)' in text
        records['original_qsort_comparator_cast'] = 'dlists comparator over dilists storage; only the first double a is read'
    if name == 'zero_fermi':
        for variable in ('itype', 'n', 'lda', 'ldb', 'lwork', 'info'):
            assert re.search(r'\bstatic mut '+variable+r': ::core::ffi::c_long\s*=', text), variable
        records['original_LAPACK_integer_storage'] = 'long int for itype, n, lda, ldb, lwork, info'
    if name != 'zero_fermi':
        start = text.index('pub unsafe fn main(')
        brace = text.index('{', start)
        body = text[brace:block_end(text, brace)]
        assert re.search(r'return 0;\s*\}$', body)
        records['C99_main_fallthrough'] = 'return 0'
    return text, records


def verify_connected_references(name, before, after, before_text, after_text):
    """Compare lexical binding identities after only the recorded adaptations.

    The frontend already checks the original C declaration IDs and complete
    labelled scope paths. These comparisons retain those bindings and references
    in the final connected/ formatted source, excluding only the three removed
    marker calls and the explicitly restored unbound NULL references.
    """
    assert [f['name'] for f in before['functions']] == [f['name'] for f in after['functions']]
    records = []
    for left, right in zip(before['functions'], after['functions'], strict=True):
        assert not left['unparsed_macros'] and not right['unparsed_macros']
        old = [(b['name'], b['id']) for b in left['bindings']]
        new = [(b['name'], b['id']) for b in right['bindings']]
        assert old == new, (name, left['name'], 'bindings')
        for a, b in zip(left['bindings'], right['bindings'], strict=True):
            assert source_scopes(before_text, left, a) == source_scopes(after_text, right, b), (name, left['name'], a['name'], 'source scopes')
        old = [(r['name'], r['binding']) for r in left['references']]
        new = [(r['name'], r['binding']) for r in right['references']]
        removed = {}
        if name == 'spectra':
            for marker, count, function in (
                ('Port_spectra_diagnostic_marker', 2, 'XANES'),
                ('Port_spectra_comma_marker', 1, 'main'),
            ):
                expected = count if left['name'] == function else 0
                assert old.count((marker, None)) == expected
                assert (marker, None) not in new
                old = [r for r in old if r != (marker, None)]
                if expected:
                    removed[marker] = expected
        added = (5 if name == 'spectra' and left['name'] == 'XANES' else
                 2 if name == 'intensity_map' and left['name'] == 'main' else 0)
        if added:
            assert ('NULL', None) not in old and new.count(('NULL', None)) == added
            new = [r for r in new if r != ('NULL', None)]
        assert old == new, (name, left['name'], 'lexical references')
        records.append(dict(function=left['name'], bindings=len(left['bindings']),
                            lexical_references=len(right['references']),
                            removed_unbound_markers=removed, added_unbound_NULL=added))
    return records
