"""Build the pyrmmie platform wheel with the C library of capi/ inside."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
LIBRARY = {"darwin": "libricemath_mie_capi.dylib", "win32": "ricemath_mie_capi.dll"}.get(
    sys.platform, "libricemath_mie_capi.so"
)


class BuildWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of pyrmmie/_lib/."""

    def run(self) -> None:
        """Run cargo, then the normal build_py, then copy the library."""
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmmie wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        package = ["-p", "ricemath-mie-capi"]
        self.spawn([cargo, "build", "--release", "--locked", "--manifest-path", manifest, *package])
        target = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / target / "release" if target else ROOT / "target" / "release"
        source = release / LIBRARY
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        super().run()
        destination = Path(self.build_lib) / "pyrmmie" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / LIBRARY)


class PlatformDistribution(Distribution):
    """Mark the distribution as platform specific: the wheel holds a native library."""

    def has_ext_modules(self) -> bool:
        """Return True so that the wheel gets a platform tag."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; use any Python 3 and no ABI."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
