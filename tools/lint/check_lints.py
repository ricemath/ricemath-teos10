"""Check lint standard v1 of the crate (standard library only).

Run: python3 -I tools/lint/check_lints.py [--self-test]

The rules (ricemath plan file 29, section 1.9):

R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every Cargo.toml has
   [lints] workspace = true and no [lints.*] table; src/lib.rs has conditional forbid/deny
   and the sole SIMD unsafe exception.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts
   here (blank and comment lines ignored); the compilerOptions of tools/lint/tsconfig.lint.json
   are equal (JSON); with Go (a go.mod), tools/lint/golangci.yml exists.
R3 no allow lint attribute (also in cfg_attr) in .rs files; each expect attribute has a reason;
   no noqa comment in .py files.
R4 per file, the lint names of the expect attributes plus each NOLINT, NOLINTNEXTLINE,
   cppcheck-suppress and //nolint: marker, counted, equal tools/lint/baseline.txt.
R5 tools/lint/ruff-baseline.toml holds only extend = "ruff.toml" and
   [lint.extend-per-file-ignores]; when ruff is on PATH, the (file, code) pairs of ruff with
   tools/lint/ruff.toml over the .py files of tools/ and tests/ equal its pairs.
R6 --self-test: a temporary copy (no target/) passes, and fails after each of: an allow
   attribute in src/lib.rs; pedantic set to "warn"; an unlisted expect of clippy::unwrap_used.

Prints `check_lints: <path>: <fault>` per fault and exits 1; else
`lint standard v1: ok, <N> baseline exceptions`.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SKIP = {"target", ".git", "node_modules"}

RUST_LINTS = {
    "rust_2018_idioms": {"level": "deny", "priority": -1},
    "missing_docs": "deny",
    "missing_debug_implementations": "deny",
    "unreachable_pub": "deny",
    "trivial_casts": "deny",
    "trivial_numeric_casts": "deny",
    "unused_qualifications": "deny",
    "unsafe_op_in_unsafe_fn": "deny",
}
CLIPPY_LINTS = {
    "all": {"level": "deny", "priority": -1},
    "pedantic": {"level": "deny", "priority": -1},
    "many_single_char_names": "allow",
    **dict.fromkeys(
        [
            "allow_attributes", "allow_attributes_without_reason", "cognitive_complexity",
            "dbg_macro", "expect_used", "float_cmp_const", "indexing_slicing",
            "lossy_float_literal", "multiple_unsafe_ops_per_block", "panic", "print_stderr",
            "print_stdout", "std_instead_of_core", "todo", "undocumented_unsafe_blocks",
            "unimplemented", "unreachable", "unwrap_used",
        ],
        "deny",
    ),
}
RUFF_IGNORE = (
    '["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001",'
    ' "S101", "T201"]'
)
TIDY_CHECKS = (
    "'-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,"
    "-bugprone-easily-swappable-parameters,-readability-identifier-length,"
    "-readability-magic-numbers,-readability-math-missing-parentheses,"
    "-readability-uppercase-literal-suffix,-cert-err33-c,"
    "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'"
)
TEXTS = {
    "tools/lint/clippy.toml": """
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": f"""
line-length = 100
[lint]
select = ["ALL"]
ignore = {RUFF_IGNORE}
""",
    "tools/lint/clang-tidy.yaml": f"""
