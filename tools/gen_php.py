"""Generate the PHP package files from the C headers of ricemath-teos10.

Run from the repository root: `python3 -I tools/gen_php.py` writes the files,
`python3 -I tools/gen_php.py --check` fails when a file differs from its generated text.
"""
from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INCLUDE = ROOT / "capi" / "include"
HEADERS = (
    "ricemath_teos10.h",
    "ricemath_teos10_bulk.h",
    "ricemath_teos10_uncertain.h",
    "ricemath_teos10_propagate.h",
    "ricemath_teos10_measured.h",
)
PHP = ROOT / "php"
FUNCTIONS_MD = ROOT / "docs" / "pages" / "functions.md"
README = PHP / "README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
PREFIX = "rm_teos10_"
DETAIL = "rm_teos10_error_detail *"
HAND_WRITTEN = {
    "rm_teos10_error_kind", "rm_teos10_error_kind_name", "rm_teos10_version",
    "rm_teos10_note_text", "rm_teos10_bulk_function_id", "rm_teos10_bulk_input_count",
    "rm_teos10_bulk_output_count", "rm_teos10_bulk_call",
}
STATS_REASON = "The statistics structure holds pointers to memory of the caller."
NOT_IN_PACKAGE = {
    "rm_teos10_bulk_stats_size": STATS_REASON,
    "rm_teos10_bulk_call_stats": STATS_REASON,
    "rm_teos10_bulk_stats_merge": STATS_REASON,
    "rm_teos10_bulk_summary_merge": STATS_REASON,
}
UNITS = {
    "sa": "g/kg", "sa1": "g/kg", "sa2": "g/kg", "sa_bulk": "g/kg", "sr": "g/kg",
    "delta_sa": "g/kg", "ct": "degrees C", "ct1": "degrees C", "ct2": "degrees C",
    "t": "degrees C", "pt": "degrees C", "pt0": "degrees C", "t_ih": "degrees C",
    "p": "dbar", "p1": "dbar", "p2": "dbar", "p_ref": "dbar", "sp": "no unit",
    "lat": "degrees", "z": "m", "grav": "m/s^2", "distance": "m", "w_ih": "kg/kg",
    "saturation_fraction": "no unit", "h": "J/kg", "h_bulk": "J/kg",
    "h_pot_bulk": "J/kg", "entropy": "J/(kg K)", "rho": "kg/m^3",
}
SUFFIXES = (
    ("_f32_u", "float", "measured"), ("_propagate_f32", "float", "propagate"),
    ("_f32", "float", "plain"), ("_u", "double", "measured"),
    ("_propagate", "double", "propagate"),
)
COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)
TYPEDEF = re.compile(r"typedef struct\s*\w*\s*\{.*?\}\s*(\w+);", re.DOTALL)
OUT_COUNT = re.compile(r"/\* out points to (\d+) consecutive[^*]*\*/\s*int32_t (\w+)\(")
STATEMENT = re.compile(
    r"^(const char \*|int32_t|int64_t|size_t|uint32_t)\s*(\w+)\((.*)\)$", re.DOTALL,
)


@dataclass(frozen=True)
class Param:
    """One C parameter."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function."""

    name: str
    params: tuple[Param, ...]
    decl: str

    @property
    def base(self) -> str:
        """Return the name without the prefix, the precision and the form."""
        return split_name(self.name)[0]

    @property
    def ctype(self) -> str:
        """Return the C float type of the precision."""
        return split_name(self.name)[1]

    @property
    def form(self) -> str:
        """Return plain, measured or propagate."""
        return split_name(self.name)[2]


@dataclass(frozen=True)
class Parsed:
    """The types, the functions and the result counts of the headers."""

    types: dict[str, str]
    funcs: list[Func]
    counts: dict[str, int]


def split_name(cname: str) -> tuple[str, str, str]:
    """Return the base, the C float type and the form of a C function name."""
    base = cname.removeprefix(PREFIX)
    for suffix, ctype, form in SUFFIXES:
        if base.endswith(suffix):
            return base.removesuffix(suffix), ctype, form
    return base, "double", "plain"


def camel(base: str) -> str:
    """Return the lower camel case form of a snake case name."""
    parts = base.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def method_name(f: Func) -> str:
    """Return the PHP method name of a wrapped function."""
    tail = {"plain": "", "measured": "Measured", "propagate": "Propagate"}[f.form]
    prec = "F32" if f.ctype == "float" else ""
    return camel(f.base) + prec + tail


