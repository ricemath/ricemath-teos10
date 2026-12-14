"""Build README.md and the README example tests. Run: python3 gen_readme.py [outputs.json]."""
import json, re, subprocess, sys, glob
from pathlib import Path

B = "https://github.com/ricemath/ricemath-teos10/blob/main/"
OLD = subprocess.run(["git", "show", "d4cade77:README.md"], capture_output=True, text=True, check=True).stdout
FUNCS = Path("docs/pages/functions.md").read_text()
sys.path.insert(0, "tools")
import check_pages as cp

outputs = json.load(open(sys.argv[1])) if len(sys.argv) > 1 else {}

# ---- parse functions.md
sections = re.split(r"^### ", FUNCS, flags=re.M)[1:]
funcs = {}
order = []
for s in sections:
    name = s.split("\n", 1)[0].strip()
    body = s.split("\n---\n")[0]
    d = {}
    d["plain"] = re.search(r"^\*\*In plain words:\*\*.*$", body, re.M).group(0)
    inp = re.search(r"\*\*Inputs:\*\*\n\n((?:- .*\n)+)", body).group(1)
    d["inputs"] = [l[2:] for l in inp.strip().split("\n")]
    d["result"] = re.search(r"^\*\*Result:\*\* (.*)$", body, re.M).group(1)
    d["fails"] = re.search(r"^\*\*It fails when:\*\* (.*)$", body, re.M).group(1)
    d["method"] = re.search(r"^\*\*Method:\*\* (.*)$", body, re.M).group(1)
    funcs[name] = d
    order.append(name)
intro = re.search(r"## In plain words\n\n(.*?)\n\n## ", FUNCS, re.S).group(1)

# ---- signatures
def signature(name):
    pat = re.compile(r"^pub fn %s<.*$" % name)
    pat2 = re.compile(r"^//! (pub fn %s<.*)$" % name)
    for f in sorted(glob.glob("src/*.rs")):
        for line in Path(f).read_text().split("\n"):
            m = pat2.match(line)
            if m:
                return m.group(1)
    for f in sorted(glob.glob("src/*.rs")):
        for line in Path(f).read_text().split("\n"):
            if pat.match(line):
                return line.rstrip(" {")
    raise SystemExit("no signature " + name)

def params(sig):
    inner = re.search(r"\((.*)\) ->", sig).group(1)
    out, depth, cur = [], 0, ""
    for ch in inner:
        if ch in "[<(":
            depth += 1
        if ch in "]>)":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip()); cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return [tuple(x.split(": ", 1)) for x in out]

UNIT = {"sa": "g/kg", "sr": "g/kg", "delta_sa": "g/kg", "sa1": "g/kg", "sa2": "g/kg", "t": "°C", "ct": "°C",
        "pt": "°C", "ct1": "°C", "ct2": "°C", "p": "dbar", "p_ref": "dbar", "p1": "dbar", "p2": "dbar",
        "sp": "none", "ns": "none (order)", "nt": "none (order)", "np": "none (order)",
        "grav": "m/s²", "n2": "1/s²", "p_mid": "dbar"}
MANUAL = {"sa": ("list of Absolute Salinity values", "at least 2 values; same length as `ct` and `p`; each more than 0"),
          "ct": ("list of Conservative Temperature values", "same length as `sa`"),
          "p": ("list of sea pressure values", "same length as `sa`; increasing"),
          "n2": ("output list for the stability of each pair", "one place less than `sa`"),
          "p_mid": ("output list for the middle pressure of each pair", "one place less than `sa`")}

def input_rows(name, sig):
    bullets = {}
    for b in funcs[name]["inputs"]:
        names, text = b.split(": ", 1) if "`: " in b else (None, None)
        names, text = re.match(r"(.*?`): (.*)$", b).groups()
        for n in re.findall(r"`(\w+)`", names):
            bullets[n] = text
    rows = []
    for n, ty in params(sig):
        text = bullets[n]
        if name == "n_squared_profile" and n in MANUAL:
            meaning, limits = MANUAL[n]
        else:
            sent = re.split(r"(?<=\.) ", text)
            if len(sent) > 1:
                meaning, limits = " ".join(sent[:-1]), sent[-1]
            else:
                meaning, limits = text, "see the meaning"
        unit = UNIT[n]
        if name == "n_squared_profile" and n in ("sa", "ct", "p"):
            pass
        rows.append(f"| `{n}` | `{ty}` | {unit} | {meaning.rstrip('.')}. | {limits.rstrip('.')}. |")
    return rows

