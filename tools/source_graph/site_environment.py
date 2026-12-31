"""Locations and source checks shared by the generator and its tool builder."""
from functools import lru_cache
from io import StringIO
from pathlib import Path
import json
import os
import re
import subprocess
import sys

from command_archive import file_sha, require_assertions, sha

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from update_progress import group_units, source_rows

PACKAGE = HERE.parents[1]
SOURCES = PACKAGE / 'SOURCES.tsv'
TOOL_INPUT = HERE / 'generator_toolchain/toolchain.json'
C2RUST_VERSION = '0.22.1'
C2RUST_PATCH = TOOL_INPUT.with_name(f'c2rust-{C2RUST_VERSION}.patch')


def allocated_step(environment, hostname):
    """Recognize a Slurm step or a host listed in the PBS allocation."""
    if environment.get('SLURM_JOB_ID') and environment.get('SLURM_STEP_ID'):
        return True
    nodefile = environment.get('PBS_NODEFILE')
    if not environment.get('PBS_JOBID') or not nodefile or not hostname:
        return False
    path = Path(nodefile)
    if not path.is_absolute():
        return False
    try:
        if not path.is_file():
            return False
        with path.open('r', encoding='ascii') as stream:
            hosts = {line.strip().lower() for line in stream if line.strip()}
    except (OSError, UnicodeError, ValueError):
        return False
    host = hostname.lower()
    if host in hosts:
        return True
    short = host.split('.', 1)[0]
    return bool(short) and any(node.split('.', 1)[0] == short and ('.' not in node or '.' not in host)
                               for node in hosts)


def require_step():
    """Keep conversion inside the allocation and omit host identifiers from reports."""
    require_assertions()
    if not allocated_step(os.environ, os.uname().nodename):
        raise SystemExit('run this operation in a Slurm job step or on an allocated PBS host')
    os.umask(0o077)
    return dict(scheduler_step=True)


def setting(name):
    value = os.environ.get(name)
    if not value or not Path(value).is_absolute():
        raise SystemExit(f'set {name} to an absolute path')
    return Path(value)


def reference():
    path = setting('OPENMX_REFERENCE').resolve(strict=True)
    if path == PACKAGE or path.is_relative_to(PACKAGE) or PACKAGE.is_relative_to(path):
        raise ValueError('use a separate upstream source directory')
    return path


def private_directory(path):
    if path != path.resolve(strict=True) or not path.is_dir():
        raise ValueError('use an absolute directory without symbolic links')
    st = path.stat()
    if st.st_uid != os.getuid() or st.st_mode & 0o077:
        raise ValueError('use an owner-only directory (mode 0700)')
    for tree in (PACKAGE, reference()):
        if path.is_relative_to(tree) or tree.is_relative_to(path):
            raise ValueError('keep work directories separate from both source trees')
    return path


def runs():
    return private_directory(setting('OPENMX_RUNS'))


def require_generation():
    step = require_step()
    os.environ['TMPDIR'] = str(private_directory(runs() / 'tmp'))
    return step


def new_output_directory(path):
    """Create a fresh private sibling of other runs, outside both source trees."""
    return fresh_directory(path, runs())


def fresh_directory(path, *excluded):
    folder = path.absolute()
    private_directory(folder.parent)
    if any(folder.is_relative_to(root) for root in excluded) or folder.name in ('', '.', '..'):
        raise ValueError('use a fresh output directory outside existing work areas')
    folder.mkdir(mode=0o700)
    return private_directory(folder)


def check_arguments(args):
    """The lower-level commands can only use the configured roots and external outputs."""
    require_generation()
    if args.reference != reference() or args.runs != runs():
        raise ValueError('command inputs disagree with the configured roots')
    if args.output != args.output.resolve() or args.output.is_relative_to(args.runs):
        raise ValueError('invalid output directory')
    private_directory(args.output if args.output.is_dir() else args.output.parent)


def source_file(name):
    p = Path(name)
    return (p.parts[:1] == ('source',) and p.suffix.lower() in ('.c', '.h', '.cpp', '.f', '.f90')
            or name in ('DFT_DATA19/PAO/mpao.c', 'source/makefile'))