def parse_params(text: str) -> tuple[Param, ...]:
    """Parse the parameter list of a C declaration."""
    if text.strip() in ("", "void"):
        return ()
    out = []
    for part in text.split(","):
        m = re.match(r"^(.*?)(\w+)$", part.strip())
        if m is None:
            message = f"cannot read the parameter: {part!r}"
            raise ValueError(message)
        out.append(Param(" ".join(m.group(1).split()), m.group(2)))
    return tuple(out)


def clean(text: str) -> str:
    """Remove comments, preprocessor lines and the extern block lines."""
    text = COMMENT.sub("", text)
    keep = [
        ln for ln in text.splitlines()
        if not ln.startswith("#") and ln.strip() not in ('extern "C" {', "}")
    ]
    return "\n".join(keep)


def parse_header(text: str) -> Parsed:
    """Parse one header text."""
    counts = {m.group(2): int(m.group(1)) for m in OUT_COUNT.finditer(text)}
    body = clean(text)
    types = {}
    for m in TYPEDEF.finditer(body):
        lines = [" ".join(ln.split()) for ln in m.group(0).splitlines() if ln.strip()]
        types[m.group(1)] = "\n".join(lines)
    funcs = []
    for stmt in TYPEDEF.sub("", body).split(";"):
        flat = " ".join(stmt.split())
        m = STATEMENT.match(flat)
        if m:
            funcs.append(Func(m.group(2), parse_params(m.group(3)), flat + ";"))
    return Parsed(types, funcs, counts)


def parse_all() -> Parsed:
    """Parse all headers; each type and each function is kept one time."""
    types: dict[str, str] = {}
    funcs: dict[str, Func] = {}
    counts: dict[str, int] = {}
    for name in HEADERS:
        one = parse_header((INCLUDE / name).read_text(encoding="utf-8"))
        types.update({k: v for k, v in one.types.items() if k not in types})
        funcs.update({f.name: f for f in one.funcs if f.name not in funcs})
        counts.update({k.removeprefix(PREFIX): v for k, v in one.counts.items()})
    return Parsed(types, list(funcs.values()), counts)


def declarations(parsed: Parsed) -> str:
    """Return the text of php/src/declarations.h."""
    head = "/* DO NOT EDIT: made by tools/gen_php.py from the headers in capi/include. */\n"
    types = "\n".join(parsed.types.values())
    funcs = "\n".join(f.decl for f in parsed.funcs)
    return f"{head}{types}\n{funcs}\n"


def is_out(p: Param) -> bool:
    """Tell if a parameter is a result pointer."""
    return p.ctype in ("double *", "float *")


def is_array(p: Param) -> bool:
    """Tell if a parameter is an input array."""
    return p.ctype in ("const double *", "const float *")


def is_measured(p: Param) -> bool:
    """Tell if a parameter is a measured input."""
    return p.ctype.startswith("rm_measured") and "*" not in p.ctype


def is_wrapped(f: Func) -> bool:
    """Tell if the generator writes a method for the function."""
    last = f.params[-1].ctype if f.params else ""
    return last == DETAIL and f.name not in HAND_WRITTEN


def out_count(f: Func, parsed: Parsed) -> int:
    """Return the number of results of the out argument of a function."""
    return parsed.counts.get(f.base, 1)


def out_length(f: Func) -> str:
    """Return the PHP expression of the length of an array result."""
    return "max($n - 1, 0)" if f.base.endswith("_profile") else "$n"


def sig_part(p: Param) -> str:
    """Return the PHP parameter text of an input."""
    if p.ctype == "uint32_t":
        return f"int ${p.name}"
    if is_array(p):
        return f"array ${p.name}"
    if is_measured(p):
        return f"Measured ${p.name}"
    return f"float ${p.name}"


def wrap_plain(f: Func, parsed: Parsed) -> tuple[list[str], str, str]:
    """Return the signature, the body and the return type of a plain method."""
    sig, args, arrays, outs = [], [], [], []
    for p in f.params[:-1]:
        if is_out(p):
            outs.append(p.name)
        elif p.ctype == "size_t":
            args.append("$n")
        else:
            sig.append(sig_part(p))
            args.append(f"${p.name}")
            arrays += [f"${p.name}"] if is_array(p) else []
    count = out_count(f, parsed)
    size = out_length(f) if arrays else str(count)
    spec = ", ".join(f"'{o}' => {size}" for o in outs)
    pre = f"        $n = Native::sameLength({', '.join(arrays)});\n" if arrays else ""
    call = f"Native::call('{f.name}', '{f.ctype}', [{', '.join(args)}], [{spec}])"
    if len(outs) > 1:
        return sig, f"{pre}        return {call};", "array"
    if arrays or count > 1:
        return sig, f"{pre}        return {call}['{outs[0]}'];", "array"
    return sig, f"{pre}        return {call}['{outs[0]}'][0];", "float"


