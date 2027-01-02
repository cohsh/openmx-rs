"""Share the distribution loops that the cluster and band matrix builders have in common."""
from command_archive import file_sha, sha
from site_environment import PACKAGE
from source_text import forwarding_parameters, function_span, operation_text


CLUSTER = 'Hamiltonian_Cluster_NC_Hs2'
VARIANT = 'Hamiltonian_NC_Hs2'
INDICES = 'trans_indices_n_to_n2'
NONCOLLINEAR = (CLUSTER, VARIANT, 'Overlap_Cluster_NC_Ss2', 'Hamiltonian_Band_NC_Hs2', 'Overlap_Band_NC_Ss2')
INDEX_DIGEST = '2b07941b6cb4da2420df72543c96707a65ebf216b6c05a733fe2e26fdaf5eea8'
# The scalar overlap always writes the local block. The Hamiltonian writes it for spin == myworld1.
# The two noncollinear cluster Hamiltonians differ only in clearing Hs2 before unpacking it.
EXCHANGE = 'runtime/source/port_matrix.rs'
EXCHANGE_SHA256 = 'e4b74c1246dc599d0c21dd4c1d75e65ebd487697d1750bd5cdd7c26ef44ab6d8'
ASSEMBLY = {
    'Hamiltonian_Band_NC_Hs2': '90297282978d898fdaef714dc8d45ca6d5d3611fdf742f69c0246afa4f02a2cb',
    'Overlap_Band_NC_Ss2': '891b1bb4c8cfe0d31472161f393ae3b9fb80f8f2db6c6837a7c30df64b557c9f',
    'Overlap_Cluster_NC_Ss2': '316e3cea2026b64316b1178575059668200e499e72c3e1d35b5882d05f7cbb8c',
    'Hamiltonian_Cluster_Hs': '683ab9f7ee2dd88cc2ae5635bc79756b8c51b804bbe4cd5cae37d29adbb7b623',
    'Overlap_Cluster_Ss': 'd5cb1770ac4164baafa2ff0202e48928b27592f5703698bd873ad5f819852c12',
    CLUSTER: '107b5d61c1f5ae718d175b7eb8c7a90636054499ee1a9774ae1d478338a619bd',
    VARIANT: '9c57fb7b51534fb599728bf1c2e72adfda3e38bb85c1499045b3aaa1a907d2f9',
}
UNITS = frozenset(ASSEMBLY)


def provider(name):
    """The additional program module needed to regenerate a shared matrix operation."""
    if name == 'Overlap_Cluster_Ss':
        return 'Hamiltonian_Cluster_Hs'
    if name in NONCOLLINEAR and name != CLUSTER:
        return CLUSTER
    return None


def definitions(path):
    """Include the actual index function in a consumer's C parameter check."""
    text = path.read_text(encoding='utf-8')
    owner = provider(path.stem)
    if owner != CLUSTER:
        return text
    target = 'Port_matrix::exchange'
    if f'super::{owner}::{target}' not in text:
        raise ValueError(f'Missing shared call or import of {target}')
    try:
        shared = path.with_name(owner + '.rs').read_text(encoding='utf-8')
        a, b = checked(shared, INDICES, INDEX_DIGEST)
    except (OSError, AssertionError) as error:
        raise ValueError(f'Cannot verify {owner}::{INDICES}') from error
    return text + '\n' + shared[a:b]


def checked(text, name, digest):
    start, end = function_span(text, name)
    assert sha(operation_text(text[start:end]).encode()) == digest, f'Review changed operations in {name}'
    return start, end


def forwarding_unit(text, owner, start, signature, call):
    """Forward through the provider's ABI types without redeclaring its globals."""
    assert text[:start].rstrip().endswith('#[no_mangle]')
    assert text.count('#[no_mangle]') == 1
    notice = text[:text.index('extern "C" {')]
    return (notice + f'pub use super::{owner}::*;\n\n'
            + '#[no_mangle]\n' + signature + call + '}\n')


def connect(name, text):
    """Keep each original signature. Check every MPI operation before routing to the shared implementation."""
    start, end = checked(text, name, ASSEMBLY[name])
    if name == 'Hamiltonian_Cluster_Hs':
        return text
    opening = text.index('{', start)
    signature = forwarding_parameters(text[start:opening+1]).replace('::core::ffi::c_double', 'f64')
    owner = provider(name)
    if name == 'Overlap_Cluster_Ss':
        call = f'super::{owner}::{owner}(OLP0, Ss, MP, myworld1, myworld1)'
        return forwarding_unit(text, owner, start, signature, call)

    assert name in NONCOLLINEAR and file_sha(PACKAGE / EXCHANGE) == EXCHANGE_SHA256
    # Keep each C pointer type at its public entry. Both complex components are C doubles.
    layout = '#[repr(C)]pubstructdcomplex{pubr:::core::ffi::c_double,pubi:::core::ffi::c_double,}'
    assert layout in operation_text(text)
    a, b = checked(text, INDICES, INDEX_DIGEST)
    assert a > end
    if name == CLUSTER:
        text = text[:a] + 'pub(super) ' + text[a:]
        text += '\npub(super) mod Port_matrix { include!("../port_matrix.rs"); }\n'
    module = f'super::{owner}::Port_matrix' if owner else 'Port_matrix'
    band = '_Band_' in name
    comm = 'Some(mpi_commWD)' if band else 'None'
    if name.startswith('Overlap'):
        payload = 'ComplexOverlap(Ss)' if band else 'RealOverlap(Ss)'
        output = 'Ss2'
    else:
        payload = ('Band([Hs11, Hs22, Hs12])' if band else
                   'Cluster { real: [rHs11, rHs22, rHs12], imag: [iHs11, iHs22, iHs12] }')
        output = 'Hs2'
    clear = 'false' if name == VARIANT else 'true'
    call = f'{module}::exchange({module}::Blocks::{payload}, {output}, {comm}, {clear})'
    if owner:
        return forwarding_unit(text, owner, start, signature, call)
    return text[:start] + signature + call + text[end-1:]
