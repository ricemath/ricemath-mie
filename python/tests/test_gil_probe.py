"""The import of the package does not turn the global lock on or off."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmathmie
from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_lock_state() -> None:
    """In a fresh process the lock is the same before and after the import."""
    folder = str(Path(pyrmathmie.__file__).resolve().parent.parent)
    env = {**os.environ, "PYTHONPATH": os.pathsep.join([folder, str(PROBE.parent)])}
    done = subprocess.run(
        [sys.executable, "-c", "import gil_probe; gil_probe.main()"],
        cwd=PROBE.parent,
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    assert done.returncode == 0, done.stderr
    before, after = (word == "True" for word in done.stdout.split())
    assert compare((before, after), free_threaded=FREE_THREADED)


def test_compare_finds_a_wrong_pair() -> None:
    """A change of the state, or a lock on a free-threaded Python, is a fault."""
    assert compare((True, True), free_threaded=False)
    assert compare((False, False), free_threaded=False)
    assert not compare((False, True), free_threaded=False)
    assert not compare((True, False), free_threaded=False)
    assert compare((False, False), free_threaded=True)
    assert not compare((True, True), free_threaded=True)
    assert not compare((False, True), free_threaded=True)
