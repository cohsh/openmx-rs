"""Shared private workspaces for unit tests."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch


def workspace(case):
    """A new folder for one test. Its mode is the owner's alone, so that no folder made in it inherits a bit from above."""
    path = Path(case.enterContext(TemporaryDirectory(dir=Path.home()))).resolve()
    path.chmod(0o700)
    return path


def joined_counters(case, module):
    """Let gcov_report join text files instead of adding counters, so that a test can read which runs count."""
    def join(first, second, output):
        for path in (*first.rglob('*.gcda'), *second.rglob('*.gcda')):
            output.mkdir(exist_ok=True)
            with (output / path.name).open('a') as stream:
                stream.write(path.read_text())

    case.enterContext(patch.object(module, 'merge', side_effect=join))


def counted_runs(counters):
    """The sorted lines of the joined files."""
    return sorted(line for path in counters.total().rglob('*.gcda') for line in path.read_text().splitlines())


def reference_tree(case, root):
    """Make an empty original tree and a private parent for results. Return the tree and a new output path."""
    tree, output = root / 'reference', root / 'results/output'
    (tree / 'source').mkdir(parents=True)
    output.parent.mkdir(mode=0o700)
    case.enterContext(patch.dict(os.environ, OPENMX_REFERENCE=str(tree)))
    return tree, output
