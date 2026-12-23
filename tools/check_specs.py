"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file; each function of the spec has rows in that file, except the
functions of the optional key `no_rows` (their route P test compares them with a function that
has rows). Each `pub fn` of a function module is in the `functions` list of exactly one spec of
that module, and each function of the fixture file is in a spec. A spec has status
`implemented` exactly when all its functions exist (a part is an error), and then its test
file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["gibbs", "potential", "density", "energy", "conservative", "salinity", "chemical",
           "ice", "ct_props", "freezing", "freezing_air", "stability"]
KEYS = ["name", "module", "status", "row", "functions", "signatures", "summary", "fixture",
        "formula", "range_note", "citations", "validation", "types"]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the function names of a fixture file, or None when it is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    return {
        line.split("\t", 1)[0]
        for line in path.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    }


def listed_names(text: str) -> list[str]:
    """Return the names of a `[a, b]` list."""
    return [f.strip() for f in text.strip("[]").split(",") if f.strip()]


def public_functions(errors: list[str]) -> dict[str, str]:
    """Return {function: module} of the `pub fn` items of the function modules."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE):
            fns[name] = mod
    return fns


def check_fixture(where: str, top: dict, listed: list[str], seen: set[str]) -> list[str]:
    """Check the fixture key of a spec; add the function names of the file to `seen`."""
    errors = []
    parts = top["fixture"].split()
    if len(parts) != 2:
        return [f"{where}: fixture must be '<file> <key>'"]
    ks = keys_of(parts[0])
    if ks is None:
        return [f"{where}: fixture file {parts[0]} missing"]
    if parts[1] not in ks:
        return [f"{where}: fixture key {parts[1]} has no rows in {parts[0]}"]
    seen.update(ks)
    exempt = set(listed_names(top.get("no_rows", "[]")))
    errors += [
        f"{where}: {f} has no rows in {parts[0]}"
        for f in listed
        if f not in ks and f not in exempt
    ]
    return errors


def check_citations_and_routes(where: str, text: str) -> list[str]:
    """Check the read values of the citations and the routes of a spec."""
    errors = []
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    vias = len(re.findall(r"^\s+via:", text, re.MULTILINE))
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != vias:
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != len(routes):
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return errors


def check_status(where: str, top: dict, listed: list[str], fns: dict) -> list[str]:
    """Check the status of a spec against the functions of its module."""
    mod, status = top["module"], top["status"]
    exist = [fns.get(f) == mod for f in listed]
    if status not in ("planned", "implemented"):
        return [f"{where}: status must be planned or implemented"]
    if any(exist) and not all(exist):
        return [f"{where}: only some of {listed} exist in src/{mod}.rs"]
    if all(exist) != (status == "implemented"):
        return [f"{where}: status {status}, but all functions exist: {all(exist)}"]
    if status == "implemented":
        tests = re.findall(r"^\s+test:\s*(\S+)", top.get("_text", ""), re.MULTILINE)
        return [f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()]
    return []


def check_spec(spec: pathlib.Path, fns: dict, owner: dict, seen: set[str]) -> list[str]:
    """Check one spec file."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    top["_text"] = text
    where = str(spec.relative_to(ROOT))
    missing = [k for k in KEYS if k not in top]
    if missing:
        return [f"{where}: missing keys {missing}"]
    errors = []
    name, mod = top["name"], top["module"]
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
    listed = listed_names(top["functions"])
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if f"pub fn {f}<" not in text:
            errors.append(f"{where}: signatures do not name pub fn {f}")
    errors += check_fixture(where, top, listed, seen)
    errors += check_citations_and_routes(where, text)
    errors += check_status(where, top, listed, fns)
    return errors


def uncertain_form_of_owned(name: str, owner: dict[str, str]) -> bool:
    """Tell whether `name` is a `_u` or `_propagate` form of an owned function."""
    for suffix in ("_u", "_propagate"):
        if name.endswith(suffix) and name[: -len(suffix)] in owner:
            return True
    return False


def main() -> None:
    """Check every spec and exit 1 on a fault."""
    errors: list[str] = []
    fns = public_functions(errors)
    owner: dict[str, str] = {}
    seen: set[str] = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        errors += check_spec(spec, fns, owner, seen)
    errors += [
        f"src/{mod}.rs: pub fn {n} is in no spec"
        for n, mod in fns.items()
        if n not in owner and not uncertain_form_of_owned(n, owner)
    ]
    errors += [
        f"tests/fixtures: function {n} is in no spec"
        for n in sorted(seen - {"function"})
        if n not in owner
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(specs)} specs, {len(owner)} functions, {len(fns)} implemented,"
          " all consistent")


if __name__ == "__main__":
    main()
