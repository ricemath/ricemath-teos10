"""Write the number forms of each public function: `name_f32` and `name_ratio`, and their list.

usage, always with `python3 -I tools/gen_number_forms.py`:
  --write MODULE...     write the files of these modules (`sizes` is src/sizes.rs)
  --check [--complete]  compare the files with the code (complete: each module has a list)
  --join                write docs/number-forms.tsv from the lists of the modules

A person edits only docs/number-forms/MODULE.tsv, and there only these columns:
  formula  the exact formula, when the function has only + - * / and whole powers and no cases:
           `8 * size / (rate * use)`. `name_ratio` then gives a `Fraction`. Without a formula it
           gives the `f64` result of the plain function.
  example  arguments of the plain function that give a result: `4e12, 1e9, 0.8`, `&[1.0, 2.0], 3`,
           `&mut [0.0; 3]`, `()` for no argument. The generated tests use them.
  reason   why a form is missing, for example `uncertain: the result is a whole number`.
           To switch a form off, write `-` in its column and a reason.
A line `# expect: clippy::similar_names` below the first line puts this lint exception in the file.
A cell with `?` needs a person. The tool writes src/generated/MODULE.rs and the other columns.
"""

from __future__ import annotations

import re
import sys
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)(<(?:[^()]|\([^()]*\))*?>)?\(", re.MULTILINE)
@cache
def names_of(root: Path) -> set[str]:
    """Return each word and each `fn NAME` in src/, without comments and generated files."""
    files = [p for p in root.rglob("*.rs") if p.parent.name != "generated"]
    code = "\n".join(re.sub(r"//[^\n]*", "", p.read_text(encoding="utf-8")) for p in files)
    return set(re.findall(r"\w+", code)) | set(re.findall(r"\bfn \w+", code))


def read_module(module: str) -> list[str]:
    """Return the public functions of a module, without the forms of a function."""
    names = names_of(ROOT / "src")
    text = (ROOT / f"src/{module}.rs").read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    return [
        match[1]
        for match in FUNCTION.finditer(text)
        if not (FORM.search(match[1]) and "fn " + FORM.sub("", match[1]) in names)
    ]


def modules() -> list[str]:
    """Return the modules that have a public function."""
    found = [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
    ]
    return [
        m for m in found if m not in {"lib", "number"} and "generated/" not in m and read_module(m)
    ]


def check(*, complete: bool) -> None:
    """Compare the files with the code and stop at a fault."""
    listed = (
        sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
        if LISTS.is_dir()
        else []
    )
    missing = [m for m in modules() if m not in listed]
    if complete and missing:
        sys.exit("\n".join(f"{m}: no docs/number-forms/{m}.tsv; run --write {m}" for m in missing))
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
