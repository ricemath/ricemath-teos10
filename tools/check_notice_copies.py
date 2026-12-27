"""Check that each copy of NOTICE equals the root NOTICE, and that the packages copy it.

tools/gate.sh runs this file instead of cmp and grep, so the check needs only python3.
The wheel, the npm package and the C archive must each carry NOTICE with the licence texts.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COPIES = ("go/NOTICE", "fortran/NOTICE", "python/NOTICE")
# python/NOTICE is an untracked build copy: it is checked only when the build has made it.
PACKAGE_LINES = {
    ".github/workflows/c-release.yml": "cp LICENSE-MIT LICENSE-APACHE NOTICE",
    "wasm/build-npm.sh": "for file in LICENSE-MIT LICENSE-APACHE NOTICE",
}


def main() -> int:
    """Return 0 when every copy matches and every package names NOTICE."""
    root_text = (ROOT / "NOTICE").read_bytes()
    for name in COPIES:
        if not (ROOT / name).is_file():
            if name == "go/NOTICE" or (name == "python/NOTICE" and "--built" in sys.argv):
                print(f"gate: ERROR: {name} is missing")
                return 1
            continue
        if (ROOT / name).read_bytes() != root_text:
            print(f"gate: ERROR: {name} differs from NOTICE")
            return 1
    for name, line in PACKAGE_LINES.items():
        if line not in (ROOT / name).read_text(encoding="utf-8"):
            print(f"gate: ERROR: {name} does not copy NOTICE into the package")
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
