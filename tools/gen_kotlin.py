"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

Run from anywhere: `python3 -I tools/gen_kotlin.py` writes the files.
`python3 -I tools/gen_kotlin.py --check` writes nothing and fails when a file differs.

Inputs: the Java sources in java/src/main/java/com/ricemath/teos10/, the C headers in
capi/include/ and the page java/README.md (for the units). Standard library only.
"""

import importlib
import re
import sys
from itertools import starmap
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

camel = importlib.import_module("gen_java_measured").camel

ROOT = Path(__file__).resolve().parent.parent
JAVA_DIR = ROOT / "java/src/main/java/com/ricemath/teos10"
HEADERS = [
    "ricemath_teos10.h",
    "ricemath_teos10_bulk.h",
    "ricemath_teos10_measured.h",
    "ricemath_teos10_propagate.h",
    "ricemath_teos10_uncertain.h",
]
OUT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/teos10/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
JAVA_PAGE = ROOT / "java/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
BANNER = (
    "// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.\n"
    "// Change the generator or the Java sources, then run the generator again.\n"
)
PACKAGE = "package com.ricemath.teos10.kotlin\n"
KEYWORDS = {
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw", "true",
    "try", "typealias", "typeof", "val", "var", "when", "while",
}
SCALARS = {"double": "Double", "float": "Float", "int": "Int", "String": "String",
           "double[]": "DoubleArray", "float[]": "FloatArray", "Measured": "Measured"}
RECORD_NAMES = {
    "Pair": "DoublePair", "PairF32": "FloatPair", "Triple": "DoubleTriple",
    "TripleF32": "FloatTriple", "Profile": "Profile", "ProfileF32": "FloatProfile",
    "TurnerProfile": "TurnerProfile", "TurnerProfileF32": "FloatTurnerProfile",
}
DEFAULTS = {"pRef": "0.0", "saturationFraction": "1.0", "deltaSa": "0.0"}
FORM_SUFFIXES = ["_propagate_f32", "_propagate", "_f32_u", "_u", "_f32"]
BULK_COVERED = {
    "rm_teos10_bulk_function_id", "rm_teos10_bulk_input_count", "rm_teos10_bulk_call",
    "rm_teos10_bulk_call_stats", "rm_teos10_bulk_stats_size", "rm_teos10_bulk_stats_merge",
}
SIG = re.compile(
    r"(?P<doc>/\*\*(?:(?!\*/).)*\*/)\s*public static (?P<ret>[\w\[\]]+) (?P<name>\w+)"
    r"\((?P<args>[^)]*)\) \{",
    re.DOTALL,
)
RECORD = re.compile(r"public record (\w+)\(([^)]*)\)")


def split_form(c_name: str) -> tuple[str, str]:
    """Return the base name and the form suffix of a C function name."""
    base = c_name.removeprefix("rm_teos10_")
    for suffix in FORM_SUFFIXES:
        if base.endswith(suffix):
            return base[: -len(suffix)], suffix
    return base, ""


def c_names() -> list[str]:
    """Return the sorted function names of the C headers."""
    names: set[str] = set()
    for header in HEADERS:
        for line in (ROOT / "capi/include" / header).read_text(encoding="utf-8").splitlines():
            if line.lstrip().startswith(("*", "/*", "//", "#")):
                continue
            names.update(re.findall(r"\b(rm_teos10_[a-z0-9_]+)\(", line))
    return sorted(names)


def clean_doc(text: str) -> str:
    """Turn Java doc markup into Kotlin doc markup."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link #?([^}]*)\}", r"[\1]", text)
    return re.sub(r"\s+", " ", text).strip()


def parse_doc(doc: str) -> tuple[str, list[tuple[str, str]], str]:
    """Return the summary, the (name, text) of each @param and the @return text."""
    body = "\n".join(re.sub(r"^\s*(/\*\*|\*/|\*)\s?", "", ln) for ln in doc.splitlines())
    head, *tags = re.split(r"\n\s*@", "\n" + body)
    params: list[tuple[str, str]] = []
    ret = ""
    for tag in tags:
        word, _, rest = tag.partition(" ")
        if word == "param":
            name, _, text = rest.partition(" ")
            params.append((name, clean_doc(text)))
        elif word == "return":
            ret = clean_doc(rest)
    return clean_doc(head), params, ret


