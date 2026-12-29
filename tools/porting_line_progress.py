"""C source masking that preserves character positions for prototype matching."""
import re
TOKENS = re.compile(r'/\*.*?\*/|//[^\n]*|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'', re.S)


def blank(text: str) -> str:
    return ''.join('\n' if c == '\n' else ' ' for c in text)


def c_text(text: str, strings: bool = True) -> str:
    return TOKENS.sub(
        lambda m: blank(m[0]) if m[0].startswith('/') or not strings else m[0], text
    )
