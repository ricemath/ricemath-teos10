"""Check the user pages: functions.md sections, shared lines and banned text.

Run from the repository root: `python3 tools/check_pages.py` or `--self-test`.
"""
import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-teos10/blob/main/"
_L = [
    ("Rust", B + "README.md"), ("Go", B + "go/README.md"), ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
    ("R", B + "r/README.md"), ("Perl", B + "docs/perl.md"),
    ("Java", B + "java/README.md"), ("Ada", B + "docs/ada.md"),
    ("Kotlin", B + "kotlin/README.md"),
    ("Fortran", B + "fortran/README.md"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET", B + "csharp/README.md"),
    ("Excel", B + "docs/excel.md"), ("PHP", B + "php/README.md"),
    ("Swift", B + "swift/README.md"),
    ("Visual Basic", B + "vb/README.md"),
    ("COBOL", B + "cobol/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{a}]({b})" for a, b in _L)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) "
    "or the [Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->")
MARKER = "<!-- user-page -->"
PREPARING = "<!-- package: in preparation -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "r/README.md", "cobol/README.md", "wasm/js/README.md",
         "go/README.md", "java/README.md", "csharp/README.md", "fortran/README.md",
         "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md", "docs/*.md",
         "docs/pages/*.md", "docs/guide/*.md"]
INSTALL_PAGES = ["README.md", "*/README.md", "docs/*.md", "docs/pages/*.md", "docs/guide/*.md"]
REGISTRY_WORDING = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\b.{0,40}\b(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b"
    r"|\b(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b.{0,40}\bnot\s+(?:yet\s+)?"
    r"(?:available|published|in\s+the\s+registry)\b", re.IGNORECASE)
FUNCS = "docs/pages/functions.md"
NO_RELEASE = ("functions.md", "under-construction.md")


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


# Rust-only for now: the language pages get these in the next tasks (see docs/expansion/).
# Remove a name here when its language pages are written.
RUST_ONLY_PENDING = {"t_freezing_air", "ct_freezing_air"}


def public_functions(root: Path) -> list[str]:
    """Return the lower-case names that the crate root re-exports."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    # Generated forms share the documentation of their plain function.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    names: list[str] = []
    for m in re.finditer(r"^pub use [\w:]+::(\{[^}]*\}|\w+);", text, re.MULTILINE):
        for n in re.findall(r"\w+", m.group(1)):
            if (n[0].islower() and n not in names
                    and n not in RUST_ONLY_PENDING and n not in generated):
                names.append(n)
    return names


def plain_paragraphs(text: str) -> dict[str, str | None]:
    """Map the normalised name of each ### header to its In plain words paragraph."""
    out: dict[str, str | None] = {}
    cur = None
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


def header_names(text: str) -> set[str]:
    """Return the normalised words of all header lines."""
    found: set[str] = set()
    for line in text.split("\n"):
        if line.startswith("#"):
            for t in re.findall(r"[A-Za-z_]\w*", line):
                n = norm(t)
                found.add(n)
                if n.startswith("new"):
                    found.add(n[3:])
    return found


def check(root: Path) -> list[str]:
    """Return the faults of all user pages under root."""
    fpath = root / FUNCS
    if not fpath.exists():
        return [FUNCS + ": the file is missing"]
    funcs = public_functions(root)
    paras = plain_paragraphs(fpath.read_text(encoding="utf-8"))
    errs: list[str] = []
    for f in funcs:
        if norm(f) not in paras:
            errs.append(f"{FUNCS}: no ### header for function {f}")
        elif not paras[norm(f)]:
            errs.append(f"{FUNCS}: no In plain words paragraph for {f}")
    pages = {p for pat in PAGES for p in root.glob(pat)}
    for path in sorted(pages):
        text = path.read_text(encoding="utf-8")
        if MARKER in text:
            errs += check_page(str(path.relative_to(root)), text, funcs, paras)
    errs.extend(check_install_pages(root))
    return errs


def check_install_pages(root: Path) -> list[str]:
    """Check registry wording and install command order on user pages."""
    pages = {p for pat in INSTALL_PAGES for p in root.glob(pat) if p.is_file()}
    return [fault for path in sorted(pages) for fault in check_install_page(root, path)]


def check_install_page(root: Path, path: Path) -> list[str]:
    """Check registry wording and install command order on one page."""
    text = path.read_text(encoding="utf-8")
    if path.as_posix().endswith("python/README.md"):
        text = re.sub(r"(?ms)^\| Platform \|.*?(?=^\n|\Z)", "", text)
    rel = str(path.relative_to(root))
    errs = [f"{rel}:{number}: registry absence wording"
            for number, line in enumerate(text.splitlines(), 1) if REGISTRY_WORDING.search(line)]
    if "## Install" not in text:
        return errs
    section = text.split("## Install", 1)[1].split("\n## ", 1)[0]
    install_pattern = (
        r"(?m)^\s*(?:```(?:sh|bash|kotlin|xml)?\s*\n)?"
        r"(?:dotnet add package|npm install|cpanm|pip install|cargo add|alr with|"
        r"<dependency>|repositories \{|Install the package with Gradle)"
    )
    build_pattern = (
        r"(?i)\bbuild (?:it|the package|the library|the assembly|them) "
        r"from (?:the )?source\b"
    )
    install = re.search(install_pattern, section)
    build = re.search(build_pattern, section)
    if build and (not install or install.start() > build.start()):
        errs.append(f"{rel}: install command must come before source build steps")
    return errs


