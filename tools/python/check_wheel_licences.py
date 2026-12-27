# Copyright (c) 2026 Kevin J. Rice
"""Checks that each wheel in a folder holds the licence files.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Each .whl file must hold *.dist-info/licenses/<name> for LICENSE-MIT, LICENSE-APACHE and NOTICE,
and each one must equal the file of the same name in the repository root. Line ends are made the
same before the comparison (Windows can change them). Exit 1 when a problem is found.
"""

import pathlib
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal(data: bytes) -> bytes:
    """Return the bytes with every CRLF or CR line end made LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def licence_members(names: list[str], name: str) -> list[str]:
    """Return the archive names <pkg>.dist-info/licenses/<name>, one folder level only."""
    found = []
    for member in names:
        parts = member.split("/")
        if (
            len(parts) == 3
            and parts[0].endswith(".dist-info")
            and parts[1] == "licenses"
            and parts[2] == name
        ):
            found.append(member)
    return found


def wheel_problems(path: pathlib.Path, root: pathlib.Path = ROOT) -> list[str]:
    """Return the problems of one wheel; an empty list means each licence file is there and equal."""
    problems = []
    with zipfile.ZipFile(path) as wheel:
        names = wheel.namelist()
        for name in LICENCES:
            expected = normal((root / name).read_bytes())
            members = licence_members(names, name)
            if not members:
                problems.append(f"{path.name}: no *.dist-info/licenses/{name}")
                continue
            for member in members:
                if normal(wheel.read(member)) != expected:
                    problems.append(
                        f"{path.name}: {member} differs from {name} in the root"
                    )
    return problems


def folder_problems(folder: pathlib.Path, root: pathlib.Path = ROOT) -> list[str]:
    """Return the problems of all wheels in a folder; a folder with no wheel is a problem."""
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        return [f"no .whl file in {folder}"]
    problems = []
    for wheel in wheels:
        problems.extend(wheel_problems(wheel, root))
    return problems


def main(argv: list[str]) -> int:
    """Check the folder named by argv[1]."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    problems = folder_problems(pathlib.Path(argv[1]))
    for problem in problems:
        print(f"check_wheel_licences: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(
        f"check_wheel_licences: each wheel in {argv[1]} holds LICENSE-MIT, LICENSE-APACHE and NOTICE"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
