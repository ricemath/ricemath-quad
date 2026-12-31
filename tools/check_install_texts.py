#!/usr/bin/env python3
"""Check registry wording and install command order on user pages."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REGISTRY_CLAIM = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def stale_claims(pages: dict[str, str]) -> list[str]:
    """Return user pages with claims about registry availability."""
    faults: list[str] = []
    for name, text in pages.items():
        for line_number, line in enumerate(text.splitlines(), 1):
            if (
                name == "python/README.md"
                and line.lstrip().startswith("|")
                and "not on PyPI yet" in line
            ):
                continue
            if REGISTRY_CLAIM.search(line):
                faults.append(f"{name}:{line_number}: remove registry availability claim")
    return faults


def install_faults(csharp: str, java: str, cargo: str, csproj: str) -> list[str]:
    """Return faults for package versions and install command order."""
    faults: list[str] = []
    cargo_version = re.search(r'(?m)^version\s*=\s*"([^"]+)"', cargo)
    cs_version = re.search(r"(?m)^\s*<Version>([^<]+)</Version>", csproj)
    java_version = re.search(r"(?m)^\s*<version>([^<]+)</version>", java)
    if not cargo_version:
        return ["Cargo.toml: package version is missing"]
    version = cargo_version.group(1)
    if not cs_version or cs_version.group(1) != version:
        faults.append("csharp/README.md: package version must match Cargo.toml")
    if not java_version or java_version.group(1) != version:
        faults.append("java/README.md: package version must match Cargo.toml")
    cs_cmd = f"dotnet add package RiceMath.Quad --version {version}"
    cs_fallback = "If the registry does not have this version, build it from the source:"
    if (
        cs_cmd not in csharp
        or cs_fallback not in csharp
        or csharp.index(cs_cmd) > csharp.index(cs_fallback)
    ):
        faults.append("csharp/README.md: install command must precede source build steps")
    mvn = f"<version>{version}</version>"
    gradle = f'implementation("com.ricemath:ricemath-quad:{version}")'
    java_fallback = "If the registry does not have this version, build it from the source:"
    java_markers = (
        "<groupId>com.ricemath</groupId>",
        "<artifactId>ricemath-quad</artifactId>",
        mvn,
        gradle,
    )
    if any(marker not in java for marker in java_markers):
        faults.append(
            "java/README.md: Maven and Gradle install commands must use the current package version"
        )
    elif not (
        java.index(mvn) < java.index(java_fallback)
        and java.index(gradle) < java.index(java_fallback)
    ):
        faults.append("java/README.md: install commands must precede source build steps")
    return faults


def check() -> list[str]:
    """Return validation faults found in the user pages."""
    paths = [ROOT / "README.md"]
    for folder in ("docs", "csharp", "vb", "java", "kotlin", "perl", "wasm", "python", "excel"):
        paths.extend((ROOT / folder).rglob("*.md"))
    pages = {
        str(path.relative_to(ROOT)): path.read_text(encoding="utf-8")
        for path in sorted(set(paths))
    }
    faults = stale_claims(pages)
    faults.extend(install_faults(
        pages.get("csharp/README.md", ""), pages.get("java/README.md", ""),
        (ROOT / "Cargo.toml").read_text(encoding="utf-8"),
        (ROOT / "csharp/src/RiceMath.Quad.csproj").read_text(encoding="utf-8"),
    ))
    return faults


def self_test() -> bool:
    """Check that a known stale registry claim is reported."""
    faults = stale_claims({"csharp/README.md": "The package is not on NuGet yet."})
    ok = len(faults) == 1 and faults[0].startswith("csharp/README.md:")
    print("check_install_texts self-test:", "ok" if ok else "FAIL")
    return ok


def main() -> int:
    """Run the install text checks and return a process status."""
    if "--self-test" in sys.argv[1:] and not self_test():
        return 1
    faults = check()
    if faults:
        for fault in faults:
            print(f"check_install_texts: FAIL: {fault}", file=sys.stderr)
        return 1
    print("check_install_texts: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