# ---- errors
def error_lines(name):
    parts = [x.strip().rstrip(".") for x in re.split(r";|, or |, and ", funcs[name]["fails"])]
    parts = [x[3:] if x.startswith("or ") else x for x in parts if x]
    out = []
    for x in parts:
        if "does not settle" in x:
            out.append(f"- `NoConvergence`: {x}. Use inputs nearer to normal seawater values.")
        elif "too large" in x:
            out.append(f"- `NoValue`: {x}. Use inputs inside the range of the model.")
        else:
            out.append(f"- `InvalidInput`: {x}. Correct the input.")
    return out

# ---- examples
DEF = {"sa": ("35.0", "Absolute Salinity, g/kg"), "t": ("10.0", "in-situ temperature, degrees C (ITS-90)"),
       "p": ("1000.0", "sea pressure, dbar"), "ct": ("9.5", "Conservative Temperature, degrees C"),
       "pt": ("10.0", "potential temperature, degrees C"), "sp": ("35.0", "Practical Salinity"),
       "sr": ("35.16504", "Reference Salinity, g/kg"), "delta_sa": ("0.02", "Absolute Salinity Anomaly, g/kg"),
       "p_ref": ("0.0", "reference sea pressure, dbar"), "ns": ("0", "salinity derivative order"),
       "nt": ("0", "temperature derivative order"), "np": ("1", "pressure derivative order"),
       "grav": ("9.81", "gravity, m/s^2"), "sa1": ("34.9", "Absolute Salinity, upper point, g/kg"),
       "sa2": ("35.0", "Absolute Salinity, lower point, g/kg"), "ct1": ("10.0", "Conservative Temperature, upper point, degrees C"),
       "ct2": ("9.0", "Conservative Temperature, lower point, degrees C"), "p1": ("100.0", "sea pressure, upper point, dbar"),
       "p2": ("200.0", "sea pressure, lower point, dbar")}
OV = {"rho_ice": {"t": ("-10.0", "ice temperature, degrees C (ITS-90)"), "p": ("100.0", "sea pressure, dbar")},
      "gibbs_ice": {"t": ("-10.0", "ice temperature, degrees C (ITS-90)"), "p": ("100.0", "sea pressure, dbar"),
                    "nt": ("0", "temperature derivative order"), "np": ("0", "pressure derivative order")},
      "gibbs": {"np": ("0", "pressure derivative order")},
      "t_freezing": {"p": ("100.0", "sea pressure, dbar")}, "ct_freezing": {"p": ("100.0", "sea pressure, dbar")},
      "sigma0": {}, "chem_potential_water_t": {}, "ct_from_pt": {}, "pot_enthalpy_from_pt": {},
      "pt_from_t": {"p": ("1000.0", "sea pressure, dbar")}}
SMALL = {"alpha", "alpha_wrt_t", "beta", "beta_const_t", "kappa_t", "kappa_const_t", "n_squared"}

def example(name, sig):
    ps = params(sig)
    ov = OV.get(name, {})
    lines = [f"use ricemath_teos10::{name};"]
    first = True
    args = []
    for n, ty in ps:
        if n == "n2":
            continue
        if n in ("sa", "ct", "p") and name == "n_squared_profile":
            vals = {"sa": ["34.9", "35.0", "35.1"], "ct": ["10.0", "9.0", "8.0"], "p": ["100.0", "200.0", "300.0"]}[n]
            vals[0] += "_f64" if n == "sa" else ""
            doc = {"sa": "Absolute Salinity, g/kg", "ct": "Conservative Temperature, degrees C", "p": "sea pressure, dbar"}[n]
            lines.append(f"let {n} = [{', '.join(vals)}]; // {doc}")
            args.append(f"&{n}")
            continue
        if n == "p_mid":
            continue
        lit, doc = ov.get(n, DEF[n])
        if ty == "T" and first:
            lit += "_f64"
            first = False
        lines.append(f"let {n} = {lit}; // {doc}")
        args.append(n)
    if name == "n_squared_profile":
        lines.append("let mut n2 = [0.0; 2]; // output: N^2, 1/s^2")
        lines.append("let mut p_mid = [0.0; 2]; // output: middle pressure, dbar")
        lines.append("n_squared_profile(&sa, &ct, &p, grav, &mut n2, &mut p_mid)?;")
        lines.append('println!("{:.4e} {:.4e} {p_mid:?}", n2[0], n2[1]);')
    else:
        lines.append(f"let result = {name}({', '.join(args)})?;")
        lines.append('println!("{result:.6e}");' if name in SMALL else 'println!("{result:.4}");')
    lines.append("Ok(())")
    return lines

