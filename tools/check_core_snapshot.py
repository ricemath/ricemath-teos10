"""Gate check of the vendored shared number crate (standard library only).

Usage: python3 -I tools/check_core_snapshot.py [folder]
       python3 -I tools/check_core_snapshot.py --self-test

The folder (default vendor/generated/num-core) holds a SNAPSHOT file. Each line
`file <sha256> <path>` names one file. The check fails on a missing, extra, changed or linked
file, and names it. --self-test makes copies below target/ and checks that each fault is found.
"""

import hashlib
import pathlib
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def read_listed(snap: pathlib.Path) -> dict[str, str]:
    """Return the path -> sha256 map of the file lines of a SNAPSHOT."""
    listed: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def listed_fault(folder: pathlib.Path, rel: str, digest: str) -> str | None:
    """Return the fault of one listed file, or None."""
    path = folder / rel
    if path.is_symlink():
        return f"{rel}: is a link"
    if not path.is_file():
        return f"{rel}: is missing"
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        return f"{rel}: changed"
    return None


def extra_fault(path: pathlib.Path, rel: str, listed: dict[str, str]) -> str | None:
    """Return the fault of one unlisted entry, or None."""
    if rel in listed:
        return None
    if path.is_symlink():
        return f"{rel}: is a link"
    if path.is_file() and rel != "SNAPSHOT":
        return f"{rel}: is extra"
    return None


def check(folder: pathlib.Path) -> list[str]:
    """Return the list of faults; empty when the folder matches its SNAPSHOT."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    listed = read_listed(snap)
    faults = [] if listed else [f"{snap}: no file line"]
    found = [listed_fault(folder, rel, d) for rel, d in sorted(listed.items())]
    found.extend(
        extra_fault(path, path.relative_to(folder).as_posix(), listed)
        for path in sorted(folder.rglob("*"))
    )
    return faults + [f for f in found if f]


def self_test(source: pathlib.Path) -> int:
    """Checks that a changed, missing, extra and linked file are each found."""
    root = pathlib.Path("target/check_core_snapshot_selftest")
    if root.exists():
        shutil.rmtree(root)
    first = next(
        line.split(" ", 2)[2]
        for line in (source / "SNAPSHOT").read_text(encoding="utf-8").splitlines()
        if line.startswith("file ")
    )
    cases = {}

    def fresh(name: str) -> pathlib.Path:
        dest = root / name
        shutil.copytree(source, dest, symlinks=True)
        return dest

    d = fresh("changed")
    with (d / first).open("ab") as f:
        f.write(b" ")
    cases["changed"] = (d, f"{first}: changed")
    d = fresh("missing")
    (d / first).unlink()
    cases["missing"] = (d, f"{first}: is missing")
    d = fresh("extra")
    (d / "extra.txt").write_text("x", encoding="utf-8")
    cases["extra"] = (d, "extra.txt: is extra")
    d = fresh("linked")
    (d / first).unlink()
    (d / first).symlink_to((source / first).resolve())
    cases["linked"] = (d, f"{first}: is a link")
    if check(fresh("same")):
        print("self-test: an unchanged copy fails", file=sys.stderr)
        return 1
    for name, (folder, expect) in cases.items():
        if expect not in check(folder):
            print(f"self-test: case {name} not found: {expect}", file=sys.stderr)
            return 1
    shutil.rmtree(root)
    print("check_core_snapshot self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Runs the check or the self-test."""
    if argv == ["--self-test"]:
        return self_test(pathlib.Path(DEFAULT))
    folder = pathlib.Path(argv[0] if argv else DEFAULT)
    faults = check(folder)
    for fault in faults:
        print(f"check_core_snapshot: {fault}", file=sys.stderr)
    if faults:
        return 1
    print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
