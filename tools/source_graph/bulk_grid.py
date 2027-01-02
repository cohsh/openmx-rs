"""Share the bulk MO grid and retain the two file encodings after XC channel selection."""
from command_archive import file_sha, sha
from source_text import block_end, function_span, matches, operation_text, replacements, substituted, tokens_pattern
from unit_connection import PACKAGE

HELPER = 'runtime/source/port_bulk_grid.rs'
DIGESTS = {
    'OutData': '4865f245fbb4281f7b462f272497af73977e0d67d97e4af42c131db60bd15b86',
    'OutData_Binary': 'e3e27c56d3bd4dcec1a01897a468cb0ce83d372da1ca6ecbc3812eb96e76253a',
}


def orbitals(body):
    """The two localized-orbital writers visit each diagonal spin in order."""
    test = 'spinmax = super::Set_XC_Grid::Port_xc_grid::spin_limit(CGlobals::SpinP_switch);'
    initial = 'spin = 0 as ::core::ffi::c_int; while spin <= spinmax {'
    body = substituted(tokens_pattern('let mut spinmax: ::core::ffi::c_int = 0;'), '', body)
    body = substituted(tokens_pattern(test), '', body)
    head, = matches(tokens_pattern(initial), body)
    end = block_end(body, head.end() - 1)
    assert 'spin' not in body[end:] and 'spinmax' not in body[head.end():end]
    loop = substituted(tokens_pattern('spin += 1;'), '', body[head.end():end])
    return (body[:head.start()] + 'for spin in 0..=super::Set_XC_Grid::Port_xc_grid::spin_limit(CGlobals::SpinP_switch) {'
            + loop + body[end:])


def clear_counts(body):
    """Only reset the count array. The next ID use assigns the owner."""
    loop = tokens_pattern('''ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            *CGlobals::Num_Snd_Grid_A2B.offset(ID as isize) = 0 as ::core::ffi::c_int;
            ID += 1;
        }''')
    match, = matches(loop, body)
    rest = body[match.end():]
    assert rest[rest.index('ID'):].startswith('ID = ')
    return substituted(loop, 'CGlobals::Num_Snd_Grid_A2B.write_bytes(0, numprocs as usize);', body)


def connect(name, text, record):
    """Check the complete original entry before replacing allocations, reductions and file writes."""
    binary = name == 'OutData_Binary'
    start, end = function_span(text, 'out_Bulk_MO')
    body = text[start:end]
    assert sha(operation_text(body).encode()) == DIGESTS[name], name
    title = 'Print_CubeTitle(fp.cast(), 1, energy);' if binary else 'Print_CubeTitle(fp, 1, energy, 0.0);'
    module = '' if binary else 'pub(super) mod Port_bulk_grid { include!("../port_bulk_grid.rs"); }\n'
    worker = f"""super::OutData::Port_bulk_grid::write({str(binary).lower()}, Port_cube_writer.extension,
        |spin| super::Set_XC_Grid::Port_xc_grid::spin_limit(spin),
        |fp, energy| unsafe {{ {title} }});"""
    result = module + body[:body.index('{') + 1] + worker + '}'
    changes = [(start, end, body, result)]
    if not binary:
        for entry in ('out_LNAO', 'out_LNBO', 'Set_Partial_Density_Grid'):
            a, b = function_span(text, entry)
            patch = clear_counts if entry == 'Set_Partial_Density_Grid' else orbitals
            changes.append((a, b, text[a:b], patch(text[a:b])))
    record['bulk_grid'] = dict(provider='OutData', operations_sha256=DIGESTS[name],
                               helper_source=HELPER, helper_sha256=file_sha(PACKAGE / HELPER))
    return replacements(text, changes)
