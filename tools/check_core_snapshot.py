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


def check(folder: pathlib.Path) -> list[str]:
    """Returns the list of faults; empty when the folder matches its SNAPSHOT."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    listed: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    faults = []
    if not listed:
        faults.append(f"{snap}: no file line")
    for rel, digest in sorted(listed.items()):
        path = folder / rel
        if path.is_symlink():
            faults.append(f"{rel}: is a link")
        elif not path.is_file():
            faults.append(f"{rel}: is missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            faults.append(f"{rel}: changed")
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            if rel not in listed:
                faults.append(f"{rel}: is a link")
        elif path.is_file() and rel != "SNAPSHOT" and rel not in listed:
            faults.append(f"{rel}: is extra")
    return faults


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
