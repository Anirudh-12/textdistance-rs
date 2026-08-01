"""
textdistance
============

High-performance Rust port of the `life4/textdistance` Python library,
exposed as a Python package via PyO3 + maturin.

This ``__init__.py`` re-exports everything from the compiled Rust extension
module (``_textdistance``) so consumers can write::

    import textdistance
    # or
    from textdistance import SomeAlgorithm

Notes
-----
* The compiled extension module is named ``_textdistance`` (private) and lives
  alongside this file after ``maturin develop`` or ``pip install``.
* If the extension is not yet compiled you will get an ``ImportError`` with a
  helpful message.
* Algorithm classes will appear here once they are implemented in Rust.
"""

from __future__ import annotations

try:
    from textdistance._textdistance import *  # noqa: F401, F403
    from textdistance._textdistance import __version__, __author__, __doc__  # noqa: F401
except ImportError as exc:
    raise ImportError(
        "The 'textdistance' Rust extension has not been compiled yet.\n"
        "Run:  maturin develop\n"
        "or:   pip install -e .\n"
        f"Original error: {exc}"
    ) from exc

__all__ = [
    "__version__",
    "__author__",
    # Algorithm classes will be appended here as they are implemented.
]
