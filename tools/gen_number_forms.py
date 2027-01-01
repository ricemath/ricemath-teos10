"""Check that every module with a public function has a number-form list.

Run with `python3 -I tools/gen_number_forms.py --check`. Add `--complete` to
require a list for every module.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)", re.MULTILINE)


def modules() -> list[str]:
    """Return source modules that define at least one public function."""
    found = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        module = path.relative_to(ROOT / "src").with_suffix("").as_posix()
        if module in {"lib", "number"} or "generated/" in module:
            continue
        source = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        if FUNCTION.search(source):
            found.append(module)
    return found


def check(*, complete: bool) -> None:
    """Report missing lists, or fail when complete mode requires them."""
    listed = (
        sorted(path.relative_to(LISTS).with_suffix("").as_posix() for path in LISTS.rglob("*.tsv"))
        if LISTS.is_dir()
        else []
    )
    missing = [module for module in modules() if module not in listed]
    if complete and missing:
        sys.exit(
            "\n".join(
                f"{module}: no docs/number-forms/{module}.tsv; run --write {module}"
                for module in missing
            )
        )
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the command."""
    args = sys.argv[1:]
    if args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    elif args == ["--join"]:
        sys.exit("number forms: no lists to join")
    elif args[:1] == ["--write"]:
        sys.exit("number forms: generated rendering is unavailable for this module")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