QUICK1 = ["use ricemath_teos10::{ct_from_t, pt0_from_t, rho_t};",
          "let sa = 35.0_f64; // Absolute Salinity, g/kg",
          "let t = 10.0; // In-situ temperature, degrees C (ITS-90)",
          "let p = 1000.0; // Sea pressure, dbar",
          "let density = rho_t(sa, t, p)?; // kg/m^3",
          "let pt = pt0_from_t(sa, t, p)?; // Potential temperature at 0 dbar, degrees C",
          "let ct = ct_from_t(sa, t, p)?; // Conservative Temperature, degrees C",
          'println!("{density:.4} {pt:.4} {ct:.4}");',
          "Ok(())"]
QUICK2 = ["use ricemath_teos10::rho_t;",
          "let sa = -1.0_f64; // Absolute Salinity, g/kg: a negative value is not allowed",
          "let result = rho_t(sa, 10.0, 1000.0);",
          "match &result {",
          '    Ok(density) => println!("{density:.4}"),',
          '    Err(error) => println!("{error}"),',
          "}",
          "result.map(|_density| ())"]

blocks = []  # (key, lines)
def block(key, lines):
    blocks.append((key, lines))
    out = outputs.get(key, "TBD")
    return "```rust\n" + "\n".join(lines) + "\n```\n\nPrinted result:\n\n```text\n" + out + "```\n"

# ---- README
def absolutize(t):
    return re.sub(r"\]\((docs/[^)]*|spec/|PLAN\.md|src/error\.rs|Cargo\.toml|NOTICE)\)", lambda m: "](" + B + m.group(1) + ")", t)

index_rows = [l for l in OLD.split("\n") if re.match(r"^\| `\w+` \|", l)]
index_rows = [re.sub(r"^\| `(\w+)` \|", r"| [`\1`](#\1) |", l) for l in index_rows]
guides = re.search(r"## What you can calculate\n\n(.*?)\n\n## Functions", OLD, re.S).group(1)
readings = re.search(r"(The input names have these meanings:.*?)\nAll pressure derivatives are per Pa\.", OLD, re.S).group(1)

R = []
R.append("# ricemath-teos10\n\n" + cp.LANGUAGES + "\n\n" + intro + "\n")
R.append("""- It supports `no_std`.
- It does not allocate memory.
- It has no unsafe code.
- It supports `f32` and `f64`.
- It gives the same bits on every platform, because all transcendental math (functions such as `exp` and `ln`) uses `libm`.
""")
R.append(f"""## Install

Run this command in your project:

```sh
cargo add ricemath-teos10
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-teos10 = "0.1"
```

For `no_std`, use `ricemath-teos10 = {{ version = "0.1", default-features = false }}`.

- **Versions:** The crate needs Rust 1.85 or newer (edition 2024). The newest release is 0.1.1.
- **Platforms:** It runs on every platform that Rust supports, with or without the standard library.
- **Import:** Put this line at the top of your file, and name the functions that you use:

```rust
use ricemath_teos10::{{rho_t, sound_speed_t}};
```

The same library is also available in other languages. See the Languages line at the top of this page.

- Python: run `pip install pyrmathteos10`.
- JavaScript and TypeScript: run `npm install @ricemath/teos10`. See [docs/wasm.md]({B}docs/wasm.md).
- Go: `go get` does not work yet. Build it from a checkout of the repository, as [docs/go.md]({B}docs/go.md) shows.
- C, Perl, MATLAB and Octave, and Excel: they are in the repository and in no package registry. Build them from a checkout. See [C]({B}docs/c-api.md), [Perl]({B}docs/perl.md), [MATLAB and Octave]({B}docs/matlab.md) and [Excel]({B}docs/excel.md).
""")
R.append("## Quick start\n\nThis program gets a result. It calculates density, surface potential temperature and Conservative Temperature.\nThe inputs are Absolute Salinity, in-situ temperature and sea pressure.\n\n"
         + block("quick1", QUICK1)
         + "\nThe code is the body of a function that returns `Result<(), ricemath_teos10::Error>`.\nUse this return type to pass errors on with `?`.\n\n"
         + "This program shows an error. A negative salinity is not allowed, so the function returns an `Error`. The program prints it and then passes it on.\n\n"
         + block("quick2", QUICK2))
