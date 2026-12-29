"""Build the pinned conversion tools from local inputs in a fresh private directory."""
from pathlib import Path
import argparse
import json
import os
import subprocess
import sys
import tarfile
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from command_archive import file_sha, new_output
from site_environment import (C2RUST_PATCH, C2RUST_VERSION, SOURCES, TOOL_INPUT, cargo, reference,
                              require_step, runs, setting, source_digest, tool_inputs, verify_sources)


def input_crate(folder, name, digest, dest):
    """Extract ordinary files from one verified package, preserving its release directory."""
    release = f'{name}-{C2RUST_VERSION}'
    path = folder / (release + '.crate')
    if file_sha(path) != digest:
        raise ValueError(f'unexpected package contents for {release}')
    with tarfile.open(path, 'r:gz') as src:
        seen = set()
        for member in src:
            parts = Path(member.name).parts
            if (not parts or parts[0] != release or '..' in parts or member.name in seen
                    or member.type not in (tarfile.REGTYPE, tarfile.AREGTYPE, tarfile.DIRTYPE)):
                raise ValueError(f'unexpected archive entry in {release}')
            seen.add(member.name)
            src.extract(member, dest, filter='data')
    (dest / release).rename(dest / name)


def patch(root, cfg):
    if file_sha(C2RUST_PATCH) != cfg['patch_sha256']:
        raise ValueError('unexpected patch digest')
    for state in ('before', 'after'):
        if state == 'after':
            subprocess.run(['patch', '-p1', '--batch', '--fuzz=0', '-i', C2RUST_PATCH], cwd=root, check=True)
        for path, expected in cfg['changes'].items():
            if file_sha(root / path) != expected[state]:
                raise ValueError(f'{state} patch mismatch for {path}')


def redirect_transpiler(lock, checksum):
    """Remove only the registry locator of the version selected by the local path override."""
    original = lock.read_text()
    expected = tomllib.loads(original)
    package, = (p for p in expected['package'] if p['name'] == 'c2rust-transpile')
    if (package['version'] != C2RUST_VERSION or package['checksum'] != checksum
            or not package['source'].startswith('registry+')):
        raise ValueError('unexpected transpiler lock entry')
    sections = original.split('[[package]]')
    index = expected['package'].index(package) + 1
    section = sections[index]
    for key in ('source', 'checksum'):
        line = f'{key} = "{package.pop(key)}"\n'
        if section.count(line) != 1:
            raise ValueError('unexpected lock file format')
        section = section.replace(line, '')
    sections[index] = section
    updated = '[[package]]'.join(sections)
    if tomllib.loads(updated) != expected:
        raise ValueError('unexpected dependency change in the patched compiler')
    lock.write_text(updated)


def describe(path):
    path = path.resolve(strict=True)
    if not path.is_file() or not os.access(path, os.X_OK):
        raise ValueError(f'expected an executable file at {path}')
    return dict(path=str(path), sha256=file_sha(path))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--crates', type=Path, required=True, help='directory holding both release archives')
    parser.add_argument('--tinycbor', type=Path, required=True, help='local bare TinyCBOR repository')
    parser.add_argument('--program', type=Path, required=True, help='unstripped original openmx executable')
    args = parser.parse_args()
    require_step()
    digest = source_digest()
    verify_sources(reference())
    root = runs()
    if any(root.iterdir()):
        raise ValueError('OPENMX_RUNS must be empty for the initial build')
    fingerprints = tool_inputs()
    cfg = json.loads(TOOL_INPUT.read_bytes())
    native = cfg['tinycbor']
    mirror = args.tinycbor.resolve(strict=True)
    git = ['git', '--git-dir', mirror]
    git_env = dict(os.environ, GIT_NO_LAZY_FETCH='1', GIT_ALLOW_PROTOCOL='file', GIT_TERMINAL_PROMPT='0')
    if subprocess.check_output([*git, 'rev-parse', '--is-bare-repository'], env=git_env).strip() != b'true':
        raise ValueError('provide a local bare TinyCBOR repository')
    subprocess.run([*git, 'cat-file', '-e', native['commit'] + '^{commit}'], env=git_env, check=True)
    binaries = {'openmx': describe(args.program), 'clang': describe(setting('CLANG_PATH'))}
    for name, checksum in [('c2rust', cfg['crate']['sha256']),
                           ('c2rust-transpile', cfg['transpile_crate_sha256'])]:
        input_crate(args.crates, name, checksum, root)
    patch(root, cfg)
    work = root / 'tmp'
    work.mkdir(mode=0o700)
    environment = dict(git_env, CARGO_NET_OFFLINE='true', TMPDIR=str(work), GIT_CONFIG_COUNT='1',
                       GIT_CONFIG_KEY_0=f'url.{mirror.as_uri()}.insteadOf', GIT_CONFIG_VALUE_0=native['url'])
    environment.pop('LD_PRELOAD', None)

    def package_command(verb, package, output, *flags):
        cargo(verb, '--manifest-path', package / 'Cargo.toml', '--target-dir', root / output,
              *flags, cwd=root, env=environment)

    # The path override changes the lock entry of exactly one package.
    redirect_transpiler(root / 'c2rust/Cargo.lock', cfg['transpile_crate_sha256'])
    package_command('build', root / 'c2rust', 'compiler-target', '--release', '--bin', 'c2rust', '--bin', 'c2rust-transpile')
    for name in ('c2rust', 'c2rust-transpile'):
        binaries[name] = describe(root / 'compiler-target/release' / name)
    for verb in ('test', 'build'):
        package_command(verb, HERE / 'parsers', 'parser-target')
    for name in ('binding-parser-v4', 'raw-borrow-spans-v2'):
        binaries[name] = describe(root / 'parser-target/debug' / name)
    if fingerprints != tool_inputs() or digest != source_digest():
        raise ValueError('tool sources changed during the build')
    report = dict(binaries=binaries, sources=file_sha(SOURCES), source_digest=digest, tool_inputs=fingerprints)
    with os.fdopen(new_output(root / 'tools.json'), 'w') as out:
        json.dump(report, out, indent=2)
        out.write('\n')


if __name__ == '__main__':
    main()