def check_shared(rel: str, text: str) -> list[str]:
    """Check the Languages line, the footer, the release notes and the banned text."""
    errs: list[str] = []
    if LANGUAGES not in text:
        errs.append(rel + ": the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(rel + ": the footer is missing or changed")
    if Path(rel).name not in NO_RELEASE and "## Release notes" not in text:
        errs.append(rel + ": the section ## Release notes is missing")
    body = re.split(r"^## Technical notes\s*$", text, maxsplit=1, flags=re.MULTILINE)[0]
    errs += [f"{rel}: banned text '{b}' outside ## Technical notes" for b in BANNED if b in body]
    return errs


def check_page(rel: str, text: str, funcs: list[str], paras: dict[str, str | None]) -> list[str]:
    """Return the faults of one user page."""
    errs = check_shared(rel, text)
    if PREPARING in text:
        return errs
    if rel.endswith(("functions.md", "under-construction.md")) or rel.startswith("docs/guide/"):
        return errs
    body = re.split(r"^## Technical notes\s*$", text, maxsplit=1, flags=re.MULTILINE)[0]
    documented = header_names(body)
    skipped: set[str] = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped |= {norm(t) for t in re.findall(r"\w+", m.group(1))}
    for f in funcs:
        n = norm(f)
        para = paras.get(n)
        if n in documented:
            if para and para not in text:
                errs.append(f"{rel}: the In plain words paragraph of {f} differs")
        elif n not in skipped:
            errs.append(f"{rel}: function {f} is not documented or a Not-in-this-language line")
    return errs


def self_test() -> int:
    """Run each fault case in a temporary tree; return 1 on a wrong answer."""
    para = "**In plain words:** Gives the density of seawater."
    funcs_md = (f"# x\n\n{LANGUAGES}\n\n## G\n\n### rho_t\n\n{para}\n\n"
                f"### sigma0\n\n{para}\n\n{FOOTER}\n")
    lib = "pub use a::{rho_t, sigma0};\npub use error::Error;\n"
    tail = "\n## Release notes\n\n" + FOOTER + "\n"
    good = f"{LANGUAGES}\n\n### RhoT\n\n{para}\n\n### sigma0\n\n{para}\n{tail}"
    gone = "### sigma0\n\n" + para
    cases = [
        ("good", {}, False),
        ("missing function section", {"functions.md": funcs_md.replace("### s", "### o")}, True),
        ("changed words", {"p.md": good.replace("Gives the", "Shows the")}, True),
        ("missing footer", {"p.md": good.replace("justanyone.com", "example.org")}, True),
        ("banned text", {"p.md": good + "\nSee PLAN.md\n"}, True),
        ("banned text in technical notes", {"p.md": good + "\n## Technical notes\nPLAN.md"}, False),
        ("missing languages", {"p.md": good.replace("**Languages:**", "**Tongues:**")}, True),
        ("missing release notes", {"p.md": good.replace("## Release notes", "## Other")}, True),
        ("preparing page", {"p.md": good.replace(gone, "") + PREPARING}, False),
        ("page of a language with no marker", {"p.md": good.replace(gone, "")}, True),
        ("omitted function", {"p.md": good.replace(gone, "")}, True),
        ("omitted and named", {"p.md": good.replace(gone, "Not in this language: sigma0")}, False),
    ]
    bad = 0
    for name, over, want_fail in cases:
        with tempfile.TemporaryDirectory() as d:
            files = {"src/lib.rs": lib, "docs/pages/functions.md": funcs_md,
                     "docs/pages/p.md": good}
            files.update({"docs/pages/" + k: v for k, v in over.items()})
            for k, v in files.items():
                target = Path(d) / k
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(v, encoding="utf-8")
            errs = check(Path(d))
            ok = bool(errs) == want_fail
            if not ok:
                print("  ", errs)
            bad += not ok
            print(f"{'ok' if ok else 'FAIL'}: {name}")
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        (root / "src/generated").mkdir(parents=True)
        (root / "src/lib.rs").write_text(
            "pub use a::{rho_t, rho_t_ratio, handwritten_ratio};\n", encoding="utf-8")
        (root / "src/generated/a.rs").write_text(
            "pub fn rho_t_ratio() {}\n", encoding="utf-8")
        ok = public_functions(root) == ["rho_t", "handwritten_ratio"]
        bad += not ok
        print(f"{'ok' if ok else 'FAIL'}: only generated declarations are omitted")
    bad_text = "The package is not on NuGet yet."
    if not REGISTRY_WORDING.search(bad_text):
        print("FAIL: registry absence wording")
        bad += 1
    else:
        print("ok: registry absence wording")
    return 1 if bad else 0


def main() -> int:
    """Run the self-test or check the current directory."""
    if "--self-test" in sys.argv:
        return self_test()
    errs = check(Path())
    for e in errs:
        print("check_pages: " + e)
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
