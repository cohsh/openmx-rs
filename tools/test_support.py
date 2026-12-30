"""Shared private workspaces for unit tests."""
from pathlib import Path
from tempfile import TemporaryDirectory


def workspace(case):
    return Path(case.enterContext(TemporaryDirectory(dir=Path.home()))).resolve()
