# Copyright (c) 2026 Kevin J. Rice
"""Build the platform wheel pyrmquad with the C library of capi/ inside."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools older than 70.1
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
    if (ROOT / licence).is_file():
        shutil.copyfile(ROOT / licence, HERE / licence)


def library_name(target: str | None) -> str:
    """Return the shared library file name for a target triple or for the host."""
    system = target or sys.platform
    if "darwin" in system or "apple" in system:
        return "libricemath_quad_capi.dylib"
    if "win" in system:
        return "ricemath_quad_capi.dll"
    return "libricemath_quad_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo for the C library and copy it into the build copy of pyrmquad/_lib/."""

    def run(self) -> None:
        """Copy the Python files, then build and copy the native library."""
        super().run()
        target = os.environ.get("CARGO_BUILD_TARGET") or None
        manifest = str(ROOT / "Cargo.toml")
        command = ["cargo", "build", "--release", "--locked", "--manifest-path", manifest]
        command += ["-p", "ricemath-quad-capi"]
        features = os.environ.get("PYRMQUAD_CARGO_FEATURES")
        if features:
            command += ["--features", features]
        self.spawn(command)
        target_dir = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
        if not target_dir.is_absolute():
            target_dir = ROOT / target_dir
        release = target_dir / target / "release" if target else target_dir / "release"
        name = library_name(target)
        destination = Path(self.build_lib) / "pyrmquad" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(release / name, destination / name)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: one wheel per platform for every Python 3."""

    def finalize_options(self) -> None:
        """Mark the wheel as not pure."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
)