def wrap_measured(f: Func, parsed: Parsed) -> tuple[list[str], str, str]:
    """Return the signature, the body and the return type of a measured method."""
    params = [p for p in f.params[:-1] if not p.ctype.endswith("*")]
    sig = [sig_part(p) for p in params]
    args = ", ".join(f"${p.name}" for p in params)
    count = out_count(f, parsed)
    call = f"Native::measured('{f.name}', '{f.ctype}', {count}, [{args}])"
    if count == 1:
        return sig, f"        return {call}[0];", "Result"
    return sig, f"        return {call};", "array"


def wrap_propagate(f: Func, parsed: Parsed) -> tuple[list[str], str, str] | None:
    """Return the parts of a propagate method, or None when there is no measured twin."""
    twin = PREFIX + f.base + ("_f32" if f.ctype == "float" else "") + "_u"
    found = next((g for g in parsed.funcs if g.name == twin), None)
    if found is None:
        return None
    n_in = sum(1 for p in found.params if is_measured(p))
    ints = [p for p in found.params if p.ctype == "uint32_t"]
    sig = [f"int ${p.name}" for p in ints] + ["array $values", "array $stdDevs",
                                               "?array $corr = null"]
    ints_text = ", ".join(f"${p.name}" for p in ints)
    count = out_count(f, parsed)
    call = (f"        return Native::propagate('{f.name}', '{f.ctype}', "
            f"[{n_in}, {count}], [{ints_text}], [$values, $stdDevs, $corr]);")
    return sig, call, "array"


def method_text(f: Func, parsed: Parsed) -> str | None:
    """Return the PHP text of the method of a function, or None."""
    if f.form == "plain":
        parts: tuple[list[str], str, str] | None = wrap_plain(f, parsed)
    elif f.form == "measured":
        parts = wrap_measured(f, parsed)
    else:
        parts = wrap_propagate(f, parsed)
    if parts is None:
        return None
    sig, body, ret = parts
    head = f"    /** Calls {f.name}. */\n"
    return (f"{head}    public static function {method_name(f)}({', '.join(sig)}): {ret}\n"
            f"    {{\n{body}\n    }}\n")


def php_class(parsed: Parsed) -> tuple[str, dict[str, str]]:
    """Return the text of Teos10.php and the reasons of the functions it lacks."""
    skipped = NOT_IN_PACKAGE.copy()
    methods: list[str] = []
    seen: dict[str, str] = {}
    known = {f.name for f in parsed.funcs}
    for f in parsed.funcs:
        if f.name in HAND_WRITTEN or f.name in NOT_IN_PACKAGE:
            continue
        if f.name.endswith(("_ratio", "_i64")) and f.name.rsplit("_", 1)[0] in known:
            skipped[f.name] = "The forms of this language come with its own task."
            continue
        if not is_wrapped(f):
            skipped[f.name] = "The function has no result pointer of the shape of this package."
            continue
        text = method_text(f, parsed)
        if text is None:
            skipped[f.name] = "The function has no uncertain form with the same inputs."
            continue
        key = method_name(f).lower()
        if key in seen:
            message = f"two C functions give the PHP name {key}: {seen[key]}, {f.name}"
            raise ValueError(message)
        seen[key] = f.name
        methods.append(text)
    head = (
        "<?php\n// DO NOT EDIT: made by tools/gen_php.py from the headers in capi/include.\n"
        "declare(strict_types=1);\n\nnamespace RiceMath\\Teos10;\n\n"
        "/** Static methods over the C library: one for each function. */\n"
        "final class Teos10\n{\n"
    )
    return head + "\n".join(methods) + "}\n", skipped


def tsv(skipped: dict[str, str]) -> str:
    """Return the text of php/not-in-this-package.tsv."""
    lines = [f"{name.removeprefix(PREFIX)}\t{why}" for name, why in sorted(skipped.items())]
    return "\n".join(lines) + "\n"


def sections() -> dict[str, tuple[str, list[tuple[str, str]], str]]:
    """Read functions.md: the paragraph, the inputs and the result of each function."""
    text = FUNCTIONS_MD.read_text(encoding="utf-8")
    out: dict[str, tuple[str, list[tuple[str, str]], str]] = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        name = block.splitlines()[0].strip().strip("`")
        para = re.search(r"^\*\*In plain words:\*\*.*?(?:\n\n|\Z)", block, re.MULTILINE | re.DOTALL)
        inputs = re.findall(r"^- `(\w+)`: (.*)$", block, re.MULTILINE)
        result = re.search(r"^\*\*Result:\*\* (.*)$", block, re.MULTILINE)
        out[name] = (
            para.group(0).strip() if para else "",
            inputs,
            result.group(1) if result else "",
        )
    return out


