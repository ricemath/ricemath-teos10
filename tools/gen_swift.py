"""Write the Swift wrapper files and the function table of swift/README.md from the C headers.

Run from any folder: `python3 -I tools/gen_swift.py`. With `--check` nothing is written and a
difference between the files and the generated text is an error (exit code 1).
"""
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INC = ROOT / "capi/include"
SRC = ROOT / "swift/Sources/RiceMathTeos10"
TESTS = ROOT / "swift/tests/RiceMathTeos10Tests"
PAGE = ROOT / "swift/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
START = "<!-- functions:start -->"
END = "<!-- functions:end -->"
SKIP = {"error_kind", "error_kind_name", "version"}
PROFILES = {"n_squared_profile", "turner_profile", "geo_strf_dyn_height_trapz",
            "geo_strf_montgomery_trapz"}
UNITS = {
    "sa": "g/kg", "sr": "g/kg", "delta_sa": "g/kg", "sa1": "g/kg", "sa2": "g/kg",
    "sp": "no unit", "t": "degrees C", "ct": "degrees C", "pt": "degrees C", "pt0": "degrees C",
    "ct1": "degrees C", "ct2": "degrees C", "p": "dbar", "p1": "dbar", "p2": "dbar",
    "p_ref": "dbar", "lat": "degrees", "z": "m", "h": "J/kg", "entropy": "J/(kg K)",
    "saturation_fraction": "no unit", "grav": "m/s^2", "distance": "m",
}
HEADER_LINES = ("// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/*.h.",
                "// A change of a header needs a new run of that tool.")


@dataclass
class Arg:
    """One parameter of a C function."""

    ctype: str
    ptr: bool
    name: str


@dataclass
class Fn:
    """One C function of a header."""

    cname: str
    args: list[Arg]
    count: int = 1

    @property
    def short(self) -> str:
        """Return the name without the prefix."""
        return self.cname[len("rm_teos10_"):]


