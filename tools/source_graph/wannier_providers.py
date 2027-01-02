"""Share the two CPU translations of the Wannier mesh operations."""
import json
import re

from command_archive import require_assertions, sha
from identifier_audit import rust_tokens
from output_grid import operations
from source_text import function_span, matches, replaced, replacements
from stress_providers import bindings, declarations, two_center_parameters

OWNER = 'Generate_Wannier'
CONSUMER = 'CWF2W90'
UNITS = (OWNER, CONSUMER)

# Numbered temporaries, common operation sequence and optional counted variant.
SHAPES = {
    'Shell_Structure': (2, 'bd170b12084726e05aac1088856bed17a7605e1a91bd11d670329354c30bb914', None),
    'Ascend_Ordering': (0, '6696b76f7dd1df9192b266bc16d484d226de0e9653e1f8c80f5db00b68460d1e', None),
    'Cal_Weight_of_Shell': (
        5, '5a354be4418203b1d58b83ed85eec900d9a874b41862afdd768ec5cea280897b',
        '5c7de4badb1b0aab13b000216eb9ea7d948fa3619259a1038d1d7a7b8b9750c5'),
    'Wigner_Seitz_Vectors': (
        1, '8a54e34fdf7403c092c1f297ce9250b3d913792345c7f2e2ad9e2af66d6c7e25',
        '98d91839dafb45bb2323ae7bca89e336a7c495ff3c4f799e3cb2e54628e223b7'),
}
INCREMENT = 'CGlobals::error_counter += 1;'
COUNT = 'if !Port_errors.is_null() { *Port_errors += 1; }'
IMPORT = f'use super::{OWNER}::Shell_Structure;'


def together(names):
    """Regenerate both sides even when a caller requests only one."""
    return names.union(UNITS) if names.intersection(UNITS) else names


def checked(text, unit, context, name):
    """Match the full signature and body before eliding the one extra store."""
    temporaries, plain, counted = SHAPES[name]
    start, end = function_span(text, name)
    body = text[start:end]
    public = unit == OWNER and name != 'Ascend_Ordering'
    assert body.startswith(('pub ' if public else '') + f'unsafe extern "C" fn {name}(')
    if public:
        assert text[:start].endswith('#[no_mangle]\n')
    matches(rf'\b{name}\s*\(', text, 3 if name == 'Wigner_Seitz_Vectors' else 2)
    local = body.removeprefix('pub ')
    canonical = local.replace('BohrR_Wannier', 'BohrR')
    if unit == CONSUMER and counted:
        assert operations(canonical, temporaries) == counted, name
        local = replaced(local, INCREMENT, '')
        canonical = local
    assert operations(canonical, temporaries) == plain, name
    # Follow the original spelling before comparing the two constant definitions.
    scope = bindings(context, rust_tokens(local, literals=True))
    return (start, end, body), json.dumps(scope, sort_keys=True).replace('BohrR_Wannier', 'BohrR')


def counted_entries(name, body):
    """Keep the public C ABI and count only the errors that CWF2W90 counted."""
    temporaries, plain, counted = SHAPES[name]
    signature, code = body.split('{', 1)
    entry = two_center_parameters(signature)
    names = re.findall(r'^    (\w+): ', entry, re.M)
    weight = name == 'Cal_Weight_of_Shell'
    assert len(names) == (7 if weight else 8)
    args = ', '.join(names)
    shared = 'Port_' + name
    helper = replaced(signature, f'pub unsafe extern "C" fn {name}(', f'pub(super) unsafe fn {shared}(')
    helper = replaced(helper, '\n)', '\n    Port_errors: *mut ::core::ffi::c_int,\n)')
    # Negative INFO returns before the positive-INFO diagnostic. The vector
    # search increments the counter before it finalizes MPI.
    offset = code.index('return 0 as ::core::ffi::c_int;' if weight else 'MPI_Finalize();')
    prefix = code[:offset]
    code = prefix + COUNT + '\n' + prefix.rsplit('\n', 1)[-1] + code[offset:]
    for statement, expected in (('', plain), (INCREMENT, counted)):
        expanded = signature.removeprefix('pub ') + '{' + replaced(code, COUNT, statement)
        assert operations(expanded, temporaries) == expected, name
    owner = signature + '{\n    ' + shared + '(' + args + ', ::core::ptr::null_mut())\n}\n\n' + helper + '{' + code
    caller = (entry.removeprefix('pub ') + '{\n    super::' + OWNER + '::' + shared +
              '(' + args + ', &raw mut CGlobals::error_counter)\n}')
    return owner, caller


def shared_declarations(owner, client):
    """Keep the original foreign declarations and share the public null constant."""
    # The order of these adjacent prototypes depends on the system dirent.h.
    directory = matches(r'^    fn (?:opendir|closedir|readdir)\(.*;$', client, 3)
    prototypes = [m[0] for m in directory]
    client = replaced(client, '\n'.join(prototypes), '\n'.join(sorted(prototypes)))
    null, = matches(r'^pub const NULL: .*;$', client)
    assert null[0] in owner
    return replaced(client, null[0], f'pub use super::{OWNER}::NULL;')


def connect(files, notes):
    """Validate both independently translated modules before replacing either one."""
    if not files.keys() & set(UNITS):
        return
    assert all(unit in files for unit in UNITS), 'connect both Wannier sources together'
    contexts = {u: declarations(files[u]) for u in UNITS}
    edits = {u: [] for u in UNITS}
    details = {}
    for name, (_, digest, counted) in SHAPES.items():
        original, left = checked(files[OWNER], OWNER, contexts[OWNER], name)
        duplicate, right = checked(files[CONSUMER], CONSUMER, contexts[CONSUMER], name)
        assert left == right, f'check the declarations used by {name}'
        if counted:
            assert all('Port_' + name not in files[u] for u in UNITS)
            owner, caller = counted_entries(name, original[2])
            edits[OWNER].append((*original, owner))
        else:
            # Only Shell_Structure calls the private ordering procedure.
            caller = '' if name == 'Ascend_Ordering' else IMPORT
        edits[CONSUMER].append((*duplicate, caller))
        details[name] = dict(operations=digest, bindings=sha(left.encode()), counter_case=counted)
    for unit in UNITS:
        files[unit] = replacements(files[unit], edits[unit])
        notes[unit]['wannier_mesh'] = dict(provider=OWNER, functions=details)
    files[CONSUMER] = shared_declarations(files[OWNER], files[CONSUMER])


def definitions(path, text):
    """Include the actual shared declarations in the CWF2W90 parameter audit."""
    if path.stem != CONSUMER:
        return text
    require_assertions()
    try:
        assert text.count(IMPORT) == 1 and 'Ascend_Ordering' not in text
        owner = path.with_name(OWNER + '.rs').read_text(encoding='utf-8')
        context = declarations(owner)
        for name, (_, _, counted) in SHAPES.items():
            if counted:
                continue
            (_, _, body), _ = checked(owner, OWNER, context, name)
            text += '\n' + body.removeprefix('pub ')
    except (OSError, AssertionError, IndexError) as error:
        raise ValueError(f'Invalid shared mesh functions in {path.name}') from error
    return text
