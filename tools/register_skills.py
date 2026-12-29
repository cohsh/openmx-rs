"""Link bundled porting skills into this checkout's Codex discovery directory."""
import argparse
import os
from pathlib import Path


def register(root, *, check=False):
    sources = sorted((root / 'skills').glob('openmx-rs-*'))
    if not sources:
        raise ValueError('No bundled porting skills found')
    directory = root / '.agents' / 'skills'
    for parent in (directory.parent, directory):
        if parent.is_symlink() or (parent.exists() and not parent.is_dir()):
            raise ValueError(f'Expected a local directory at {parent}')
    pending = []
    for source in sources:
        skill = source / 'SKILL.md'
        if not skill.is_file() or skill.resolve() != skill:
            raise ValueError(f'Invalid skill at {source}')
        link = directory / source.name
        if link.is_symlink() and link.resolve() == source:
            continue
        if link.is_symlink() or link.exists():
            raise ValueError(f'Conflicting skill at {link}')
        pending.append((link, source))
    if pending and check:
        raise ValueError('Missing links for ' + ', '.join(link.name for link, _ in pending))
    if pending:
        directory.mkdir(parents=True, exist_ok=True)
        for link, source in pending:
            link.symlink_to(os.path.relpath(source, directory), target_is_directory=True)
    return [source.name for source in sources]


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='only verify existing links')
    args = parser.parse_args()
    try:
        print(*register(Path(__file__).resolve().parents[1], check=args.check), sep='\n')
    except (OSError, ValueError) as error:
        parser.error(str(error))
