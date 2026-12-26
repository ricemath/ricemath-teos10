#!/usr/bin/env python3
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
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READS = {"direct", "via", "none"}
RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read",
}
README_BEGIN = "<!-- bibliography:begin -->"
README_END = "<!-- bibliography:end -->"


def parse_args(argv):
    mode, root = None, Path(__file__).resolve().parent.parent
    it = iter(argv)
    for a in it:
        if a in ("--check", "--write"):
            mode = a
        elif a == "--root":
            root = Path(next(it))
    return mode, root


def public_functions(root):
    """Map name -> module for each public function of src/*.rs (Type::method inside impl)."""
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


def load(root):
    reg = root / "docs" / "bibliography"
    works = tomllib.loads((reg / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((reg / "functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    for line in (root / "docs" / "missing-citations.txt").read_text(encoding="utf-8").splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            gaps[name.strip()] = reason.strip()
    first = set()
    for line in (reg / "first-gaps.txt").read_text(encoding="utf-8").splitlines():
        if line.strip() and not line.startswith("#"):
            first.add(line.strip())
    return works, funcs, gaps, first


def slug(heading):
    s = re.sub(r"[^a-z0-9_ -]", "", heading.strip().lower())
    return s.replace(" ", "-")


def headings(root, rel):
    path = root / rel
    if not path.is_file():
        return None
    return {slug(m.group(1)): m.group(1) for m in re.finditer(
        r"^#+\s+(.+?)\s*$", path.read_text(encoding="utf-8"), re.MULTILINE)}


def section_text(root, method):
    rel, _, anchor = method.partition("#")
    path = root / rel
    if not path.is_file():
        return None
    parts = re.split(r"^(#+\s+.+?)\s*$", path.read_text(encoding="utf-8"), flags=re.MULTILINE)
    for i in range(1, len(parts) - 1, 2):
        if slug(parts[i].lstrip("#")) == anchor:
            return parts[i + 1]
    return None


def has_locator(ref):
    return ref.get("locator", "") not in ("", "missing")


def entry_for(name, funcs):
    if name in funcs:
        return funcs[name]
    if "::" in name and f"{name.split('::')[0]}::*" in funcs:
        return funcs[f"{name.split('::')[0]}::*"]
    return None


def complete(name, funcs, root, seen=()):
    e = entry_for(name, funcs)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(e.get("of", ""), funcs, root, seen + (name,))
    if not e.get("method"):
        return False
    text = section_text(root, e["method"])
    if text is None:
        return False
    if kind in ("definition", "derived"):
        return bool(re.search(r"^(Definition|Derivation):", text, re.MULTILINE))
    return any(r.get("read") in ("direct", "via") and has_locator(r) for r in e.get("refs", []))


def check(root):
    works, funcs, gaps, first = load(root)
    public = public_functions(root)
    errors = []
    for name in public:
        e = entry_for(name, funcs)
        if e is None and name not in gaps:
            errors.append(
                f"{name}: no entry in docs/bibliography/functions.toml and not in "
                f"docs/missing-citations.txt; add an entry (kind, method, refs) or a gap line")
    for name, e in funcs.items():
        if name not in public and not name.endswith("::*"):
            errors.append(f"{name}: in functions.toml but not a public function in src/")
        kind = e.get("kind")
        if kind not in KINDS:
            errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
            continue
        if kind == "same-as":
            if e.get("of") not in public:
                errors.append(f"{name}: same-as needs `of` = the plain public function")
            if e.get("refs"):
                errors.append(f"{name}: a same-as entry has no refs")
        else:
            method = e.get("method", "")
            rel, _, anchor = method.partition("#")
            hs = headings(root, rel) if rel else None
            if not method:
                errors.append(f"{name}: missing method = docs/methods/<module>.md#<heading>")
            elif hs is None:
                errors.append(f"{name}: method file {rel} does not exist")
            elif anchor not in hs:
                errors.append(f"{name}: heading #{anchor} is missing in {rel}; write a section")
        for ref in e.get("refs", []):
            w = ref.get("work")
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
    for name in public:
        e = entry_for(name, funcs)
        if e is not None and name in gaps and complete(name, funcs, root):
            errors.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if e is not None and name not in gaps and not complete(name, funcs, root):
            errors.append(f"{name}: is not complete; add it to docs/missing-citations.txt "
                          f"with a reason, or finish its section or its locator")
    for name in gaps:
        if name not in public:
            errors.append(f"{name}: in docs/missing-citations.txt but not a public function in src/")
        if name not in first:
            errors.append(f"{name}: not in docs/bibliography/first-gaps.txt; "
                          f"the gap list may only get shorter")
    for name in first:
        if name not in public:
            errors.append(f"{name}: in first-gaps.txt but not a public function in src/")
    errors += check_specs(root, works, funcs)
    errors += check_written(root, works, funcs, gaps, public)
    return errors


def check_specs(root, works, funcs):
    """A spec citation with `work:` names a work; its read may not say more than the register."""
    errors = []
    best = {}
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
            if w.group(1) not in works:
                errors.append(f"{path.name}: citation work {w.group(1)} is not in works.toml")
            elif r and RANK.get(r.group(1), 0) > best.get(w.group(1), 0):
                errors.append(f"{path.name}: citation of {w.group(1)} says read: {r.group(1)} "
                              f"but the register says less")
    return errors


def bib_key(s):
    return s.replace("-", "_")


def render_bib(works):
    out = []
    types = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc",
             "dataset": "misc", "web": "misc", "code": "misc"}
    for key, w in works.items():
        out.append(f"@{types.get(w.get('kind'), 'misc')}{{{key},")
        out.append("  author = {" + " and ".join(w.get("authors", [])) + "},")
        out.append("  title = {" + w.get("title", "") + "},")
        out.append(f"  year = {{{w.get('year', '')}}},")
        for k in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if k in w:
                bk = {"container": "journal"}.get(k, k)
                out.append(f"  {bk} = {{{w[k]}}},")
        out.append("}")
        out.append("")
    return "\n".join(out)


def users_of(funcs):
    users = {}
    for name, e in funcs.items():
        for ref in e.get("refs", []):
            users.setdefault(ref.get("work"), []).append((name, ref))
    return users


def render_page(works, funcs, root):
    users = users_of(funcs)
    out = ["# Bibliography", "",
           "Written by `tools/bibliography.py --write` from `docs/bibliography/`. "
           "Do not edit by hand.", ""]
    for key, w in works.items():
        out.append(f"## {key}")
        out.append("")
        out.append(f"{', '.join(w.get('authors', []))} ({w.get('year', '')}): {w.get('title', '')}.")
        out.append("")
        out.append(f"Kind: {w.get('kind')}. Checked: {w.get('checked', 'no')}.")
        out.append("")
        us = users.get(key, [])
        if not us:
            out.append("No function names this work yet.")
        for name, ref in sorted(us, key=lambda x: x[0]):
            extra = f" through {ref.get('via', '?')}" if ref.get("read") == "via" else ""
            out.append(f"- `{name}`: {ref.get('role')}, locator {ref.get('locator')!r}, "
                       f"{READ_WORDS[ref.get('read', 'none')]}{extra}.")
        out.append("")
    return "\n".join(out)


def references_block(name, e, works, gaps, root):
    lines = ["# References", ""]
    if e.get("kind") == "same-as":
        lines.append(f"Same method and sources as `{e.get('of', '?')}` (a {name.split('_')[-1]} form).")
    else:
        lines.append(f"Method: `{e['method']}` (kind: {e['kind']}).")
        lines.append("")
        for ref in e.get("refs", []):
            w = works.get(ref.get("work"), {})
            extra = f" through {ref.get('via', '?')}" if ref.get("read") == "via" else ""
            lines.append(f"- {ref.get('role')}: {', '.join(w.get('authors', []))} "
                         f"({w.get('year', '')}), {w.get('title', '')}; locator "
                         f"\"{ref.get('locator')}\"; {READ_WORDS[ref.get('read', 'none')]}{extra}.")
    if name in gaps:
        lines.append(f"Status: the sources are not complete yet ({gaps[name]}).")
    return ["/// " + x if x else "///" for x in lines]


def rewrite_source(text, name, block):
    """Return text with the `# References` doc part of `pub fn name` set to block."""
    lines = text.split("\n")
    short = name.split("::")[-1]
    for i, line in enumerate(lines):
        if re.match(rf"\s*pub fn {re.escape(short)}\b", line):
            indent = line[: len(line) - len(line.lstrip())]
            j = i
            while j > 0 and (lines[j - 1].lstrip().startswith("///")
                             or lines[j - 1].lstrip().startswith("#[")):
                j -= 1
            doc_end = i
            while doc_end > j and lines[doc_end - 1].lstrip().startswith("#["):
                doc_end -= 1
            doc = lines[j:doc_end]
            start = next((k for k, d in enumerate(doc) if d.strip() == "/// # References"), None)
            blk = [indent + b for b in block]
            if start is None:
                new = doc + [indent + "///"] + blk if doc else blk
            else:
                end = next((k for k in range(start + 1, len(doc))
                            if doc[k].strip().startswith("/// # ")), len(doc))
                tail = doc[end:]
                new = doc[:start] + blk + ([indent + "///"] + tail if tail else [])
            return "\n".join(lines[:j] + new + lines[doc_end:])
    return text


def render_readme_line(works, funcs, gaps, public):
    done = sum(1 for n in public if entry_for(n, funcs) is not None and n not in gaps)
    return (f"{README_BEGIN}\nSources and methods: {done} of {len(public)} public functions have a "
            f"complete entry, {len(gaps)} are on the gap list; see "
            f"[the bibliography](docs/pages/bibliography.md) and "
            f"[the register](docs/bibliography/README.md).\n{README_END}")


def planned(root, works, funcs, gaps, public):
    """Return {path: text} that --write gives."""
    files = {
        root / "docs/bibliography/works.bib": render_bib(works),
        root / "docs/pages/bibliography.md": render_page(works, funcs, root),
    }
    src = {}
    for name, module in public.items():
        e = entry_for(name, funcs)
        if e is None:
            continue
        p = root / "src" / f"{module}.rs"
        src.setdefault(p, p.read_text(encoding="utf-8"))
        src[p] = rewrite_source(src[p], name, references_block(name, e, works, gaps, root))
    files.update(src)
    readme = root / "README.md"
    text = readme.read_text(encoding="utf-8")
    line = render_readme_line(works, funcs, gaps, public)
    if README_BEGIN in text:
        text = re.sub(re.escape(README_BEGIN) + ".*?" + re.escape(README_END), lambda _: line,
                      text, flags=re.DOTALL)
    else:
        head, _, rest = text.partition("\n\n")
        text = head + "\n\n" + line + "\n\n" + rest
    files[readme] = text
    return files


def check_written(root, works, funcs, gaps, public):
    errors = []
    try:
        files = planned(root, works, funcs, gaps, public)
    except OSError as err:
        return [f"cannot plan the written files: {err}"]
    for path, text in files.items():
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(f"{path.relative_to(root)}: differs from what --write gives; "
                          f"run python3 -I tools/bibliography.py --write")
    return errors


def write(root):
    works, funcs, gaps, _ = load(root)
    for path, text in planned(root, works, funcs, gaps, public_functions(root)).items():
        path.write_text(text, encoding="utf-8")


def main(argv):
    mode, root = parse_args(argv)
    if mode == "--write":
        write(root)
        return 0
    if mode == "--check":
        errors = check(root)
        for e in errors:
            print(f"bibliography: {e}", file=sys.stderr)
        if errors:
            return 1
        print("bibliography: ok")
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
