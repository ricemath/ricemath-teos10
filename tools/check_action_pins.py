"""Offline check of GitHub workflow action pins.

Fails when a workflow pins pypa/gh-action-pypi-publish to the known-bad commit
aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b (it does not exist upstream), or when a
`uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
No network: this never calls GitHub.

Usage:
  python3 -I tools/check_action_pins.py FILE...
  python3 -I tools/check_action_pins.py --self-test
"""

import re
import sys
import tempfile
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES_RE = re.compile(r"^\s*-?\s*uses:\s*(\S+)")
FULL_SHA_RE = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of problem strings for one workflow file's text."""
    problems: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line and "pypa/gh-action-pypi-publish@" in line:
            problems.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish pinned to "
                f"nonexistent commit {BAD_PYPI_PIN}"
            )
        match = USES_RE.match(line)
        if not match:
            continue
        target = match.group(1)
        if "@" not in target or target.startswith(("./", "docker://")):
            continue
        ref = target.rsplit("@", 1)[1]
        if not FULL_SHA_RE.match(ref):
            problems.append(
                f"{name}:{number}: action ref is not a 40-char lowercase sha: {target}"
            )
    return problems


def check_files(paths: list[str]) -> list[str]:
    """Check each workflow file and return all problems found."""
    problems: list[str] = []
    for path in paths:
        problems.extend(check_text(str(path), Path(path).read_text(encoding="utf-8")))
    return problems


def self_test() -> int:
    """Run the built-in cases: bad pin, short sha, and a correct file."""
    good = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish@"
        "7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    bad_pin = good.replace(
        "7245906fb61fa33a13554f9d5fb856fe61758086", BAD_PYPI_PIN
    )
    short_sha = good.replace("7245906fb61fa33a13554f9d5fb856fe61758086", "7245906fb61f")
    cases = [
        ("bad pin", bad_pin, 1),
        ("short sha", short_sha, 1),
        ("correct file", good, 0),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        for label, text, expected in cases:
            path = Path(tmp) / "case.yml"
            path.write_text(text, encoding="utf-8")
            found = check_files([path])
            if len(found) != expected:
                print(f"self-test FAILED: {label}: expected {expected}, got {found}")
                return 1
            print(f"self-test ok: {label}")
    return 0


def main(argv: list[str]) -> int:
    """Entry point: run the self-test or check the given workflow files."""
    if argv == ["--self-test"]:
        return self_test()
    if not argv:
        print("usage: check_action_pins.py FILE... | --self-test", file=sys.stderr)
        return 2
    problems = check_files(argv)
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print(f"action pins: {len(argv)} workflow file(s) checked")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