def camel(name: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    parts = name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def parse_arg(text: str) -> Arg:
    """Return the parameter of one C parameter text."""
    ptr = "*" in text
    words = text.replace("*", " ").split()
    words = [w for w in words if w != "const"]
    return Arg(words[0], ptr, words[-1])


def parse_header(path: Path) -> list[Fn]:
    """Return the int32_t functions of a header, with the result count of the plain header."""
    text = path.read_text(encoding="utf-8")
    pattern = (r"/\* out points to (\d) consecutive"
               r"|^int32_t (rm_teos10_\w+)\(([^;]*?)\);")
    found: list[Fn] = []
    count = 1
    for m in re.finditer(pattern, text, re.MULTILINE):
        if m.group(1):
            count = int(m.group(1))
            continue
        args = [parse_arg(a) for a in m.group(3).replace("\n", " ").split(",")]
        found.append(Fn(m.group(2), args, count))
        if not m.group(2).endswith("_f32"):
            count = 1
    return found


def split_variant(fn: Fn, kinds: tuple[str, ...]) -> tuple[str, bool]:
    """Return the base name and the float flag of a function with a suffix list."""
    name = fn.short
    f32 = False
    for suffix in kinds:
        name = name.removesuffix(suffix)
    if name.endswith("_f32"):
        name = name.removesuffix("_f32")
        f32 = True
    return name, f32


def ty(*, f32: bool) -> str:
    """Return the Swift floating point type."""
    return "Float" if f32 else "Double"


def result_type(count: int, inner: str) -> str:
    """Return the Swift result type for a count of results."""
    return {1: inner, 2: f"Pair<{inner}>", 3: f"Triple<{inner}>"}[count]


def result_expr(count: int, item: str) -> str:
    """Return the Swift expression of the result; item has {i} for the index."""
    items = [item.format(i=i) for i in range(count)]
    if count == 1:
        return items[0]
    names = ["first", "second", "third"]
    return ("Pair" if count == 2 else "Triple") + "(" + ", ".join(
        f"{n}: {i}" for n, i in zip(names, items, strict=False)) + ")"


def plain_inputs(fn: Fn) -> list[Arg]:
    """Return the numeric inputs of a scalar function, orders included."""
    return [a for a in fn.args if not a.ptr and a.ctype != "rm_teos10_error_detail"]


def swift_param(arg: Arg, *, f32: bool) -> str:
    """Return the Swift parameter text of a numeric input."""
    kind = "UInt32" if arg.ctype == "uint32_t" else ty(f32=f32)
    return f"_ {camel(arg.name)}: {kind}"


def emit_scalar(fn: Fn, *, f32: bool) -> str:
    """Return the Swift method of a plain scalar function."""
    base, _ = split_variant(fn, ())
    cname = "rm_teos10_" + base + ("_f32" if f32 else "")
    ins = plain_inputs(fn)
    params = ", ".join(swift_param(a, f32=f32) for a in ins)
    call = ", ".join([camel(a.name) for a in ins] + ["o", "d"])
    t = ty(f32=f32)
    return (f"    /// Calls `{cname}`.\n"
            f"    public static func {camel(base)}({params}) throws -> "
            f"{result_type(fn.count, t)} {{\n"
            f"        let r: [{t}] = try callOut({fn.count}) {{ o, d in {cname}({call}) }}\n"
            f"        return {result_expr(fn.count, 'r[{i}]')}\n    }}\n")


def emit_profile(fn: Fn, *, f32: bool) -> str:
    """Return the Swift method of a profile or trapz function."""
    base = fn.short.removesuffix("_f32")
    cname = "rm_teos10_" + base + ("_f32" if f32 else "")
    t = ty(f32=f32)
    extra = [a for a in fn.args if not a.ptr and a.ctype in ("double", "float")]
    params = ", ".join(["_ sa: [" + t + "], _ ct: [" + t + "], _ p: [" + t + "]"]
                       + [f"{camel(a.name)}: {t}" for a in extra])
    ex = "".join(f"{camel(a.name)}, " for a in extra)
    if base == "turner_profile":
        lens, ret = "m, m, m", f"TurnerProfile<{t}>"
        outs = "o[0], o[1], o[2], "
        make = "TurnerProfile(tu: r[0], rsubRho: r[1], pMid: r[2])"
    elif base == "n_squared_profile":
        lens, ret = "m, m", f"NSquaredProfile<{t}>"
        outs = "o[0], o[1], "
        make = "NSquaredProfile(n2: r[0], pMid: r[1])"
    else:
        lens, ret, outs, make = "sa.count", f"[{t}]", "o[0], ", "r[0]"
    pre = "a, b, c, n"
    m_line = "" if "m" not in lens else "        let m = Swift.max(sa.count - 1, 0)\n"
    return (f"    /// Calls `{cname}`.\n"
            f"    public static func {camel(base)}({params}) throws -> {ret} {{\n"
            f"{m_line}"
            f"        let r: [[{t}]] = try callProfile(sa, ct, p, [{lens}]) "
            f"{{ a, b, c, n, o, d in\n"
            f"            {cname}({pre}, {ex}{outs}d)\n        }}\n"
            f"        return {make}\n    }}\n")


def emit_measured(fn: Fn, *, f32: bool) -> str:
    """Return the Swift method of an uncertain (_u) function."""
    base, _ = split_variant(fn, ("_u",))
    t = ty(f32=f32)
    sfx = "_f32" if f32 else ""
    reals = [a for a in fn.args if a.ctype.startswith("rm_measured") and not a.ptr]
    orders = [a for a in fn.args if a.ctype == "uint32_t"]
    params = ", ".join([f"_ {camel(a.name)}: UInt32" for a in orders]
                       + [f"_ {camel(a.name)}: Measured<{t}>" for a in reals])
    call = ", ".join([camel(a.name) for a in orders] + [camel(a.name) + ".c" for a in reals]
                     + ["o", "d"])
    out = "rm_measured_out" + sfx
    inner = f"MeasuredOut<{t}>"
    return (f"    /// Calls `{fn.cname}`.\n"
            f"    public static func {camel(base)}({params}) throws -> "
            f"{result_type(fn.count, inner)} {{\n"
            f"        let r = try callStruct({out}(), {fn.count}) {{ o, d in "
            f"{fn.cname}({call}) }}\n"
            f"        return {result_expr(fn.count, 'MeasuredOut(r[{i}])')}\n    }}\n")


def emit_propagate(fn: Fn, n_in: int, *, f32: bool) -> str:
    """Return the Swift method of a _propagate function."""
    base = fn.short.removesuffix("_f32").removesuffix("_propagate")
    t = ty(f32=f32)
    orders = [a for a in fn.args if a.ctype == "uint32_t"]
    head = "".join(f"_ {camel(a.name)}: UInt32, " for a in orders)
    pre = "".join(f"{camel(a.name)}, " for a in orders)
    return (f"    /// Calls `{fn.cname}`.\n"
            f"    public static func {camel(base)}Propagate({head}value: [{t}], stdDev: [{t}], "
            f"correlation: [{t}]? = nil, gradient: Bool = false) throws -> Propagated<{t}> {{\n"
            f"        try propagateCall(inputs: {n_in}, outputs: {fn.count}, value: value, "
            f"stdDev: stdDev, correlation: correlation, gradient: gradient) "
            f"{{ v, s, c, ov, os, on, og, d in\n"
            f"            {fn.cname}({pre}v, s, c, ov, os, on, og, d)\n        }}\n    }}\n")


class Model:
    """The functions of the headers, grouped by kind."""

    def __init__(self) -> None:
        """Read the headers."""
        plain = parse_header(INC / "ricemath_teos10.h")
        # The number forms of this language come with their own task.
        self.plain = {f.short: f for f in plain
                      if not f.short.endswith("_f32") and f.short not in SKIP
                      and not any(a.ctype in ("rm_ratio", "int64_t") for a in f.args)}
        self.measured = {f.short.removesuffix("_u"): f for f in
                         parse_header(INC / "ricemath_teos10_measured.h")
                         if f.short.endswith("_u") and "_f32" not in f.short}
        self.propagate = {f.short.removesuffix("_propagate"): f for f in
                          parse_header(INC / "ricemath_teos10_propagate.h")
                          if not f.short.endswith("_f32")}
        for base, fn in self.measured.items():
            fn.count = self.plain[base].count
        for base, fn in self.propagate.items():
            fn.count = self.plain[base].count

    def inputs(self, base: str) -> list[Arg]:
        """Return the numeric inputs of a base function (profiles: three arrays)."""
        return plain_inputs(self.plain[base])


def float_fn(fn: Fn, suffixes: tuple[str, ...]) -> Fn:
    """Return the f32 form of an f64 function description."""
    new = Fn(fn.cname, fn.args, fn.count)
    for s in suffixes:
        if fn.cname.endswith(s):
            new.cname = fn.cname[:-len(s)] + "_f32" + s
            return new
    new.cname = fn.cname + "_f32"
    return new


def build_plain(model: Model) -> str:
    """Return the text of Teos10.generated.swift."""
    out = [*HEADER_LINES, "import CRiceMathTeos10", "", "extension Teos10 {"]
    for base in sorted(model.plain):
        fn = model.plain[base]
        emit = emit_profile if base in PROFILES else emit_scalar
        out.extend((emit(fn, f32=False), emit(float_fn(fn, ()), f32=True)))
    out.append("}")
    return "\n".join(out) + "\n"


def build_measured(model: Model) -> str:
    """Return the text of Measured.generated.swift."""
    out = [*HEADER_LINES, "import CRiceMathTeos10", "", "extension Teos10 {"]
    for base in sorted(model.measured):
        fn = model.measured[base]
        out.extend((emit_measured(fn, f32=False),
                    emit_measured(float_fn(fn, ("_u",)), f32=True)))
    out.append("}")
    return "\n".join(out) + "\n"


def build_propagate(model: Model) -> str:
    """Return the text of Propagate.generated.swift."""
    out = [*HEADER_LINES, "import CRiceMathTeos10", "", "extension Teos10 {"]
    for base in sorted(model.propagate):
        fn = model.propagate[base]
        n_in = len([a for a in model.measured[base].args if a.ctype == "rm_measured"])
        out.extend((emit_propagate(fn, n_in, f32=False),
                    emit_propagate(float_fn(fn, ()), n_in, f32=True)))
    out.append("}")
    return "\n".join(out) + "\n"


def dispatch_case(fn: Fn, *, f32: bool) -> str:
    """Return one case of the replay switch."""
    ins = plain_inputs(fn)
    t = ty(f32=f32)
    n_ord = len([a for a in ins if a.ctype == "uint32_t"])
    args = []
    k = 0
    for a in ins:
        if a.ctype == "uint32_t":
            args.append(f"orders[{len(args) - k}]")
        else:
            args.append(f"{t}(args[{k}])")
            k += 1
    base = fn.short
    cnt = fn.count
    expr = ", ".join(f"Double(r.{n})" for n in ["first", "second", "third"][:cnt]) \
        if cnt > 1 else "Double(r)"
    return (f'    case "{base}":\n'
            f"        guard orders.count == {n_ord}, args.count == {len(ins) - n_ord} "
            f"else {{ return nil }}\n"
            f"        let r = try Teos10.{camel(base)}({', '.join(args)})\n"
            f"        return [{expr}]\n")


def build_dispatch(model: Model) -> str:
    """Return the text of the replay dispatch file of the tests."""
    out = [*HEADER_LINES, "import RiceMathTeos10", ""]
    for f32 in (False, True):
        sig = (f"func replayPlain{'F32' if f32 else ''}(_ name: String, orders: [UInt32], "
               "args: [Double]) throws -> [Double]? {")
        out.extend((sig, "    switch name {"))
        out.extend(dispatch_case(model.plain[b], f32=f32) for b in sorted(model.plain)
                   if b not in PROFILES)
        out.append("    default:\n        return nil\n    }\n}\n")
    out.append("func replayPropagate(_ name: String, orders: [UInt32], value: [Double], "
               "stdDev: [Double]) throws -> Propagated<Double>? {\n    switch name {")
    for base in sorted(model.propagate):
        pre = "".join(f"orders[{i}], " for i in range(
            len([a for a in model.propagate[base].args if a.ctype == "uint32_t"])))
        n_ord = pre.count("orders")
        out.append(f'    case "{base}":\n'
                   f"        guard orders.count == {n_ord} else {{ return nil }}\n"
                   f"        return try Teos10.{camel(base)}Propagate({pre}value: value, "
                   "stdDev: stdDev, gradient: true)")
    out.append("    default:\n        return nil\n    }\n}")
    return "\n".join(out) + "\n"


def sections() -> dict[str, str]:
    """Map each function name of docs/pages/functions.md to its section text."""
    text = FUNCTIONS_MD.read_text(encoding="utf-8")
    out: dict[str, str] = {}
    pattern = r"^### `?(\w+)`?\s*\n(.*?)(?=^#{2,3} |\Z)"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        body = re.split(r"^\*\*Method:\*\*.*$", m.group(2), flags=re.MULTILINE)[0]
        # Sections originate two directories below the root; this page is one below it.
        body = body.replace("](../../", "](../")
        out[m.group(1)] = body.strip()
    return out


def public_functions() -> list[str]:
    """Return the function names that the crate root re-exports."""
    text = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    # Generated forms share their plain function's language documentation.
    generated = {
        name
        for path in (ROOT / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    names: list[str] = []
    for m in re.finditer(r"^pub use [\w:]+::(\{[^}]*\}|\w+);", text, re.MULTILINE):
        names.extend(n for n in re.findall(r"\w+", m.group(1))
                     if n[0].islower() and n not in generated)
    return names


def unit_of(name: str) -> str:
    """Return the unit text of an input name."""
    return UNITS.get(name, "see the section")


def result_unit(body: str) -> str:
    """Return the Result text of a section, cut at 60 characters."""
    m = re.search(r"\*\*Result:\*\*\s*(.*)", body)
    if not m:
        return "see the section"
    text = m.group(1).strip().rstrip(".")
    return text if len(text) <= 60 else text[:57].rsplit(" ", 1)[0] + " ..."


def table_row(model: Model, base: str, body: str) -> str:
    """Return one table line for a base function."""
    if base in PROFILES:
        ins = "arrays sa (g/kg), ct (degrees C), p (dbar)"
    else:
        ins = ", ".join(f"{a.name} ({unit_of(a.name)})" if a.ctype != "uint32_t"
                        else f"{a.name} (order)" for a in model.inputs(base))
    forms = ["`Double`, `Float`"]
    if base in model.measured:
        forms.append("`Measured`")
    if base in model.propagate:
        forms.append("`" + camel(base) + "Propagate`")
    return (f"| `{camel(base)}` | {', '.join(forms)} | {ins} | {result_unit(body)} |")


BULK_ROWS = (
    ("| `Bulk.call` | `Double` columns | one array of values for each input (units as the "
     "function) | one array for each result, and a status for each row |"),
    ("| `Bulk.callStats` | `Double` columns | as `Bulk.call` | the same, and a `BulkStatistics` "
     "value (count, mean, minimum, maximum, limits, histogram) |"),
    "| `Summary.merged(with:)` | `Summary` | two summaries | one summary of the joined input |",
)


def swift_forms(model: Model, base: str) -> str:
    """Return the Swift signature lines of a section."""
    fn = model.plain[base]
    if base in PROFILES:
        return f"`Teos10.{camel(base)}(_ sa: [Double], _ ct: [Double], _ p: [Double], ...)`"
    params = ", ".join(f"_ {camel(a.name)}: Double" if a.ctype != "uint32_t"
                       else f"_ {camel(a.name)}: UInt32" for a in model.inputs(base))
    lines = [(f"`Teos10.{camel(base)}({params}) throws -> "
              f"{result_type(fn.count, 'Double')}`")]
    lines.append("The `Float` form takes and returns `Float`.")
    if base in model.measured:
        lines.append("The uncertain form takes `Measured<Double>` for each input that is not "
                     "an order, and returns `MeasuredOut<Double>`.")
    if base in model.propagate:
        lines.append(f"`Teos10.{camel(base)}Propagate(value:stdDev:correlation:gradient:)` "
                     "returns `Propagated<Double>`.")
    return "\n\n".join(lines)


def build_page_block(model: Model) -> str:
    """Return the text between the two marker comments of the page."""
    secs = sections()
    bases = sorted(model.plain)
    rows = ["| Function | Forms | Inputs and units | Result and unit |",
            "| --- | --- | --- | --- |"]
    rows.extend(table_row(model, b, secs.get(b, "")) for b in bases)
    rows.extend(BULK_ROWS)
    mine = {norm(b) for b in bases}
    missing = [n for n in public_functions() if norm(n) not in mine]
    parts = ["## Functions", "", "\n".join(rows), ""]
    parts.append("Not in this language: " + (", ".join(missing) if missing else "none") + "\n")
    parts.extend(f"### {camel(b)}\n\n{secs.get(b, '')}\n\n**In Swift:** "
                 f"{swift_forms(model, b)}\n" for b in bases)
    return "\n".join(parts)


def page_text(model: Model) -> str:
    """Return the page with the generated block in place."""
    text = PAGE.read_text(encoding="utf-8")
    head, rest = text.split(START, 1)
    tail = rest.split(END, 1)[1]
    return head + START + "\n" + build_page_block(model) + "\n" + END + tail


def outputs(model: Model) -> dict[Path, str]:
    """Return each generated file with its text."""
    return {
        SRC / "Teos10.generated.swift": build_plain(model),
        SRC / "Measured.generated.swift": build_measured(model),
        SRC / "Propagate.generated.swift": build_propagate(model),
        TESTS / "ReplayDispatch.generated.swift": build_dispatch(model),
        PAGE: page_text(model),
    }


def main() -> int:
    """Write the files, or with --check compare them."""
    files = outputs(Model())
    check = "--check" in sys.argv
    bad = 0
    for path, text in files.items():
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if check:
            if old != text:
                print(f"gen_swift: {path.relative_to(ROOT)} differs from the generated text")
                bad = 1
        elif old != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
