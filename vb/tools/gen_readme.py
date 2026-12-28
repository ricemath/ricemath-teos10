"""Write vb/README.md from csharp/README.md: the function sections get a Visual Basic signature.

Run from the repository root: `python3 -I vb/tools/gen_readme.py` (write) or with `--check`
(exit 1 when vb/README.md differs). Standard library only.
"""
import re
import sys
from pathlib import Path

CS = Path("csharp/README.md")
VB = Path("vb/README.md")
TYPES = {"double": "Double", "float": "Single", "uint": "UInteger"}


def vb_type(t: str) -> str:
    """Return the Visual Basic text of a C# type."""
    t = re.sub(r"ReadOnlySpan<double>", "Double()", t)
    t = re.sub(r"ReadOnlySpan<float>", "Single()", t)
    t = re.sub(r"(\w+)<double>", r"\1(Of Double)", t)
    t = t.replace("double[]", "Double()")
    return TYPES.get(t, t)


def signature(m: re.Match) -> str:
    """Return the **In Visual Basic:** line for a **In C#:** line."""
    name, args, ret, rest = m.group(1), m.group(2), m.group(3), m.group(4)
    params = []
    for a in filter(None, [x.strip() for x in args.split(",")]):
        typ, pname = a.rsplit(" ", 1)
        params.append(f"{pname} As {vb_type(typ)}")
    rest = rest.replace("`float`", "`Single`")
    return (f"**In Visual Basic:** `Teos10.{name}({', '.join(params)}) As {vb_type(ret)}`. "
            f"{rest}")


def functions(cs: str) -> str:
    """Return the text of the Functions section with Visual Basic signatures."""
    body = re.split(r"^## Functions\s*$", cs, maxsplit=1, flags=re.MULTILINE)[1]
    body = re.split(r"^## Plain and uncertain calls side by side", body, flags=re.MULTILINE)[0]
    body, n = re.subn(r"^\*\*In C#:\*\* `Teos10\.(\w+)\((.*?)\)` returns `(.*?)`\. (.*)$",
                      signature, body, flags=re.MULTILINE)
    if n < 90:
        raise SystemExit(f"gen_readme: only {n} signatures changed")
    return "## Functions\n" + body.rstrip() + "\n"


def table(fx: str) -> str:
    """Return a table with one line for each function."""
    rows = ["| Method | Visual Basic signature |", "| --- | --- |"]
    for m in re.finditer(r"^### (\w+)\s*$.*?^\*\*In Visual Basic:\*\* `(.*?)`", fx,
                         re.MULTILINE | re.DOTALL):
        rows.append(f"| {m.group(1)} | `{m.group(2)}` |")
    return "\n".join(rows)


def build() -> str:
    """Return the new text of vb/README.md."""
    cs = CS.read_text(encoding="utf-8")
    old = VB.read_text(encoding="utf-8")
    head = old.split("\n\n")[0] + "\n\n" + old.split("\n\n")[1] + "\n\n"
    tail = "## Release notes" + old.split("## Release notes", 1)[1]
    found = re.search(r"^Not in this language:.*$", cs, re.MULTILINE)
    skip = found.group(0) if found else ""
    fx = functions(cs)
    example = Path("vb/example/Program.vb").read_text(encoding="utf-8")
    top = HEAD.replace("@SKIP@", skip).replace("@EXAMPLE@", example).replace("@TABLE@", table(fx))
    return head + top + "\n" + fx + "\n" + tail.replace("No release yet.", TAIL_NOTES)


HEAD = (Path(__file__).resolve().parent / "readme_head.md").read_text(encoding="utf-8")
TAIL_NOTES = (Path(__file__).resolve().parent / "readme_notes.md").read_text(encoding="utf-8").strip()


def run_page(check: bool) -> int:
    """Write vb/README.md, or with check=True compare it; return the exit code."""
    text = build()
    if check:
        same = VB.read_text(encoding="utf-8") == text
        return 0 if same else 1
    VB.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(run_page("--check" in sys.argv))