def parse_java() -> tuple[list[dict], dict[str, list[tuple[str, ...]]]]:
    """Return the public static methods of Teos10 and its records."""
    text = (JAVA_DIR / "Teos10.java").read_text(encoding="utf-8")
    records = {
        m.group(1): [tuple(p.split()) for p in m.group(2).split(",")]
        for m in RECORD.finditer(text)
    }
    methods = []
    for m in SIG.finditer(text):
        params = [tuple(a.split()) for a in m.group("args").split(",") if a.strip()]
        summary, tags, ret = parse_doc(m.group("doc"))
        methods.append({"ret": m.group("ret"), "name": m.group("name"), "params": params,
                        "summary": summary, "tags": dict(tags), "return": ret})
    return methods, records


def kt_type(java_type: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java_type == "Result":
        return "Uncertain"
    if java_type == "Result[]":
        return "List<Uncertain>"
    return SCALARS.get(java_type) or RECORD_NAMES[java_type]


def kt_name(name: str) -> str:
    """Return a parameter name that Kotlin accepts."""
    return f"`{name}`" if name in KEYWORDS else name


def default_of(java_type: str, name: str) -> str:
    """Return the text of a default argument, or an empty string."""
    value = DEFAULTS.get(name)
    if value is None:
        return ""
    if java_type == "float":
        return f" = {value}f"
    if java_type == "Measured":
        return f" = Measured({value})"
    return f" = {value}"


def form_of(method: dict) -> str:
    """Return the C name suffix of a Java method."""
    types = [t for t, _ in method["params"]]
    if "Measured" in types:
        return "_u"
    if "float" in types or "float[]" in types:
        return "_f32"
    return ""


def claims(method: dict, names: set[str]) -> list[str]:
    """Return the C function names that a Java method calls."""
    out = []
    for name in sorted(names):
        base, suffix = split_form(name)
        if camel(base) == method["name"] and suffix == form_of(method):
            out.append(name)
    return out


def arg_expr(java_type: str, name: str) -> str:
    """Return the call argument for a Java parameter."""
    return f"{kt_name(name)}.toJava()" if java_type == "Measured" else kt_name(name)


def ret_expr(call: str, ret: str) -> str:
    """Return the Kotlin expression that converts a Java result."""
    if ret == "Result[]":
        return f"{call}.map {{ it.toKotlin() }}"
    if ret in {"double", "float", "String", "double[]", "float[]"}:
        return call
    return f"{call}.toKotlin()"


def kdoc(method: dict, covered: list[str]) -> list[str]:
    """Return the KDoc lines of one wrapper function."""
    summary = method["summary"].replace("f32 form of Calls", "Float form. Calls")
    lines = ["    /**", f"     * {summary}"]
    if covered:
        names = ", ".join(f"`{c}`" for c in covered)
        lines += ["     *", f"     * C library function: {names}."]
    lines.append("     *")
    for _, name in method["params"]:
        text = method["tags"].get(name, "input")
        lines.append(f"     * @param {name} {text}")
    if method["return"]:
        lines.append(f"     * @return {method['return']}")
    lines.extend(("     * @throws Teos10Exception when the library rejects the input", "     */"))
    return lines


def wrapper(method: dict, names: set[str]) -> list[str]:
    """Return the Kotlin lines of one wrapper function."""
    covered = claims(method, names)
    params = ", ".join(
        f"{kt_name(n)}: {kt_type(t)}{default_of(t, n)}" for t, n in method["params"])
    args = ", ".join(starmap(arg_expr, method["params"]))
    call = f"JavaTeos10.{method['name']}({args})"
    body = ret_expr(call, method["ret"])
    return [*kdoc(method, covered), "    @JvmStatic",
            f"    fun {method['name']}({params}): {kt_type(method['ret'])} =",
            f"        {body}", ""]


def teos10_file(methods: list[dict], names: set[str]) -> str:
    """Return the text of Teos10.kt."""
    lines = [BANNER, PACKAGE, "import com.ricemath.teos10.Propagate as JavaPropagate",
             "import com.ricemath.teos10.Teos10 as JavaTeos10", "",
             "/**", " * The functions of the library with named and default arguments.", " *",
             " * Each function takes `Double`, `Float` or `Measured` values.",
             " * A `Measured` call gives an [Uncertain] result.",
             " * A call that fails throws [Teos10Exception].", " */",
             "object Teos10 {", "    /**", "     * Returns the version of the C library.", "     *",
             "     * C library function: `rm_teos10_version`.", "     *",
             "     * @return the version text", "     */", "    @JvmStatic",
             "    fun version(): String = JavaTeos10.version()", ""]
    for method in methods:
        if method["name"] != "version":
            lines += wrapper(method, names)
    lines += [
        "    /**", "     * Propagates the standard deviations of a seawater density calculation.",
        "     *", "     * C library function: `rm_teos10_rho_t_propagate`.", "     *",
        "     * @param value the values of the inputs",
        "     * @param stdDev the standard deviations",
        "     * @param corr the correlation matrix of the inputs",
        "     * @return the result with its standard deviation",
        "     * @throws Teos10Exception when the library rejects the input", "     */",
        "    @JvmStatic",
        ("    fun rhoTPropagate(value: DoubleArray, stdDev: DoubleArray, "
         "corr: Array<DoubleArray>): Uncertain ="),
        "        JavaPropagate.rhoTPropagate(value, stdDev, corr).toKotlin()", "}", ""]
    return "\n".join(lines)


def types_file(records: dict[str, list[tuple[str, ...]]]) -> str:
    """Return the text of Types.kt."""
    lines = [BANNER, PACKAGE, "import com.ricemath.teos10.Measured as JavaMeasured",
             "import com.ricemath.teos10.Result as JavaResult",
             "import com.ricemath.teos10.Teos10 as JavaTeos10", "",
             "/** The error of a call that fails. Read `kind()`, `field()` and `reason()`. */",
             "typealias Teos10Exception = com.ricemath.teos10.Teos10Exception", "",
             "/** The kind of an error. */",
             "typealias ErrorKind = com.ricemath.teos10.ErrorKind", "",
             "/** The statistics of a bulk call. */",
             "typealias BulkStatistics = com.ricemath.teos10.BulkStatistics", "",
             "/** The options of the statistics of a bulk call. */",
             "typealias BulkOptions = com.ricemath.teos10.BulkOptions", "",
             "/**", " * A measured number: a value and its standard deviation.", " *",
             " * @property value the value",
             " * @property stdDev the standard deviation, 0 or more",
             " */", "data class Measured(val value: Double, val stdDev: Double = 0.0) {",
             "    internal fun toJava(): JavaMeasured = JavaMeasured(value, stdDev)", "}", "",
             "/**", " * A result with a standard deviation.", " *",
             " * @property value the value", " * @property stdDev the standard deviation",
             " * @property gradient the derivative of the value with respect to each input",
             " * @property warnings the notes of the library, for example a value near a limit",
             " * @property available false when the library cannot give the output",
             " * @property reason the reason when `available` is false", " */",
             "data class Uncertain(", "    val value: Double,", "    val stdDev: Double,",
             "    val gradient: DoubleArray,", "    val warnings: List<String>,",
             "    val available: Boolean,", "    val reason: String,", ")", "",
             "internal fun JavaResult.toKotlin(): Uncertain =",
             "    if (isAvailable) {",
             "        Uncertain(value(), stdDev(), gradient(), warnings(), true, reason())",
             "    } else {",
             "        Uncertain(Double.NaN, Double.NaN, DoubleArray(0), warnings(), false,",
             "            reason())",
             "    }", ""]
    for java_name, fields in records.items():
        if java_name not in RECORD_NAMES:
            continue
        kt = RECORD_NAMES[java_name]
        props = ", ".join(f"val {n}: {kt_type(t)}" for t, n in fields)
        lines += ["/**", f" * The result of a function with {len(fields)} outputs.", " */",
                  f"data class {kt}({props})", "",
                  f"internal fun JavaTeos10.{java_name}.toKotlin(): {kt} =",
                  f"    {kt}({', '.join(f'{n}()' for _, n in fields)})", ""]
    return "\n".join(lines)


def bulk_file() -> str:
    """Return the text of Bulk.kt."""
    lines = [
        BANNER, PACKAGE, "import com.ricemath.teos10.Bulk as JavaBulk", "",
        "/** Bulk calls: one call of the C library for a whole column of rows. */",
        "object Bulk {",
        "    /** Status of a row that is good. */", "    const val STATUS_OK: Int = 0", "",
        "    /**", "     * Runs the plain function `name` for every row.", "     *",
        "     * C library functions: `rm_teos10_bulk_function_id`, `rm_teos10_bulk_input_count`,",
        "     * `rm_teos10_bulk_call`.", "     *",
        "     * @param name the name of the plain function, in snake case",
        "     * @param inputs one column for each input of the function",
        "     * @param out the result column; its length is the number of rows",
        "     * @param status the status code of each row; same length as `out`",
        "     * @throws IllegalArgumentException when the name is unknown",
        "     *     or the columns do not fit",
        "     */", "    @JvmStatic",
        ("    fun call(name: String, inputs: Array<DoubleArray>, out: DoubleArray, "
         "status: IntArray) {"),
        "        JavaBulk.call(name, inputs, out, status)", "    }", "",
        "    /**",
        "     * Runs the function for every row and returns the statistics of the C library.",
        "     *",
        "     * C library functions: `rm_teos10_bulk_stats_size`,",
        "     * `rm_teos10_bulk_call_stats`,",
        "     * `rm_teos10_bulk_stats_merge`.", "     *",
        "     * @param name the name of the plain function, in snake case",
        "     * @param inputs one column for each input of the function",
        "     * @param out the result column; its length is the number of rows",
        "     * @param status the status code of each row; same length as `out`",
        "     * @param options the statistics to calculate; the summary only by default",
        "     * @return the statistics of the rows of this call",
        "     * @throws IllegalArgumentException when the name is unknown,",
        "     *     the columns do not fit or the options are bad",
        "     */", "    @JvmStatic", "    fun callWithStats(",
        "        name: String,", "        inputs: Array<DoubleArray>,", "        out: DoubleArray,",
        "        status: IntArray,", "        options: BulkOptions = BulkOptions.NONE,",
        "    ): BulkStatistics =",
        "        JavaBulk.callWithStats(name, inputs, out, status, options)",
        "}", ""]
    return "\n".join(lines)


def tsv_text(names: list[str], covered: set[str]) -> str:
    """Return the text of kotlin/not-in-this-package.tsv."""
    rows = []
    for name in names:
        if name in covered or name in BULK_COVERED:
            continue
        _, suffix = split_form(name)
        plain = name.removesuffix("_ratio").removesuffix("_i64")
        if plain != name and plain in names:
            reason = "the forms of this language come with its own task"
        elif suffix in {"_propagate", "_propagate_f32"}:
            reason = "the Java package has no method for the propagate call; use the Measured form"
        elif suffix == "_f32_u":
            reason = "the Java package has no float form of the Measured call; use the double form"
        else:
            reason = "the Java package has no method for this C function"
        rows.append(f"{name}\t{reason}")
    return "\n".join(rows) + "\n"


def java_units() -> dict[str, tuple[dict[str, str], str]]:
    """Read the inputs and the result of each function from java/README.md."""
    text = JAVA_PAGE.read_text(encoding="utf-8").split("\n## Functions\n", 1)[1]
    out: dict[str, tuple[dict[str, str], str]] = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        name = part.split("\n", 1)[0].strip()
        inputs = dict(re.findall(r"^- `(\w+)`: (.*)$", part, re.MULTILINE))
        result = re.search(r"^\*\*Result:\*\* (.*)$", part, re.MULTILINE)
        out[name] = (inputs, result.group(1) if result else "")
    return out


def unit_of(text: str) -> str:
    """Return the unit that a description names."""
    sentence = text.split(". ", 1)[0].rstrip(".")
    found = re.search(r"\bin ([^.(,]+?)(?: \(|$|,)", sentence)
    if found:
        return found.group(1).strip()
    if "no unit" in text.lower():
        return "no unit"
    return sentence


def result_text(text: str) -> str:
    """Return the result cell of the table."""
    if text.startswith("the value that the function name says"):
        return "the value of the function; the unit follows the inputs"
    return text.rstrip(".")


def table(methods: list[dict]) -> str:
    """Return the function table of the page."""
    units = java_units()
    rows = ["| Function | Inputs (unit) | Result (unit) | Forms |", "| --- | --- | --- | --- |"]
    by_name: dict[str, list[dict]] = {}
    for method in methods:
        by_name.setdefault(method["name"], []).append(method)
    for name, group in sorted(by_name.items()):
        inputs, result = units.get(name, ({}, ""))
        first = group[0]
        cells = ", ".join(
            f"`{n}` ({unit_of(inputs[n]) if n in inputs else 'integer order'}"
            f"{', default ' + DEFAULTS[n] if n in DEFAULTS else ''})"
            for t, n in first["params"] if t != "Measured") or "none"
        forms = ", ".join(sorted({"`Measured`" if "Measured" in str(m["params"])
                                  else "`Float`" if "float" in str(m["params"])
                                  else "`Double`" for m in group}))
        rows.append(f"| `{name}` | {cells} | {result_text(result) or 'see the KDoc'} | {forms} |")
    rows += [
        ("| `rhoTPropagate` | `value`, `stdDev`, `corr` (the inputs and their correlation) "
         "| density (kg/m^3) with its standard deviation | `Measured` |"),
        ("| `Bulk.call` | `name`, `inputs` (columns), `out`, `status` "
         "| one result for each row (unit of the function) | `Double` |"),
        ("| `Bulk.callWithStats` | `name`, `inputs`, `out`, `status`, `options` "
         "| the results and the statistics of the rows | `Double` |"),
    ]
    return "\n".join(rows)


def plain_words() -> dict[str, str]:
    """Return the In plain words paragraph of each function in docs/pages/functions.md."""
    lines = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8").split("\n")
    out: dict[str, str] = {}
    current = ""
    for i, line in enumerate(lines):
        head = re.match(r"### `?(\w+)`?\s*$", line)
        if head:
            current = head.group(1).replace("_", "").lower()
        elif current and current not in out and line.startswith("**In plain words:**"):
            para = [line]
            for nxt in lines[i + 1:]:
                if not nxt.strip():
                    break
                para.append(nxt)
            out[current] = "\n".join(para)
    return out


def sections(methods: list[dict]) -> str:
    """Return one short section for each function."""
    words = plain_words()
    done: set[str] = set()
    parts = []
    for method in methods:
        name = method["name"]
        if name in done:
            continue
        done.add(name)
        params = ", ".join(f"{kt_name(n)}: {kt_type(t)}" for t, n in method["params"])
        part = f"### {name}\n\n`fun {name}({params}): {kt_type(method['ret'])}`\n"
        paragraph = words.get(name.lower())
        if paragraph:
            part += f"\n{paragraph}\n"
        parts.append(part)
    return "\n".join(sorted(parts))


def page_text(methods: list[dict]) -> str:
    """Return the page with a new function table."""
    text = PAGE.read_text(encoding="utf-8")
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n\n{table(methods)}\n\n{sections(methods)}\n{END}{tail}"


def build() -> dict[Path, str]:
    """Return the text of each generated file."""
    methods, records = parse_java()
    names = set(c_names())
    covered = {c for m in methods for c in claims(m, names)} | {"rm_teos10_rho_t_propagate"}
    files = {
        OUT_DIR / "Teos10.kt": teos10_file(methods, names),
        OUT_DIR / "Types.kt": types_file(records),
        OUT_DIR / "Bulk.kt": bulk_file(),
        TSV: tsv_text(sorted(names), covered),
    }
    if BEGIN in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = page_text(methods)
    return files


def main(argv: list[str]) -> int:
    """Write the files, or check them with --check."""
    check = "--check" in argv
    status = 0
    for path, text in build().items():
        current = path.read_text(encoding="utf-8") if path.exists() else None
        if current == text:
            continue
        if check:
            message = f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py"
            sys.stderr.write(message + "\n")
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