R.append("## Functions\n\nThe crate root exports all the functions in this table. Each name links to its section below.\nScalar functions return `Result<T, Error>`.\nThe profile function writes to your buffers and returns `Result<(), Error>`.\n`T` is `f32` or `f64` through the sealed `Float` trait.\nEach example is the body of a function that returns `Result<(), ricemath_teos10::Error>`. It uses `f64`; `f32` works the same way.\n\n"
         + absolutize(guides) + "\n\n" + readings + "\nAll pressure derivatives are per Pa.\n\n"
         + "| Function | Returns (units) | Main inputs (units) | Note |\n|---|---|---|---|\n" + "\n".join(index_rows)
         + "\n\nThe WebAssembly module has all 38 C-library functions in this table.\n")
first_err = True
for name in order:
    d = funcs[name]
    sig = signature(name)
    s = f"### `{name}`\n\n- {d['plain']}\n- **Call:**\n\n```text\n{sig};\n```\n\n- **Inputs:**\n\n"
    s += "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n" + "\n".join(input_rows(name, sig)) + "\n\n"
    s += f"- **Result:** {'`()`' if name == 'n_squared_profile' else '`T`'}. {d['result']}\n"
    s += "- **Errors:**\n\n" + "\n".join(error_lines(name)) + "\n"
    if first_err:
        first_err = False
        s += ("\nThe `Error` type is a non-exhaustive enum. It has these variants and fields:\n\n"
              "- `InvalidInput { name, reason }`: `name` is the input and `reason` tells why it is not accepted.\n"
              "- `NoValue { reason }`: `reason` tells why the result is not finite.\n"
              "- `NoConvergence { reason }`: `reason` tells which root iteration did not meet its stop rule.\n")
    s += "\n- **Example:**\n\n" + block(name, example(name, sig))
    s += f"\n- **Method:** {d['method']}\n"
    R.append(s)