Checks: {TIDY_CHECKS}
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
    ".cargo/config.toml": """
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
}
TS_OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}
ALLOW_RE = re.compile(r"#!?\[\s*(?:cfg_attr\s*\([^\]]*?\b)?allow\s*\(")
EXPECT_RE = re.compile(r"#!?\[\s*(?:cfg_attr\s*\([^\]]*?\b)?expect\s*\(")
NOQA = "# " + "noqa"
MARKERS = ("NOLINTNEXTLINE", "NOLINT", "cppcheck-suppress", "//nolint:")


def files(root: Path, suffixes: tuple[str, ...]) -> list[Path]:
    """Return the files of the tree with one of the suffixes, without the skipped folders."""
    return sorted(
        p
        for p in root.rglob("*")
        if p.is_file() and p.suffix in suffixes and not SKIP & set(p.relative_to(root).parts)
    )


def meaningful(text: str) -> list[str]:
    """Return the lines of a text without blank and comment lines, stripped at the right."""
    return [
        ln.rstrip() for ln in text.splitlines() if ln.strip() and not ln.lstrip().startswith("#")
    ]


def rule1(root: Path) -> list[tuple[str, str]]:
    """R1: the lint tables, the member [lints] tables and forbid(unsafe_code)."""
    faults = []
    cargo = root / "Cargo.toml"
    data = tomllib.loads(cargo.read_text(encoding="utf-8"))
    lints = data.get("workspace", {}).get("lints", {})
    if lints.get("rust") != RUST_LINTS:
        faults.append(("Cargo.toml", "[workspace.lints.rust] differs from lint standard v1"))
    if lints.get("clippy") != CLIPPY_LINTS:
        faults.append(("Cargo.toml", "[workspace.lints.clippy] differs from lint standard v1"))
    for path in files(root, (".toml",)):
        if path.name != "Cargo.toml":
            continue
        member = tomllib.loads(path.read_text(encoding="utf-8")).get("lints")
        if member != {"workspace": True}:
            rel = str(path.relative_to(root))
            faults.append((rel, "needs [lints] workspace = true and no [lints.*] table"))
    faults += unsafe_policy(root)
    return faults


def unsafe_policy(root: Path) -> list[tuple[str, str]]:
    """Require conditional forbid/deny and exactly one module-scoped SIMD exception."""
    policy = (
        '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
        '#![cfg_attr(feature = "simd", deny(unsafe_code))]'
    )
    exception = (
        '#[cfg_attr(any(target_arch = "x86_64", target_arch = "aarch64"), '
        'expect(unsafe_code, reason = "SIMD kernels: std::arch intrinsics, '
        'scalar kernels are the reference"))]'
    )
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    faults = []
    if policy not in lib:
        faults.append(("src/lib.rs", "needs conditional SIMD forbid and deny lines"))
    def compact(text: str) -> str:
        """Ignore formatting whitespace in an attribute."""
        return re.sub(r"\s+", "", text)

    module = '#[cfg(feature = "simd")]' + exception + "mod simd;"
    if compact(module) not in compact(lib):
        faults.append(("src/lib.rs", "needs the exact feature-gated SIMD module exception"))
    found = []
    for path in files(root / "src", (".rs",)):
        text = path.read_text(encoding="utf-8")
        found.extend(
            (str(path.relative_to(root)), compact(attr))
            for attr in attributes(text, EXPECT_RE)
            if re.search(r"\bunsafe_code\b", attr.split("reason", 1)[0])
        )
    if found != [("src/lib.rs", compact(exception))]:
        faults.append(("src/lib.rs", "only the SIMD module may expect unsafe_code"))
    if "#![deny(unsafe_code)]" in lib or "#![forbid(unsafe_code)]" in lib:
        faults.append(("src/lib.rs", "unconditional unsafe policy is not the SIMD policy"))
    return faults


def rule2(root: Path) -> list[tuple[str, str]]:
    """R2: the lint configuration files equal the texts of the standard."""
    faults = []
    for rel, text in TEXTS.items():
        path = root / rel
        if not path.is_file() or meaningful(path.read_text(encoding="utf-8")) != meaningful(text):
            faults.append((rel, "missing, or differs from lint standard v1"))
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    try:
        options = json.loads(ts.read_text(encoding="utf-8")).get("compilerOptions")
    except (OSError, ValueError):
        options = None
    if options != TS_OPTIONS:
        faults.append(("tools/lint/tsconfig.lint.json", "compilerOptions differ from v1"))
    has_go = any(p.name == "go.mod" for p in files(root, (".mod",)))
    if has_go and not (root / "tools" / "lint" / "golangci.yml").is_file():
        faults.append(("tools/lint/golangci.yml", "missing in a crate with Go"))
    return faults


def attributes(text: str, start_re: re.Pattern[str]) -> list[str]:
    """Return the texts of the attributes that start_re finds, up to the closing bracket."""
    out = []
    for m in start_re.finditer(text):
        depth = 0
        for i in range(m.start(), len(text)):
            if text[i] == "[":
                depth += 1
            elif text[i] == "]":
                depth -= 1
                if depth == 0:
                    out.append(text[m.start() : i + 1])
                    break
    return out


def expect_names(attribute: str) -> int:
    """Return the number of lint names of an expect attribute (before `reason`)."""
    inner = attribute.split("expect", 1)[1]
    inner = inner.split("reason", 1)[0]
    return len(re.findall(r"[A-Za-z_][\w:]*", inner))


def rule3_and_counts(root: Path) -> tuple[list[tuple[str, str]], dict[str, int]]:
    """R3 (allow, expect without reason, noqa) and the exception counts of R4."""
    faults = []
    counts: dict[str, int] = {}
    for path in files(root, (".rs", ".c", ".h", ".go", ".py")):
        rel = str(path.relative_to(root))
        text = path.read_text(encoding="utf-8")
        n = 0
        if path.suffix == ".rs":
            faults += [(rel, "an allow lint attribute") for _ in attributes(text, ALLOW_RE)]
            for attr in attributes(text, EXPECT_RE):
                if 'reason = "' not in attr:
                    faults.append((rel, "an expect attribute without reason"))
                n += expect_names(attr)
        if path.suffix == ".py" and NOQA in text:
            faults.append((rel, "a noqa comment"))
        if path.suffix in {".rs", ".c", ".h", ".go"}:
            for line in text.splitlines():
                n += sum(line.count(m) for m in MARKERS)
                n -= line.count("NOLINTNEXTLINE")  # counted once, not also as NOLINT
        if n:
            counts[rel] = n
    return faults, counts


def baseline_text(root: Path) -> str:
    """Return tools/lint/baseline.txt; without the file, join it from tools/lint/baseline.d/."""
    base = root / "tools" / "lint" / "baseline.txt"
    if base.is_file():
        return base.read_text(encoding="utf-8")
    done = subprocess.run(
        ["/usr/bin/env", "python3", "-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"],
        cwd=root, capture_output=True, text=True, check=True,
    )
    return done.stdout


def rule4(root: Path, counts: dict[str, int]) -> list[tuple[str, str]]:
    """R4: the counts equal tools/lint/baseline.txt."""
    listed: dict[str, int] = {}
    for line in meaningful(baseline_text(root)):
        rel, _, number = line.rpartition(" ")
        listed[rel] = int(number)
    faults = []
    for rel in sorted(set(listed) | set(counts)):
        if listed.get(rel, 0) != counts.get(rel, 0):
            want = f"{counts.get(rel, 0)} exceptions, baseline.txt says {listed.get(rel, 0)}"
            faults.append((rel, want))
    return faults


def ruff_pairs(root: Path) -> set[tuple[str, str]] | None:
    """Return the (file, code) pairs of ruff with tools/lint/ruff.toml, or None without ruff."""
    ruff = shutil.which("ruff")
    if ruff is None:
        return None
    # Fixed arguments keep repository filenames out of the command; Ruff discovers Python
    # files in the same two trees, including ignored files, and skips the same folders.
    done = subprocess.run(
        [
            "/usr/bin/env", "ruff", "check", "--config", "tools/lint/ruff.toml",
            "--output-format", "json", "--no-respect-gitignore", "--config", 'include = ["*.py"]',
            "--exclude", "target,.git,node_modules", "tools", "tests",
        ],
        cwd=root, capture_output=True, text=True, check=False,
    )
    findings = json.loads(done.stdout)
    return {(str(Path(d["filename"]).relative_to(root)), d["code"]) for d in findings}


def rule5(root: Path, *, use_ruff: bool) -> list[tuple[str, str]]:
    """R5: the ruff baseline file has its form and, with ruff, equals the findings."""
    rel = "tools/lint/ruff-baseline.toml"
    path = root / rel
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError):
        return [(rel, "missing or not TOML")]
    lint = data.get("lint", {})
    if set(data) - {"extend", "lint"} or data.get("extend") != "ruff.toml" or set(lint) - {
        "extend-per-file-ignores"
    }:
        return [(rel, 'must hold only extend = "ruff.toml" and [lint.extend-per-file-ignores]')]
    if not use_ruff:
        return []
    found = ruff_pairs(root)
    if found is None:
        return []
    listed = {(f, c) for f, codes in lint.get("extend-per-file-ignores", {}).items() for c in codes}
    if found != listed:
        new, gone = sorted(found - listed), sorted(listed - found)
        return [(rel, f"pairs differ from ruff: new {new}, gone {gone}")]
    return []


def check(root: Path, *, use_ruff: bool = True) -> tuple[list[tuple[str, str]], int]:
    """Return the faults of all rules and the number of baseline exceptions."""
    faults = rule1(root) + rule2(root)
    faults3, counts = rule3_and_counts(root)
    faults += faults3 + rule4(root, counts) + rule5(root, use_ruff=use_ruff)
    return faults, sum(counts.values())


def self_test() -> list[str]:
    """R6: a copy passes, and mutations of settings or exceptions make it fail."""
    problems = []
    breaks = {
        "an allow attribute": ("src/lib.rs", "#[allow(dead_code)]\nfn unused() {}\n", None),
        "pedantic at warn": ("Cargo.toml", None, None),
        "an unlisted expect": (
            "src/lib.rs",
            '#[expect(clippy::unwrap_used, reason = "x")]\nfn unlisted() {}\n',
            None,
        ),
        "a conditional allow": (
            "src/lib.rs",
            '#[cfg_attr(feature = "std", allow(dead_code))]\nfn unused() {}\n',
            None,
        ),
        "an expect without reason": (
            "src/lib.rs",
            "#[expect(dead_code)]\nfn unused() {}\n",
            "src/lib.rs 1\n",
        ),
        "extra shared ruff settings": (
            "tools/lint/ruff.toml",
            '\n[lint.per-file-ignores]\n"example.py" = ["S603"]\n',
            None,
        ),
        "two markers counted as one": (
            "src/lint_marker.rs",
            "// NOLINT NOLINT\n",
            "src/lint_marker.rs 1\n",
        ),
    }
    mutations = {
        "unsafe exception elsewhere": ("src/other.rs", "", '#[expect(unsafe_code, reason = "x")]'),
        "old unsafe deny": (
            "src/lib.rs", '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
            "#![deny(unsafe_code)]",
        ),
        "missing SIMD feature gate": ("src/lib.rs", '#[cfg(feature = "simd")]', ""),
        "missing SIMD deny": (
            "src/lib.rs", '#![cfg_attr(feature = "simd", deny(unsafe_code))]', "",
        ),
    }
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp) / "copy"
        shutil.copytree(ROOT, base, ignore=shutil.ignore_patterns(*SKIP))
        if check(base, use_ruff=False)[0]:
            problems.append("the unchanged copy does not pass")
        for what, (rel, extra, baseline) in breaks.items():
            work = Path(tmp) / what.replace(" ", "_")
            shutil.copytree(base, work)
            path = work / rel
            text = path.read_text(encoding="utf-8") if path.exists() else ""
            if extra is None:
                text = text.replace('pedantic = { level = "deny"', 'pedantic = { level = "warn"')
            else:
                text += extra
            path.write_text(text, encoding="utf-8")
            if baseline is not None:
                base_path = work / "tools" / "lint" / "baseline.txt"
                if not base_path.is_file():
                    base_path.write_text(baseline_text(work), encoding="utf-8")
                with base_path.open("a", encoding="utf-8") as stream:
                    stream.write(baseline)
            if not check(work, use_ruff=False)[0]:
                problems.append(f"the copy with {what} passes")
        for what, (rel, old, new) in mutations.items():
            path = base / rel
            original = path.read_text(encoding="utf-8") if path.exists() else ""
            path.write_text(original.replace(old, new) if old else new, encoding="utf-8")
            if not unsafe_policy(base):
                problems.append(f"the copy with {what} passes")
            if original:
                path.write_text(original, encoding="utf-8")
            else:
                path.unlink()
    return problems


def main() -> None:
    """Run the rules (or the self-test) and exit 1 on a fault."""
    if sys.argv[1:] == ["--self-test"]:
        problems = self_test()
        for p in problems:
            print(f"check_lints: --self-test: {p}")
        if problems:
            sys.exit(1)
        print("lint standard v1: self-test ok (11 breaks found)")
        return
    faults, n = check(ROOT)
    for rel, fault in faults:
        print(f"check_lints: {rel}: {fault}")
    if faults:
        sys.exit(1)
    print(f"lint standard v1: ok, {n} baseline exceptions")


if __name__ == "__main__":
    main()
