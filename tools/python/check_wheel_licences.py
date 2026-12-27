"""Check that each wheel in a folder carries the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Each .whl in FOLDER must hold LICENSE-MIT, LICENSE-APACHE and NOTICE under *.dist-info/licenses/,
and each copy must equal the root file. Line ends are compared as LF, because Windows can change
them. The check stops with exit status 1 and names the first missing or different file.
"""

import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal(data: bytes) -> bytes:
    """Return the bytes with CRLF line ends made LF."""
    return data.replace(b"\r\n", b"\n")


def check_wheel(wheel: Path) -> list[str]:
    """Return the problems of one wheel; an empty list means it is good."""
    problems = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for file in FILES:
            pattern = re.compile(rf"^[^/]+\.dist-info/licenses/{re.escape(file)}$")
            found = [name for name in names if pattern.match(name)]
            if len(found) != 1:
                problems.append(f"{wheel.name}: {file} is missing from *.dist-info/licenses/")
                continue
            copy = normal(archive.read(found[0]))
            if copy != normal((ROOT / file).read_bytes()):
                problems.append(f"{wheel.name}: {file} differs from the repository root")
    return problems


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl file in {folder}", file=sys.stderr)
        return 1
    problems = []
    for wheel in wheels:
        problems.extend(check_wheel(wheel))
    for problem in problems:
        print(f"check_wheel_licences: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) carry the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