@lru_cache(maxsize=1)
def _source_inventory(content):
    """Validate one snapshot for both the generation index and the build receipts."""
    reader = source_rows(StringIO(content.decode('utf-8'), newline=''))
    columns = reader.fieldnames
    if not columns or len(columns) != len(set(columns)):
        raise ValueError('missing or duplicate source inventory columns')
    rows = list(reader)
    pins, pairs = {}, set()
    for name, mappings in group_units(rows).items():
        if source_file(name):
            pairs.update((name, row['local_file']) for row in mappings)
            pins[name] = mappings[0]['upstream_sha256']
    if not pins:
        raise ValueError('empty source inventory')

    # Keep the original order even when mappings for one source are interleaved.
    values = [[value for key, value in row.items() if key != 'port_status'] for row in rows]
    return (pins, pairs), sha(json.dumps([columns, values], separators=(',', ':')).encode())


@lru_cache(maxsize=1)
def input_index():
    return _source_inventory(SOURCES.read_bytes())[0]


def source_digest():
    """Hash every inventory column and all values except the validated review status."""
    return _source_inventory(SOURCES.read_bytes())[1]


def upstream_bytes(root, name):
    pins, _ = input_index()
    if name not in pins:
        raise ValueError(f'unlisted upstream file {name}')
    path = root / name
    if path != path.resolve(strict=True) or not path.is_file():
        raise ValueError(f'unsafe upstream file {name}')
    content = path.read_bytes()
    if sha(content) != pins[name]:
        raise ValueError(f'upstream source differs at {name}')
    return content


def verify_sources(root):
    """Original declarations use the entire source directory. Check it before generation."""
    if not (root / 'source').is_dir() or (root / 'source').is_symlink():
        raise ValueError('missing original source directory or symbolic link')
    pins, _ = input_index()
    for path in (root / 'source').rglob('*'):
        name = path.relative_to(root).as_posix()
        if path.is_symlink() or (path.is_file() and source_file(name) and name not in pins):
            raise ValueError(f'unexpected input {name}')
    for name in pins:
        upstream_bytes(root, name)
    return len(pins)


def tool_inputs():
    """Identify the exact recipe and parser sources used to build the binaries."""
    root = TOOL_INPUT.parent
    files = [TOOL_INPUT, root / 'build_toolchain.py', C2RUST_PATCH,
             root / 'parsers/Cargo.toml', root / 'parsers/Cargo.lock',
             *sorted((root / 'parsers/src').rglob('*.rs'))]
    if any(p.resolve(strict=True) != p for p in files):
        raise ValueError('symbolic links in tool inputs')
    return {p.relative_to(root).as_posix(): file_sha(p) for p in files}


@lru_cache(maxsize=1)
def receipt(folder):
    root = private_directory(folder)
    path = root / 'tools.json'
    if path.is_symlink() or not path.is_file():
        raise ValueError('missing tool receipt')
    data = json.loads(path.read_bytes())
    if (not re.fullmatch('[a-f0-9]{64}', data.get('sources', '')) or data.get('source_digest') != source_digest()
            or data.get('tool_inputs') != tool_inputs()):
        raise ValueError('tool receipt is out of date')
    return data


@lru_cache(maxsize=None)
def binary(name, folder):
    row = receipt(folder)['binaries'][name]
    path = Path(row['path'])
    if (not path.is_absolute() or path != path.resolve(strict=True) or not path.is_file()
            or not os.access(path, os.X_OK) or file_sha(path) != row['sha256']):
        raise ValueError(f'{name} differs from the tool receipt')
    return path


def cargo(verb, *arguments, cwd=PACKAGE, **options):
    """Use the checked-in lockfile and local dependencies for every Cargo command."""
    subprocess.run(['cargo', verb, '--locked', '--offline', *arguments], check=True, cwd=cwd, **options)


def single_worker_environment(tempdir):
    return {k: v for k, v in os.environ.items()
            if k not in ('LD_PRELOAD', 'OPENMX_INPUT_STOP', 'GCOV_PREFIX', 'GCOV_PREFIX_STRIP',
                         'PORT_SOURCE_VARIANT', 'PORT_SOURCE_VARIANT_THREADS', 'PORT_REPEATABLE')
            and not (k.startswith('OPENMX_') and k.endswith('_SNAPSHOT'))} | dict(
        TMPDIR=str(tempdir), LC_ALL='C', PYTHONDONTWRITEBYTECODE='1', OMP_NUM_THREADS='1',
        OMP_DYNAMIC='FALSE', OPENBLAS_NUM_THREADS='1', MKL_NUM_THREADS='1', BLIS_NUM_THREADS='1',
        GOTO_NUM_THREADS='1')


def step_environment(folder):
    require_step()
    clang = binary('clang', folder)
    binary('c2rust-transpile', folder)
    return single_worker_environment(private_directory(folder / 'tmp')) | dict(
        CLANG_PATH=str(clang), C2RUST_PORT_DECL_MAP='1', C2RUST_PORT_PRESERVE_SCOPES='1')