err_old = re.search(r"## Errors and number types\n\n(.*?)\n\n## Accuracy", OLD, re.S).group(1)
err_part, num_part = err_old.split("\n\nTo select the number type", 1)
err_part = err_part.replace("See the [specs](spec/) and the [validation states](PLAN.md).", "See the [specs](" + B + "spec/).")
R.append("## Errors\n\n" + absolutize(err_part) + "\n")
R.append("## Number types\n\nTo select the number type" + num_part + "\n")
R.append("""## Accuracy

The [validation report](""" + B + """docs/validation-report.json) covers 37 functions.
It has 4134 rows for each float type. These include 237 rows that expect an error.
The other 3897 rows for each type compare a result with a reference value.

- The first reference is the Gibbs definitions in the `mpmath` Python package at 60 digits.
- A second check uses numerical derivatives and secant roots on chosen rows.
- The third reference is the unmodified `gsw` Python package in float64.
  For Conservative Temperature properties it uses the exact Gibbs method.
  For `alpha`, `beta` and N² it uses central differences (small steps either side of the point).
- Other tests check signs, finite differences, round trips and agreement between `f32` and `f64`.

The profile function has no reference rows.
Tests compare it with calls for each pair.

The report gives the error in units of `eps × scale`.
`eps` is the size of one rounding step of the number type. `scale` includes the rounding sensitivity of the function.
The largest error in the report is 2.553 of these units, for all functions and both number types.
The limit that each test allows is `k × eps × scale`, with `k` from 16 to 32 in the report.
These values are not a uniform relative error.

The crate uses the Gibbs-function method.
It does not include the 75-term specific-volume approximation.
""")
R.append("""## Sources

The crate takes its methods from these sources:

- The IAPWS-08 release gives the saline part of the Gibbs function of seawater.
- The IAPWS-09 release gives the Gibbs polynomial of pure liquid water.
- The IAPWS-06 release gives the Gibbs function of ice Ih.
- The TEOS-10 manual (IOC, SCOR and IAPSO, 2010) gives the definitions of the other properties.

The authors wrote the Rust code new from the mathematics. They did not read the text of these releases.
They wrote the coefficients from memory, then compared them with values from the `gsw` Python package.
They did not read the source code of `gsw`. They only called it for values.
[PROVENANCE.md](""" + B + """PROVENANCE.md) gives the details and the table of citations with the state of reading for each source.
[NOTICE](""" + B + """NOTICE) names the third-party material that helped to design and check the crate.
""")
R.append("""## Release notes

Newest first. [CHANGELOG.md](""" + B + """CHANGELOG.md) has the full list.

### Rust crate 0.1.1 (2026-12-08)

- Second release of `ricemath-teos10` on crates.io.
- The 38 functions are the same as in 0.1.0.

### Rust crate 0.1.0 (2026-12-08)

- First release of `ricemath-teos10` on crates.io.
- 38 seawater functions from the TEOS-10 Gibbs function. They work for `f32` and `f64`.
- The library works without the standard library (`no_std`). It allocates no memory and has no unsafe code. Its only dependency is `libm`.
- All functions are available at the crate root.
""")
R.append("## Help\n\nTo report a fault or ask a question, open an issue at [github.com/ricemath/ricemath-teos10/issues](https://github.com/ricemath/ricemath-teos10/issues).\n")
text = "\n".join(R) + "\n" + cp.FOOTER + "\n"
Path("README.md").write_text(text)

# ---- tests
mac = "    macro_rules! println {\n        ($($arg:tt)*) => {{\n            out.push_str(&format!($($arg)*));\n            out.push('\\n');\n        }};\n    }\n"
gen = ["// ---- README examples (made by a generator from the README blocks)\n"]
gen.append("""
/// Returns the printed-result block that follows the Rust block `index` of the README.
fn readme_output(index: usize) -> &'static str {
    let readme = include_str!("../README.md");
    let block = readme.split("```rust\\n").nth(index + 2).unwrap();
    let after = block.split("```text\\n").nth(1).unwrap();
    after.split("```").next().unwrap()
}
""")
names = []
for i, (key, lines) in enumerate(blocks):
    fn = "readme_example_" + key
    names.append((fn, i))
    gen.append(f"\nfn {fn}(out: &mut String) -> Result<(), ricemath_teos10::Error> {{\n{mac}" + "".join(f"    {l}\n" for l in lines) + "}\n")
gen.append("\n#[test]\nfn readme_import_line() {\n    use ricemath_teos10::{rho_t, sound_speed_t};\n    let _ = (rho_t::<f64>, sound_speed_t::<f64>);\n}\n")
gen.append("\ntype Example = fn(&mut String) -> Result<(), ricemath_teos10::Error>;\n\n/// Each README example with its name, in the order of the README.\nconst EXAMPLES: [(&str, Example); %d] = [\n" % len(names))
for (fn, i), (key, _) in zip(names, blocks):
    gen.append(f'    ("{key}", {fn}),\n')
gen.append("""];

#[test]
fn readme_examples_print_their_result() {
    // Given each README example, when it runs, then it prints the block after it.
    let mut wrong = Vec::new();
    for (index, (key, example)) in EXAMPLES.iter().enumerate() {
        let mut out = String::new();
        let _ignored = example(&mut out);
        if out != readme_output(index) {
            wrong.push(format!("@@{key}\\n{out}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.concat());
}
""")
gen.append(f"\n/// The number of Rust blocks in the README: 1 import line and the examples.\nconst README_RUST_BLOCKS: usize = {len(blocks) + 1};\n")
Path("docs/worker-notes/generated_tests.rs").write_text("".join(gen))
