"""One-off helper: build docs/c-api.md. Example outputs come from running the programs."""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
sys.path.insert(0, str(ROOT / "tools"))
import check_pages as cp  # noqa: E402

OLD = subprocess.run(["git", "-C", str(ROOT), "show", "d4cade77:docs/c-api.md"], check=True,
                     capture_output=True, text=True).stdout
OLD_EXPECTED = OLD.split("<!-- expected output of capi/examples/example.c -->\n```text\n")[1].split("```")[0]
FM = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
HDR = (ROOT / "capi/include/ricemath_teos10.h").read_text(encoding="utf-8")
B = cp.B
SCRATCH = ROOT / "target/pagegen"
SCRATCH.mkdir(parents=True, exist_ok=True)

DECL = {}
for m in re.finditer(r"int32_t rm_teos10_(\w+)\(([^)]*)\);", HDR):
    ps = []
    for part in m.group(2).split(","):
        part = part.strip()
        mm = re.match(r"(.*?)(\w+)$", part)
        ps.append((mm.group(1).strip().replace(" *", " *"), mm.group(2)))
    DECL[m.group(1)] = (m.group(0), ps)

VAL = {"sp": "35", "sr": "35.16504", "sa": "35", "delta_sa": "0", "t": "10", "pt": "10",
       "ct": "10", "p": "1000", "p_ref": "0", "ns": "0", "nt": "0", "np": "1"}
ICE = {"t": "-5", "p": "100", "nt": "0", "np": "1"}
NSQ = {"sa1": "35", "ct1": "10", "p1": "0", "sa2": "35", "ct2": "5", "p2": "1000",
       "grav": "9.81"}


