"""Print whether the global lock is on before and after the import of the package.

Run in a fresh process: `python gil_probe.py` prints one line, `before after`, each True or False.
A module that says `gil_used = false` leaves the lock as it was.
"""

import importlib
import sys


def lock_state() -> bool:
    """Return True when the global interpreter lock is on (always True before Python 3.13)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the import left the lock as it was, and off for a free-threaded Python."""
    before, after = pair
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = lock_state()
    importlib.import_module("pyrmathmie")

    print(before, lock_state())


if __name__ == "__main__":
    main()
