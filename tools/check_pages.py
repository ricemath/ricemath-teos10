#!/usr/bin/env python3
"""Check the user pages: functions.md sections, shared lines and banned text.

Run from the repository root: `python3 tools/check_pages.py` or `--self-test`.
"""
import glob
import os
import re
import sys
import tempfile

B = "https://github.com/ricemath/ricemath-teos10/blob/main/"
U = B + "docs/pages/under-construction.md#"
_L = [("Rust", B + "README.md"), ("Go", B + "go/README.md"), ("Python", B + "python/README.md"),
      ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
      ("R (under construction)", U + "r"), ("Perl", B + "docs/perl.md"),
      ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
      ("Kotlin (under construction)", U + "kotlin"), ("Fortran (under construction)", U + "fortran"),
      ("MATLAB and Octave", B + "docs/matlab.md"), ("C# and .NET (under construction)", U + "csharp"),
      ("Excel", B + "docs/excel.md"), ("PHP (under construction)", U + "php"),
      ("Swift (under construction)", U + "swift"), ("Visual Basic (under construction)", U + "vb")]
LANGUAGES = "**Languages:** " + " | ".join("[%s](%s)" % x for x in _L)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n<!-- user-page -->")
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md", "docs/pages/*.md"]
FUNCS = "docs/pages/functions.md"
NO_RELEASE = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def public_functions(root):
    text = open(os.path.join(root, "src/lib.rs"), encoding="utf-8").read()
    names = []
    for m in re.finditer(r"^pub use [\w:]+::(\{[^}]*\}|\w+);", text, re.M):
        for n in re.findall(r"\w+", m.group(1)):
            if n[0].islower() and n not in names:
                names.append(n)
    return names


def plain_paragraphs(text):
    """Map the normalised name of each ### header to its In plain words paragraph."""
    out, cur = {}, None
    lines = text.split("\n")
    for i, line in enumerate(lines):
        h = re.match(r"### `?(\w+)`?\s*$", line)
        if h:
            cur = norm(h.group(1))
            out[cur] = None
        elif cur and line.startswith("**In plain words:**") and out[cur] is None:
            para = [line]
            for nxt in lines[i + 1:]:
                if not nxt.strip():
                    break
                para.append(nxt)
            out[cur] = "\n".join(para)
    return out


def header_names(text):
    found = set()
    for line in text.split("\n"):
        if line.startswith("#"):
            for t in re.findall(r"[A-Za-z_]\w*", line):
                n = norm(t)
                found.add(n)
                if n.startswith("new"):
                    found.add(n[3:])
    return found


def check(root):
    errs = []
    funcs = public_functions(root)
    fpath = os.path.join(root, FUNCS)
    if not os.path.exists(fpath):
        return [FUNCS + ": the file is missing"]
    paras = plain_paragraphs(open(fpath, encoding="utf-8").read())
    for f in funcs:
        if norm(f) not in paras:
            errs.append("%s: no ### header for function %s" % (FUNCS, f))
        elif not paras[norm(f)]:
            errs.append("%s: no In plain words paragraph for function %s" % (FUNCS, f))
    seen = set()
    for pat in PAGES:
        for path in sorted(glob.glob(os.path.join(root, pat))):
            rel = os.path.relpath(path, root)
            if rel in seen:
                continue
            seen.add(rel)
            text = open(path, encoding="utf-8").read()
            if MARKER in text:
                errs += check_page(rel, text, funcs, paras)
    return errs


def check_page(rel, text, funcs, paras):
    errs = []
    if LANGUAGES not in text:
        errs.append(rel + ": the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(rel + ": the footer is missing or changed")
    if os.path.basename(rel) not in NO_RELEASE and "## Release notes" not in text:
        errs.append(rel + ": the section ## Release notes is missing")
    body = re.split(r"^## Technical notes\s*$", text, maxsplit=1, flags=re.M)[0]
    for b in BANNED:
        if b in body:
            errs.append("%s: banned text '%s' outside ## Technical notes" % (rel, b))
    if rel.endswith("functions.md") or rel.endswith("under-construction.md"):
        return errs
    documented = header_names(body)
    skipped = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.M):
        skipped |= {norm(t) for t in re.findall(r"\w+", m.group(1))}
    for f in funcs:
        n = norm(f)
        if n in documented:
            if paras.get(n) and paras[n] not in text:
                errs.append("%s: the In plain words paragraph of %s differs from functions.md" % (rel, f))
        elif n not in skipped:
            errs.append("%s: function %s is not documented and not in a Not in this language line" % (rel, f))
    return errs


def self_test():
    para = "**In plain words:** Gives the density of seawater."
    funcs_md = "# x\n\n" + LANGUAGES + "\n\n## G\n\n### rho_t\n\n%s\n\n### sigma0\n\n%s\n\n%s\n" % (para, para, FOOTER)
    lib = "pub use a::{rho_t, sigma0};\npub use error::Error;\n"
    tail = "\n## Release notes\n\n" + FOOTER + "\n"
    good = LANGUAGES + "\n\n### RhoT\n\n" + para + "\n\n### sigma0\n\n" + para + "\n" + tail
    gone = "### sigma0\n\n" + para
    cases = [
        ("good", {}, False),
        ("missing function section", {"functions.md": funcs_md.replace("### sigma0", "### other")}, True),
        ("changed words", {"p.md": good.replace("Gives the", "Shows the")}, True),
        ("missing footer", {"p.md": good.replace("justanyone.com", "example.org")}, True),
        ("banned text", {"p.md": good + "\nSee PLAN.md\n"}, True),
        ("banned text in technical notes", {"p.md": good + "\n## Technical notes\n\nSee PLAN.md\n"}, False),
        ("missing languages", {"p.md": good.replace("**Languages:**", "**Tongues:**")}, True),
        ("missing release notes", {"p.md": good.replace("## Release notes", "## Other")}, True),
        ("omitted function", {"p.md": good.replace(gone, "")}, True),
        ("omitted and named", {"p.md": good.replace(gone, "Not in this language: sigma0")}, False),
    ]
    bad = 0
    for name, over, want_fail in cases:
        with tempfile.TemporaryDirectory() as d:
            files = {"src/lib.rs": lib, "docs/pages/functions.md": funcs_md, "docs/pages/p.md": good}
            for k, v in over.items():
                files["docs/pages/" + k] = v
            for k, v in files.items():
                os.makedirs(os.path.dirname(os.path.join(d, k)), exist_ok=True)
                with open(os.path.join(d, k), "w", encoding="utf-8") as fh:
                    fh.write(v)
            errs = check(d)
            ok = bool(errs) == want_fail
            if not ok:
                print("  ", errs)
            bad += not ok
            print("%s: %s" % ("ok" if ok else "FAIL", name))
    return 1 if bad else 0


def main():
    if "--self-test" in sys.argv:
        return self_test()
    errs = check(".")
    for e in errs:
        print("check_pages: " + e)
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
