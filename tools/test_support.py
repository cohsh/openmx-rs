"""Shared private workspaces for unit tests."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch


def workspace(case):
    return Path(case.enterContext(TemporaryDirectory(dir=Path.home()))).resolve()


def reference_tree(case, root):
    """Make an empty original tree and a private parent for results. Return the tree and a new output path."""
    tree, output = root / 'reference', root / 'results/output'
    (tree / 'source').mkdir(parents=True)
    output.parent.mkdir(mode=0o700)
    case.enterContext(patch.dict(os.environ, OPENMX_REFERENCE=str(tree)))
    return tree, output