def sections() -> list[dict]:
    out = []
    parts = re.split(r"^### (\w+)\s*$", FM, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        name, body = parts[i], parts[i + 1].split("\n## ")[0]
        d = {"name": name}
        m = re.search(r"^\*\*In plain words:\*\*.*?(?=\n\n)", body, re.S | re.M)
        d["plain"] = m.group(0)
        ins = re.search(r"\*\*Inputs:\*\*\n\n((?:- .*\n?)+)", body)
        d["inputs"] = ins.group(1).strip().split("\n") if ins else []
        d["result"] = re.search(r"^\*\*Result:\*\* (.*)$", body, re.M).group(1)
        f = re.search(r"^\*\*It fails when:\*\* (.*)$", body, re.M)
        d["fails"] = f.group(1) if f else ""
        d["method"] = re.search(r"^\*\*Method:\*\* (.*)$", body, re.M).group(1)
        out.append(d)
    return out


def run_c(code: str, tag: str) -> str:
    src = SCRATCH / (tag + ".c")
    src.write_text(code, encoding="utf-8")
    exe = SCRATCH / tag
    subprocess.run(["cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I",
                    str(ROOT / "capi/include"), str(src),
                    str(ROOT / "target/release/libricemath_teos10_capi.a"),
                    "-ldl", "-lpthread", "-lm", "-o", str(exe)], check=True)
    return subprocess.run([str(exe)], check=True, capture_output=True, text=True).stdout


WRAP = '#include "ricemath_teos10.h"\n#include <stdio.h>\nint main(void)\n{\n%s    return 0;\n}\n'


def snippet(name: str) -> str:
    if name == "n_squared_profile":
        return ("double sa[3] = {35, 35, 35};\ndouble ct[3] = {10, 8, 5};\n"
                "double p[3] = {0, 500, 1000};\ndouble n2[2];\ndouble p_mid[2];\n"
                "int32_t code = rm_teos10_n_squared_profile(sa, ct, p, 3, 9.81, n2, p_mid, NULL);\n"
                "if (code == 0) {\n    printf(\"%.15g %.15g\\n\", n2[0], n2[1]);\n"
                "    printf(\"%.15g %.15g\\n\", p_mid[0], p_mid[1]);\n}\n")
    vals = dict(VAL)
    if name.endswith("_ice"):
        vals.update(ICE)
    vals.update(NSQ if name == "n_squared" else {})
    args = []
    for _, pn in DECL[name][1]:
        args.append("&out" if pn == "out" else "NULL" if pn == "detail" else vals[pn])
    return (f"double out;\nint32_t code = rm_teos10_{name}({', '.join(args)});\n"
            "if (code == 0) {\n    printf(\"%.15g\\n\", out);\n}\n")


def indent(s: str, n: int = 4) -> str:
    return "".join(" " * n + ln if ln.strip() else ln for ln in s.splitlines(True))


def unit_of(text: str) -> str:
    if "no unit" in text or "no unit" in text.lower():
        return "none"
    m = re.search(r" in ([^.,;(]+?)(?: \(|[.,;]|$)", text)
    return m.group(1).strip() if m else "-"


def bullet_map(lines: list[str]) -> dict:
    out = {}
    for ln in lines:
        head, _, text = ln[2:].partition(": ")
        for n in re.findall(r"`(\w+)`", head):
            out[n] = text
    return out


def inputs_table(name: str, bullets: dict) -> str:
    rows = ["| Name | C type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for ct, pn in DECL[name][1]:
        ct = ct.strip()
        if pn == "out":
            rows.append(f"| `out` | `{ct}` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |")
        elif pn == "detail":
            rows.append(f"| `detail` | `{ct}` | none | Place for the error detail. | May be NULL |")
        elif pn in bullets:
            text = bullets[pn]
            sents = re.split(r"(?<=\.) ", text)
            if len(sents) >= 2:
                lim, mean = sents[-1].rstrip("."), " ".join(sents[:-1])
            elif ";" in text:
                mean, lim = text.rsplit(";", 1)
                lim = lim.strip().rstrip(".")
            else:
                mean, lim = text, "see meaning"
            rows.append(f"| `{pn}` | `{ct}` | {unit_of(text)} | {mean.strip()} | {lim.strip()} |")
        else:
            rows.append(f"| `{pn}` | `{ct}` | none | Number of values in each array. | At least 2 |")
    return "\n".join(rows)


def function_section(d: dict) -> str:
    name = d["name"]
    decl32 = DECL[name + "_f32"][0]
    code = snippet(name)
    outp = run_c(WRAP % indent(code), "f_" + name)
    fails = d["fails"].strip()
    s = [f"### `{name}`\n", f"- {d['plain']}",
         f"- **Call:**\n\n  ```c\n  {DECL[name][0]}\n  ```\n",
         f"  The single precision twin uses `float` for every number:\n\n  ```c\n  {decl32}\n  ```\n",
         "- **Inputs:**\n", inputs_table(name, bullet_map(d["inputs"])) + "\n",
         f"- **Result:** {d['result']} The call returns a status code: 0 is success. "
         + ("The pairs that were done stay written. The arrays `n2` and `p_mid` hold `n - 1` values each.\n"
            if name == "n_squared_profile" else
            "The result goes to `*out`. When the call fails, `*out` stays as it was.\n")]
    if name == "n_squared_profile":
        s[5] = s[5].split("| `sa` |")[0] + (
            "| `sa` | `const double *` | g/kg | Absolute Salinity of each point. | `n` finite numbers, more than 0 |\n"
            "| `ct` | `const double *` | degrees C | Conservative Temperature of each point. | `n` finite numbers |\n"
            "| `p` | `const double *` | dbar | Sea pressure of each point. | `n` numbers in increasing order, the first 0 or more |\n"
            "| `n` | `size_t` | none | Number of points. | At least 2 |\n"
            "| `grav` | `double` | m/s^2 | Gravity. | A finite number, more than 0 |\n"
            "| `n2` | `double *` | 1/s^2 | Output: the stability of each pair of points. | Room for `n - 1` values; not NULL |\n"
            "| `p_mid` | `double *` | dbar | Output: the middle pressure of each pair. | Room for `n - 1` values; not NULL |\n"
            "| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |\n")
    if fails:
        s.append(f"- **Errors:** The call fails when {fails.rstrip('.')}. The code is "
                 "`invalid_input` (1) for a wrong input and `no_value` (2) when the result is "
                 "not a finite number. Correct the input that breaks a limit in the table. "
                 "If `out` is NULL, the code is `null_pointer` (4).\n"
                 if name != "n_squared_profile" else
                 f"- **Errors:** The call fails when {fails.rstrip('.')}. The code is "
                 "`invalid_input` (1) with the kind alone: the detail names the field of the "
                 "pair (`sa1`, `ct1`, `p1`, `sa2`, `ct2`, `p2` or `grav`). Correct the lists or "
                 "`grav`. If `sa`, `ct`, `p`, `n2` or `p_mid` is NULL, the code is "
                 "`null_pointer` (4), even when `n` is less than 2.\n")
    else:
        s.append("- **Errors:** The call returns `invalid_input` (1) when an input breaks a limit "
                 "in the table. Correct that input. If a pointer that must not be NULL is NULL, "
                 "the code is `null_pointer` (4).\n")
    s.append(f"- **Example:** The call, then the text that it prints:\n\n  ```c\n{indent(code, 2)}  ```\n\n"
             f"  ```text\n{indent(outp, 2)}  ```\n")
    s.append(f"- **Method:** {d['method']}\n")
    return "\n".join(s)


QUICK1 = '''#include "ricemath_teos10.h"
#include <stdio.h>

int main(void)
{
    double sa = 0;
    double rho = 0;
    int32_t code = rm_teos10_sa_from_sp(35, 0, &sa, NULL);
    if (code != 0) {
        return 1;
    }
    code = rm_teos10_rho_t(sa, 10, 1000, &rho, NULL);
    if (code != 0) {
        return 1;
    }
    printf("sa = %.15g g/kg\\n", sa);
    printf("rho = %.15g kg/m^3\\n", rho);
    return 0;
}
'''
QUICK2 = '''#include "ricemath_teos10.h"
#include <stdio.h>

int main(void)
{
    double rho = 0;
    rm_teos10_error_detail detail;
    int32_t code = rm_teos10_rho_t(-1, 10, 1000, &rho, &detail);
    if (code != 0) {
        printf("code = %d\\n", (int)code);
        printf("kind = %d (%s)\\n", (int)rm_teos10_error_kind(code),
               rm_teos10_error_kind_name(code));
        printf("argument position = %d\\n", (int)(code / 256 - 1));
        printf("field = %s\\n", detail.field);
        printf("reason = %s\\n", detail.reason);
    }
    return 0;
}
'''


def accuracy() -> str:
    rep = json.loads((ROOT / "docs/validation-report.json").read_text(encoding="utf-8"))
    best = {}
    for fn, v in rep.items():
        for k in ("f64", "f32"):
            if isinstance(v, dict) and k in v and "max_error" in v[k]:
                if v[k]["max_error"] > best.get(k, (0, ""))[0]:
                    best[k] = (v[k]["max_error"], fn)
    return (f"- The C functions give the same bits as the Rust functions.\n"
            f"- The Rust functions were compared with high-precision values of the TEOS-10 Gibbs function and with the `gsw` Python package.\n"
            f"- The [validation report]({B}docs/validation-report.json) lists {len(rep)} functions. It gives the largest error of each one in units of `eps × scale`. `eps` is the smallest relative step of the number type. `scale` is the size of the reference value.\n"
            f"- The largest error in the report is {best['f64'][0]} for `f64` (function `{best['f64'][1]}`) and {best['f32'][0]} for `f32` (function `{best['f32'][1]}`).\n")


def main() -> None:
    secs = sections()
    desc = FM.split("## In plain words\n\n")[1].split("\n## ")[0].strip()
    q1 = run_c(QUICK1, "q1")
    q2 = run_c(QUICK2, "q2")
    index = ["| Function | C name | Result |", "|---|---|---|"]
    for d in secs:
        index.append(f"| [`{d['name']}`](#{d['name']}) | `rm_teos10_{d['name']}` | {d['result'].split('.')[0]} |")
    funcs = "\n".join(function_section(d) for d in secs)
    old_tables = OLD.split("## Names, arguments and units\n\n")[1].split("## Profiles and pointer rules")[0]
    old_tables = old_tables.split("The table lists", 1)[1]
    old_tables = "The table lists" + old_tables
    extra = OLD.split("## Additional CT, freezing and stability calls\n\n")[1].strip()
    prof = OLD.split("## Profiles and pointer rules\n\n")[1].split("## Status codes")[0].strip()
    status = OLD.split("## Status codes\n\n")[1].split("## Caller-owned error details")[0].strip()
    detail = OLD.split("## Caller-owned error details\n\n")[1].split("## Example")[0].strip()
    detail = detail.split("With `std`, the boundary")[0].strip()
    panic = "With `std`," + OLD.split("With `std`,")[1].split("## Example")[0].strip()
    page = f"""# ricemath-teos10, for C

{cp.LANGUAGES}

{desc}

The C library gives the functions of the Rust crate `ricemath-teos10` to C programs. It has a header file and a library. The header also works in C++.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout of the repository.

- You need a C99 compiler (`cc`) and Rust 1.85 or newer with `cargo`.
- Linux is the tested platform. The library has no state and no other dependency.
- For a microcontroller, you can build it without the Rust standard library (see Technical notes).

Build the static library and the shared library from the repository root:

```sh
cargo build --release -p ricemath-teos10-capi
```

Compile a program with the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_teos10_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The include line is:

```c
#include "ricemath_teos10.h"
```

The header is [`capi/include/ricemath_teos10.h`]({B}capi/include/ricemath_teos10.h). It is C99. It also works in C++.

## Quick start

This program turns Practical Salinity 35 into Absolute Salinity. Then it finds the density of the water at 10 °C and 1000 dbar. The text block after the program is its output.

```c
{QUICK1}```

```text
{q1}```

This program gives a wrong salinity (-1). It shows how to read the error. The text block after the program is its output.

```c
{QUICK2}```

```text
{q2}```

The file [`capi/examples/example.c`]({B}capi/examples/example.c) calls more functions. Its output is:

<!-- expected output of capi/examples/example.c -->
```text
{OLD_EXPECTED}```

## Functions

Each function has two forms. The name `rm_teos10_<function>` computes in `double`. The name `rm_teos10_<function>_f32` computes in `float`, also for the result.

**Pointer rules**

- Each result pointer (`out`) must not be NULL.
- The `detail` pointer may be NULL.
- A pointer that is not NULL must have the right alignment, size and lifetime. The library cannot check this.
- Output memory must not overlap another argument.
- A result is written only when the call succeeds. After a failure the result memory stays as it was.
- The library keeps no pointer after the call returns. The library has no state. You can call it from many threads at once with separate outputs.

The index lists the functions that have their own section.

{chr(10).join(index)}

{funcs}
**More functions in the header**

{old_tables.strip()}

{prof}

{extra}

## Errors

{status}

{detail}

## Number types

- `rm_teos10_<function>` uses `double` (f64). `rm_teos10_<function>_f32` uses `float` (f32).
- The arguments have the order of the Rust function. For `gibbs` and `gibbs_ice`, the derivative orders come first as `uint32_t`.
- A scalar call then takes `out`, a pointer to one result. A call that can fail takes `detail` last.
- `size_t` is the type of the array length `n` in the profile functions.
- Salinity `sa` and `delta_sa` are in g/kg. Practical Salinity `sp` has no unit. Temperatures are in degrees C (ITS-90). Sea pressure `p` is in dbar. Gravity is in m/s².

## Accuracy

{accuracy()}
## Release notes

The C library has no release of its own. The newest entries are first. The full list is in [CHANGELOG.md]({B}CHANGELOG.md).

- **Unreleased:** No change after the last release.
- **Rust crate 0.1.1 (2026-12-08):** The 38 functions are the same as in 0.1.0.
- **Rust crate 0.1.0 (2026-12-08):** The library has 38 seawater functions for `f32` and `f64`. It allocates no memory.
- **Repository:** The C library is a static library and a shared library with a header file. It has all 38 functions for `f32` and `f64`. You build it from a checkout.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

## Technical notes

- `capi/` is a thin layer over the Rust crate. It has no formulas of its own. Each f64 or f32 result has the bits of the corresponding Rust result.
- The header is generated. Run `python3 -I tools/gen_capi.py` to write it. The gate checks it with `--check`, builds the libraries, and compiles and runs the examples.
- The page examples are checked by `capi/tests/c_page_examples.rs`. It compiles each C block of this page, runs it and compares the printed text with the text block after it.
- For a microcontroller with the Rust target installed, build without `std`:

```sh
cargo rustc --release -p ricemath-teos10-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is under `target/thumbv7em-none-eabihf/release/`. It includes a panic handler. Firmware must link only one Rust static library. The firmware supplies its own entry point and target linker configuration.

{panic}

{cp.FOOTER}
"""
    (ROOT / "docs/c-api.md").write_text(page, encoding="utf-8")


main()
