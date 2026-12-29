"""Shared digests, assertion checks and private file creation."""
import hashlib
import os
from pathlib import Path


def require_assertions():
    """Comparisons that use assertions for acceptance must not run with Python optimization."""
    if not __debug__:
        raise RuntimeError('comparison requires Python assertions')


def sha(data):
    return hashlib.sha256(data).hexdigest()


def file_sha(path):
    with open(path, 'rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def new_output(path):
    """Descriptor of a new private file; no part of its absolute path may be a symbolic link."""
    folder = os.open('/', os.O_RDONLY | os.O_DIRECTORY)
    try:
        for part in Path(path).absolute().parts[1:-1]:
            below = os.open(part, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=folder)
            os.close(folder)
            folder = below
        return os.open(Path(path).name, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600, dir_fd=folder)
    finally:
        os.close(folder)