def unit_of(name: str, doc: dict[str, str]) -> str:
    """Return the unit of an input."""
    if name in UNITS:
        return UNITS[name]
    found = re.search(r" in ([\w/^ ]+?)(?: \(|\.|,|;|$)", doc.get(name, ""))
    return found.group(1) if found else "no unit"


def table_and_sections(parsed: Parsed) -> str:
    """Return the function table and the function sections of the page."""
    docs = sections()
    bases: dict[str, set[str]] = {}
    plain: dict[str, Func] = {}
    for f in parsed.funcs:
        if not is_wrapped(f) or f.name in NOT_IN_PACKAGE:
            continue
        bases.setdefault(f.base, set()).add(("F32 " if f.ctype == "float" else "") + f.form)
        if f.form == "plain" and f.ctype == "double":
            plain[f.base] = f
    rows = ["| Function | Inputs (unit) | Result (unit) | Other forms |", "|---|---|---|---|"]
    secs = []
    for base in sorted(plain, key=camel):
        doc = docs.get(base)
        rows.append(table_row(plain[base], bases[base], doc))
        if doc and doc[0]:
            secs.append(f"### {camel(base)}\n\n`{signature(plain[base])}`\n\n{doc[0]}\n")
    secs += form_sections(docs, plain)
    return "\n".join(rows) + "\n\n" + "\n".join(secs)


def form_sections(docs: dict[str, tuple[str, list[tuple[str, str]], str]],
                  plain: dict[str, Func]) -> list[str]:
    """Return the sections of the uncertain forms that functions.md describes by themselves."""
    out = []
    for name in sorted(docs):
        m = re.fullmatch(r"(\w+?)_(u|propagate)", name)
        if m and m.group(1) in plain and docs[name][0]:
            word = "Measured" if m.group(2) == "u" else "Propagate"
            out.append(f"### {camel(m.group(1))}{word} (`{name}`)\n\n{docs[name][0]}\n")
    return out


def signature(f: Func) -> str:
    """Return the PHP signature text of a plain method for the page."""
    ins = [sig_part(p) for p in f.params[:-1] if not is_out(p) and p.ctype != "size_t"]
    return f"Teos10::{method_name(f)}({', '.join(ins)})"


def table_row(f: Func, forms: set[str], doc: tuple[str, list[tuple[str, str]], str] | None) -> str:
    """Return one line of the function table."""
    notes = dict(doc[1]) if doc else {}
    ins = [p for p in f.params[:-1] if not is_out(p) and p.ctype != "size_t"]
    text = ", ".join(
        f"`{p.name}` ({'integer order' if p.ctype == 'uint32_t' else unit_of(p.name, notes)})"
        if not is_array(p) else f"`{p.name}` (list, {unit_of(p.name, notes)})"
        for p in ins
    )
    fallback = "the value that the function name says (unit: see the C page)"
    result = doc[2].rstrip(".") if doc and doc[2] else fallback
    other = ["float: `" + method_name(f) + "F32`"] if "F32 plain" in forms else []
    if "measured" in forms:
        other.append("uncertain: `" + method_name(f) + "Measured`")
    if "propagate" in forms:
        other.append("`" + method_name(f) + "Propagate`")
    cells = [f"`{method_name(f)}`", text or "none", result, "; ".join(other) or "none"]
    return "| " + " | ".join(c.replace("|", "/") for c in cells) + " |"


def readme(parsed: Parsed) -> str:
    """Return the page with the generated block."""
    page = README.read_text(encoding="utf-8")
    if BEGIN not in page or END not in page:
        message = f"{README} has no marker {BEGIN} or {END}"
        raise ValueError(message)
    head, rest = page.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n\n{table_and_sections(parsed)}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Return the text of each generated file."""
    parsed = parse_all()
    code, skipped = php_class(parsed)
    return {
        PHP / "src" / "declarations.h": declarations(parsed),
        PHP / "src" / "Teos10.php": code,
        PHP / "not-in-this-package.tsv": tsv(skipped),
        README: readme(parsed),
    }


def main(argv: list[str]) -> int:
    """Write the files, or check them with --check."""
    check = "--check" in argv
    bad = 0
    for path, text in outputs().items():
        if check:
            same = path.exists() and path.read_text(encoding="utf-8") == text
            if not same:
                print(f"gen_php: {path.relative_to(ROOT)} differs from its generated text")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
