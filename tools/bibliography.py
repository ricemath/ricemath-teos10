"""Bibliography register: sources and method of every public function.

Usage: python3 -I tools/bibliography.py --check | --write [--root DIR]

The register is docs/bibliography/works.toml and functions.toml, the method sections are
docs/methods/<module>.md, the gap list is docs/missing-citations.txt (name TAB reason) and
docs/bibliography/first-gaps.txt (the names at the start; it only gets shorter).
--write makes works.bib, docs/pages/bibliography.md, the "# References" part of the rustdoc of
each function that has an entry, and the README line. --check fails with the name and what to
write. See docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from operator import itemgetter
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READS = {"direct", "via", "none"}
RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read",
}
BASE_URL = "https://github.com/ricemath/ricemath-teos10/blob/main"
README_BEGIN = "<!-- bibliography:begin -->"
README_END = "<!-- bibliography:end -->"
BIB_TYPES = {
    "paper": "article",
    "book": "book",
    "report": "techreport",
    "standard": "misc",
    "dataset": "misc",
    "web": "misc",
    "code": "misc",
}

Register = dict[str, dict]


def parse_args(argv: list[str]) -> tuple[str | None, Path]:
    """Return the mode and the root folder from the arguments."""
    mode = None
    root = Path(__file__).resolve().parent.parent
    it = iter(argv)
    for a in it:
        if a in ("--check", "--write"):
            mode = a
        elif a == "--root":
            root = Path(next(it))
    return mode, root


def public_functions(root: Path) -> dict[str, str]:
    """Map the name of each public function of src/*.rs to its module (Type::method in impl)."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        impl = None
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r"impl(?:<[^>]*>)?\s+(?:[\w:]+\s+for\s+)?(\w+)", line)
            if m:
                impl = m.group(1)
            elif line.startswith("}"):
                impl = None
            m = re.match(r"pub fn (\w+)", line)
            if m:
                found[m.group(1)] = path.stem
            m = re.match(r"    pub fn (\w+)", line)
            if m and impl:
                found[f"{impl}::{m.group(1)}"] = path.stem
    return found


def load(root: Path) -> tuple[Register, Register, dict[str, str], set[str]]:
    """Read the works, the functions, the gap list and the first gap list."""
    reg = root / "docs" / "bibliography"
    works = tomllib.loads((reg / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((reg / "functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    for line in (root / "docs" / "missing-citations.txt").read_text(encoding="utf-8").splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            gaps[name.strip()] = reason.strip()
    first = {
        line.strip()
        for line in (reg / "first-gaps.txt").read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.startswith("#")
    }
    return works, funcs, gaps, first


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    return re.sub(r"[^a-z0-9_ -]", "", heading.strip().lower()).replace(" ", "-")


def headings(root: Path, rel: str) -> dict[str, str] | None:
    """Map the anchor of each heading of a file to its text, or None for a missing file."""
    path = root / rel
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8")
    found = re.finditer(r"^#+\s+(.+?)\s*$", text, re.MULTILINE)
    return {slug(m.group(1)): m.group(1) for m in found}


def section_text(root: Path, method: str) -> str | None:
    """Return the text of the section a method link points to."""
    rel, _, anchor = method.partition("#")
    path = root / rel
    if not path.is_file():
        return None
    parts = re.split(r"^(#+\s+.+?)\s*$", path.read_text(encoding="utf-8"), flags=re.MULTILINE)
    for i in range(1, len(parts) - 1, 2):
        if slug(parts[i].lstrip("#")) == anchor:
            return parts[i + 1]
    return None


def has_locator(ref: dict) -> bool:
    """Tell whether a ref has a real locator."""
    return ref.get("locator", "") not in ("", "missing")


def entry_for(name: str, funcs: Register) -> dict | None:
    """Return the entry of a function, or the entry of its type for an accessor."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(f"{name.split('::', maxsplit=1)[0]}::*")
    return None


def complete(name: str, funcs: Register, root: Path, seen: tuple[str, ...] = ()) -> bool:
    """Tell whether the sources and the method of a function are complete."""
    e = entry_for(name, funcs)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(e.get("of", ""), funcs, root, (*seen, name))
    text = section_text(root, e["method"]) if e.get("method") else None
    if text is None:
        return False
    if kind in ("definition", "derived"):
        return bool(re.search(r"^(Definition|Derivation):", text, re.MULTILINE))
    return any(r.get("read") in ("direct", "via") and has_locator(r) for r in e.get("refs", []))


def check_coverage(
    root: Path, funcs: Register, gaps: dict[str, str], public: dict[str, str]
) -> list[str]:
    """Check that each public function has an entry or a gap line, and the gap rules."""
    errors = []
    for name in public:
        e = entry_for(name, funcs)
        done = complete(name, funcs, root)
        if e is None and name not in gaps:
            errors.append(
                f"{name}: no entry in docs/bibliography/functions.toml and not in "
                "docs/missing-citations.txt; add an entry (kind, method, refs) or a gap line"
            )
        if e is not None and name in gaps and done:
            errors.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if e is not None and name not in gaps and not done:
            errors.append(
                f"{name}: is not complete; add it to docs/missing-citations.txt "
                "with a reason, or finish its section or its locator"
            )
    return errors


def check_names(gaps: dict[str, str], first: set[str], public: dict[str, str]) -> list[str]:
    """Check the names of the gap lists."""
    errors = []
    for name in gaps:
        if name not in public:
            errors.append(
                f"{name}: in docs/missing-citations.txt but not a public function in src/"
            )
        if name not in first:
            errors.append(
                f"{name}: not in docs/bibliography/first-gaps.txt; "
                "the gap list may only get shorter"
            )
    errors.extend(
        f"{name}: in first-gaps.txt but not a public function in src/"
        for name in first
        if name not in public
    )
    return errors


def check_method(root: Path, name: str, e: dict, public: dict[str, str]) -> list[str]:
    """Check the method link or the same-as link of one entry."""
    if e.get("kind") == "same-as":
        errors = []
        if e.get("of") not in public:
            errors.append(f"{name}: same-as needs `of` = the plain public function")
        if e.get("refs"):
            errors.append(f"{name}: a same-as entry has no refs")
        return errors
    method = e.get("method", "")
    rel, _, anchor = method.partition("#")
    hs = headings(root, rel) if rel else None
    if not method:
        return [f"{name}: missing method = docs/methods/<module>.md#<heading>"]
    if hs is None:
        return [f"{name}: method file {rel} does not exist"]
    if anchor not in hs:
        return [f"{name}: heading #{anchor} is missing in {rel}; write a section"]
    return []


def check_ref(name: str, ref: dict, works: Register) -> list[str]:
    """Check one ref of one entry."""
    w = ref.get("work")
    errors = []
    if w not in works:
        errors.append(f"{name}: ref names work {w!r} that is not in works.toml")
    if ref.get("read") not in READS:
        errors.append(f"{name}: ref read must be direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{name}: ref role must be one of {sorted(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in works:
        errors.append(f"{name}: read via needs `via` = the key of the work that was read")
    if ref.get("read") in ("direct", "via") and not has_locator(ref):
        errors.append(f"{name}: a direct or via ref to {w} needs a locator")
    return errors


def check_entries(
    root: Path, works: Register, funcs: Register, public: dict[str, str]
) -> list[str]:
    """Check each entry of functions.toml."""
    errors = []
    for name, e in funcs.items():
        if name not in public and not name.endswith("::*"):
            errors.append(f"{name}: in functions.toml but not a public function in src/")
        if e.get("kind") not in KINDS:
            errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
            continue
        errors.extend(check_method(root, name, e, public))
        for ref in e.get("refs", []):
            errors.extend(check_ref(name, ref, works))
    return errors


def check_specs(root: Path, works: Register, funcs: Register) -> list[str]:
    """Check that a spec citation with `work:` names a work and says no more than the register."""
    errors = []
    best: dict[str, int] = {}
    for e in funcs.values():
        for ref in e.get("refs", []):
            w = ref.get("work")
            best[w] = max(best.get(w, 0), RANK.get(ref.get("read"), 0))
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"^  - source:", text, flags=re.MULTILINE)[1:]:
            w = re.search(r"^    work:\s*(\S+)", block, re.MULTILINE)
            r = re.search(r"^    read:\s*(\S+)", block, re.MULTILINE)
            if not w:
                continue
            key = w.group(1)
            if key not in works:
                errors.append(f"{path.name}: citation work {key} is not in works.toml")
            elif r and RANK.get(r.group(1), 0) > best.get(key, 0):
                errors.append(
                    f"{path.name}: citation of {key} says read: {r.group(1)} "
                    "but the register says less"
                )
    return errors


def render_bib(works: Register) -> str:
    """Return the text of works.bib."""
    out = []
    for key, w in works.items():
        out.extend(
            (
                f"@{BIB_TYPES.get(w.get('kind', ''), 'misc')}{{{key},",
                "  author = {" + " and ".join(w.get("authors", [])) + "},",
            )
        )
        title = "  title = {" + w.get("title", "") + "},"
        out.extend((title, f"  year = {{{w.get('year', '')}}},"))
        for k in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if k in w:
                bk = {"container": "journal"}.get(k, k)
                out.append(f"  {bk} = {{{w[k]}}},")
        out.extend(("}", ""))
    return "\n".join(out)


def users_of(funcs: Register) -> dict[str, list[tuple[str, dict]]]:
    """Map each work to the functions that name it."""
    users: dict[str, list[tuple[str, dict]]] = {}
    for name, e in funcs.items():
        for ref in e.get("refs", []):
            users.setdefault(ref.get("work"), []).append((name, ref))
    return users


def render_page(works: Register, funcs: Register) -> str:
    """Return the text of docs/pages/bibliography.md."""
    users = users_of(funcs)
    out = [
        "# Bibliography",
        "",
        "Written by `tools/bibliography.py --write` from `docs/bibliography/`.",
        "Do not edit by hand.",
        "",
    ]
    for key, w in works.items():
        out.extend((f"## {key}", ""))
        out.extend(
            (f"{', '.join(w.get('authors', []))} ({w.get('year', '')}): {w.get('title', '')}.", "")
        )
        out.extend((f"Kind: {w.get('kind')}. Checked: {w.get('checked', 'no')}.", ""))
        us = users.get(key, [])
        if not us:
            out.append("No function names this work yet.")
        for name, ref in sorted(us, key=itemgetter(0)):
            extra = f" through {ref.get('via', '?')}" if ref.get("read") == "via" else ""
            out.append(
                f"- `{name}`: {ref.get('role')}, locator {ref.get('locator')!r}, "
                f"{READ_WORDS[ref.get('read', 'none')]}{extra}."
            )
        out.append("")
    return "\n".join(out)


def references_block(name: str, e: dict, works: Register, gaps: dict[str, str]) -> list[str]:
    """Return the doc comment lines of the `# References` part of one function."""
    lines = ["# References"]
    if e.get("kind") == "same-as":
        lines.append(f"Same method and sources as `{e.get('of', '?')}`.")
    else:
        lines.append(f"Method: `{e['method']}` (kind: {e['kind']}).")
        for ref in e.get("refs", []):
            w = works.get(ref.get("work"), {})
            extra = f" through {ref.get('via', '?')}" if ref.get("read") == "via" else ""
            lines.append(
                f"- {ref.get('role')}: {_camel(', '.join(w.get('authors', [])))} "
                f"({w.get('year', '')}), {w.get('title', '')}; locator "
                f'"{ref.get("locator")}"; {READ_WORDS[ref.get("read", "none")]}{extra}.'
            )
    if name in gaps:
        if e.get("refs"):
            lines.append("")
        reason = re.sub(r"\b(\w+_\w+)\b", r"`\1`", gaps[name])
        lines.append(f"Status: the sources are not complete yet ({reason}).")
    return ["/// " + x if x else "///" for x in lines]


def rewrite_source(text: str, name: str, block: list[str]) -> str:
    """Return the text with the `# References` doc part of `pub fn name` set to block."""
    lines = text.split("\n")
    short = name.rsplit("::", maxsplit=1)[-1]
    for i, line in enumerate(lines):
        if not re.match(rf"\s*pub fn {re.escape(short)}\b", line):
            continue
        indent = line[: len(line) - len(line.lstrip())]
        j = i
        while j > 0 and lines[j - 1].lstrip().startswith(("///", "#[")):
            j -= 1
        doc_end = i
        while doc_end > j and lines[doc_end - 1].lstrip().startswith("#["):
            doc_end -= 1
        doc = lines[j:doc_end]
        start = next((k for k, d in enumerate(doc) if d.strip() == "/// # References"), None)
        blk = [indent + b for b in block]
        if start is None:
            new = [*doc, indent + "///", *blk] if doc else blk
        else:
            end = next(
                (k for k in range(start + 1, len(doc)) if doc[k].strip().startswith("/// # ")),
                len(doc),
            )
            tail = doc[end:]
            new = [*doc[:start], *blk, *([indent + "///", *tail] if tail else [])]
        return "\n".join([*lines[:j], *new, *lines[doc_end:]])
    return text


def render_readme_line(funcs: Register, gaps: dict[str, str], public: dict[str, str]) -> str:
    """Return the README line with the true counts."""
    done = sum(1 for n in public if entry_for(n, funcs) is not None and n not in gaps)
    return (
        f"{README_BEGIN}\nSources and methods: {done} of {len(public)} public functions have a "
        f"complete entry, {len(gaps)} are on the gap list; see "
        f"[the bibliography]({BASE_URL}/docs/pages/bibliography.md) and "
        f"[the register]({BASE_URL}/docs/bibliography/README.md).\n{README_END}"
    )


def planned(
    root: Path, works: Register, funcs: Register, gaps: dict[str, str], public: dict[str, str]
) -> dict[Path, str]:
    """Return the text of each file that --write gives."""
    files = {
        root / "docs/bibliography/works.bib": render_bib(works),
        root / "docs/pages/bibliography.md": render_page(works, funcs),
    }
    src: dict[Path, str] = {}
    for name, module in public.items():
        e = entry_for(name, funcs)
        if e is None:
            continue
        p = root / "src" / f"{module}.rs"
        src.setdefault(p, p.read_text(encoding="utf-8"))
        src[p] = rewrite_source(src[p], name, references_block(name, e, works, gaps))
    files.update(src)
    readme = root / "README.md"
    text = readme.read_text(encoding="utf-8")
    line = render_readme_line(funcs, gaps, public)
    if README_BEGIN in text:
        pattern = re.escape(README_BEGIN) + ".*?" + re.escape(README_END)
        text = re.sub(pattern, lambda _: line, text, flags=re.DOTALL)
    else:
        head, sep, rest = text.partition("\n## Install")
        text = head + line + "\n" + sep + rest
    files[readme] = text
    return files


def check_written(
    root: Path, works: Register, funcs: Register, gaps: dict[str, str], public: dict[str, str]
) -> list[str]:
    """Check that each written file is what --write gives."""
    errors = []
    try:
        files = planned(root, works, funcs, gaps, public)
    except OSError as err:
        return [f"cannot plan the written files: {err}"]
    for path, text in files.items():
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(
                f"{path.relative_to(root)}: differs from what --write gives; "
                "run python3 -I tools/bibliography.py --write"
            )
    return errors


def check(root: Path) -> list[str]:
    """Return the list of errors of the register."""
    works, funcs, gaps, first = load(root)
    public = public_functions(root)
    errors = check_coverage(root, funcs, gaps, public)
    errors += check_entries(root, works, funcs, public)
    errors += check_names(gaps, first, public)
    errors += check_specs(root, works, funcs)
    errors += check_written(root, works, funcs, gaps, public)
    return errors


def write(root: Path) -> None:
    """Write the generated files."""
    works, funcs, gaps, _ = load(root)
    for path, text in planned(root, works, funcs, gaps, public_functions(root)).items():
        path.write_text(text, encoding="utf-8")


def _camel(text: str) -> str:
    """Put CamelCase words in backticks so rustdoc lint accepts them."""
    return re.sub(r"\b([A-Z][a-z]+[A-Z][A-Za-z]*)\b", r"`\1`", text)


def main(argv: list[str]) -> int:
    """Run the tool and return the exit code."""
    mode, root = parse_args(argv)
    if mode == "--write":
        write(root)
        return 0
    if mode == "--check":
        errors = check(root)
        for e in errors:
            sys.stderr.write(f"bibliography: {e}\n")
        if errors:
            return 1
        sys.stdout.write("bibliography: ok\n")
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
