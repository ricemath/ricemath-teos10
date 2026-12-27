"""Write csharp/README.md from csharp/tools/readme_*.md and docs/pages/functions.md.

Run from the repository root: `python3 -I csharp/tools/gen_readme.py`.
"""
import importlib
import re
import sys
from pathlib import Path

sys.path.insert(0, "csharp/tools")
sys.path.insert(0, "tools")
cp = importlib.import_module("check_pages")
g = importlib.import_module("gen_bindings")

RET = {1: "double", 2: "Pair<double>", 3: "Triple<double>"}


def sections() -> dict[str, str]:
    """Map each function name of docs/pages/functions.md to its section text."""
    text = Path("docs/pages/functions.md").read_text(encoding="utf-8")
    out: dict[str, str] = {}
    pattern = r"^### `?(\w+)`?\s*\n(.*?)(?=^#{2,3} |\Z)"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        body = re.split(r"^\*\*Method:\*\*.*$", m.group(2), flags=re.MULTILINE)[0]
        out[m.group(1)] = body.strip()
    return out


def ret_type(f: dict) -> str:
    """Return the C# result type text of a function."""
    if f["short"] in g.PROFILES:
        return g.PROFILES[f["short"]][0] + "<double>"
    if f["short"].endswith("trapz"):
        return "double[]"
    return RET[f["count"]]


def params(f: dict) -> str:
    """Return the C# parameter list of the double form."""
    ps = []
    for ctype, ptr, name in f["args"]:
        if ctype in ("rm_teos10_error_detail", "size_t"):
            continue
        if ptr:
            if name in ("sa", "ct", "p"):
                ps.append(f"ReadOnlySpan<double> {g.camel(name)}")
        elif ctype == "uint32_t":
            ps.append(f"uint {g.camel(name)}")
        else:
            ps.append(f"double {g.camel(name)}")
    return ", ".join(ps)


def fallback(f: dict) -> str:
    """Return a short section for a function that functions.md does not describe."""
    ins = "\n".join(f"- `{g.camel(n)}`: input of the function, in the units of the other functions."
                    for c, ptr, n in f["args"]
                    if not ptr and c not in ("rm_teos10_error_detail", "size_t"))
    return (f"**Inputs:**\n\n{ins}\n\n**Result:** the value that the function name says.\n\n"
            "**It fails when:** an input is outside the domain of the function "
            "or the result has no value; "            "the method throws `Teos10Exception`.")


def main() -> None:
    """Write the page."""
    funcs = g.parse()
    secs = sections()
    mine = {cp.norm(f["short"]) for f in funcs}
    missing = [n for n in cp.public_functions(Path()) if cp.norm(n) not in mine]
    head = Path("csharp/tools/readme_head.md").read_text(encoding="utf-8")
    head = head.replace("@LANGUAGES@", cp.LANGUAGES).replace("@MISSING@", ", ".join(missing))
    parts = [head]
    for f in funcs:
        body = secs.get(f["short"])
        if body is None:
            body = fallback(f)
        name = g.pascal(f["short"])
        parts.append(f"### {name}\n\n{body}\n\n"
                     f"**In C#:** `Teos10.{name}({params(f)})` returns `{ret_type(f)}`. "
                     "The overload with `float` takes and returns `float`.\n")
    tail = Path("csharp/tools/readme_tail.md").read_text(encoding="utf-8")
    tail = tail.replace("@MISSING@", ", ".join(missing)).replace("@FOOTER@", cp.FOOTER)
    Path("csharp/README.md").write_text("\n".join(parts) + "\n" + tail, encoding="utf-8")


main()
