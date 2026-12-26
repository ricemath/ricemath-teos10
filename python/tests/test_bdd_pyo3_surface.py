# Copyright (c) 2026 Kevin J. Rice
"""One test per scenario: the public functions of the pyo3 module equal the ctypes layer."""

from __future__ import annotations

import ast
import inspect
import math
from array import array
from pathlib import Path
from typing import TYPE_CHECKING, Any, Literal

import pyrmathteos10
from pyrmathteos10 import _geo_frazil_names
from pyrmathteos10._table import TABLE

from tests.test_bdd_pyo3_package import expect, native
from tests.test_geo_frazil import rows

if TYPE_CHECKING:
    from collections.abc import Callable

STUBS = Path(__file__).resolve().parents[1] / "pyrmathteos10"
PROFILES = ("n_squared_profile", "n_squared_profile_f32")
FORMS: tuple[tuple[str, Literal["d", "f"]], ...] = (
    ("n_squared_profile", "d"),
    ("n_squared_profile_f32", "f"),
)
PUBLIC: list[str] = vars(pyrmathteos10)["__all__"]


def _functions() -> list[str]:
    """Return the public function names of the ctypes layer."""
    return [n for n in PUBLIC if inspect.isfunction(getattr(pyrmathteos10, n))]


def _shape(function: Callable[..., Any]) -> list[tuple[str, Any, Any]]:
    """Return the name, kind and default of each parameter."""
    parameters = inspect.signature(function).parameters.values()
    return [(p.name, p.kind, p.default) for p in parameters]


def _outcome(function: Callable[..., Any], *args: object) -> tuple[Any, ...]:
    """Return ("ok", fields) of a result, or the class name and status fields of an error."""
    try:
        result: Any = function(*args)
    except pyrmathteos10.Teos10Error as error:
        return (type(error).__name__, error.code, error.kind, error.field, error.reason)
    except (ValueError, TypeError, ArithmeticError) as error:
        twin: Any = error
        if hasattr(twin, "code"):
            return (type(error).__name__, twin.code, twin.kind, twin.field, twin.reason)
        return (type(error).__name__,)
    if isinstance(result, float):
        return ("ok", struct_bits(result))
    profile: Any = result
    if hasattr(profile, "n2"):
        return (
            "ok",
            tuple(map(struct_bits, profile.n2)),
            tuple(map(struct_bits, profile.p_mid)),
        )
    return ("ok", tuple(map(struct_bits, profile)))


def struct_bits(value: float) -> float | str:
    """Return a value in a form where NaN equals NaN."""
    return "nan" if math.isnan(value) else value


def _both(name: str, *args: object) -> tuple[tuple[Any, ...], tuple[Any, ...]]:
    return _outcome(getattr(pyrmathteos10, name), *args), _outcome(getattr(native(), name), *args)


def test_same_public_names() -> None:
    """Scenario: same public names."""
    module = native()
    # The uncertain-number classes live in the Python layer, not in the native module.
    python_only = {"NearLimitWarning", "UncertainResult"}
    missing = [n for n in PUBLIC if n not in python_only and not hasattr(module, n)]
    expect(ok=not missing, message=f"missing in the pyo3 module: {missing}")
    expect(
        ok=module.__version__ == pyrmathteos10.__version__,
        message="__version__ differs",
    )


def test_same_signatures() -> None:
    """Scenario: same signatures."""
    module = native()
    for name in _functions():
        ctypes_shape = _shape(getattr(pyrmathteos10, name))
        pyo3_shape = _shape(getattr(module, name))
        expect(
            ok=ctypes_shape == pyo3_shape,
            message=f"{name}: {pyo3_shape} != {ctypes_shape}",
        )


def test_f64_and_f32_forms() -> None:
    """Scenario: f64 and f32 forms."""
    module = native()
    singles = [n for n in _functions() if n.endswith("_f32")]
    # The table, the N^2 profile, and the geostrophic and frazil functions.
    want = len(TABLE) + 1 + len(_geo_frazil_names.NAMES) // 2
    expect(ok=len(singles) == want, message=f"f32 forms: {len(singles)} != {want}")
    for single in singles:
        for name in (single, single.removesuffix("_f32")):
            expect(ok=callable(getattr(module, name, None)), message=f"{name} is missing")


def test_same_error_classes() -> None:
    """Scenario: same error classes."""
    for entry_name, orders, floats in TABLE:
        for name in (entry_name, f"{entry_name}_f32"):
            ctypes_result, pyo3_result = _both(name, *[0] * len(orders), *[math.nan] * len(floats))
            expect(ok=ctypes_result[0] != "ok", message=f"{name}: NaN inputs did not fail")
            expect(ok=ctypes_result == pyo3_result, message=f"{name}: {pyo3_result}")
            if orders:
                for order in (3, -1, 2**32, 1.0, True):
                    args = (order, *[0] * (len(orders) - 1), *[1.0] * len(floats))
                    ctypes_result, pyo3_result = _both(name, *args)
                    expect(
                        ok=ctypes_result[0] != "ok",
                        message=f"{name}({order!r}) did not fail",
                    )
                    expect(
                        ok=ctypes_result == pyo3_result,
                        message=f"{name}: {pyo3_result}",
                    )
    for name in PROFILES:
        nan = [math.nan] * 3
        ctypes_result, pyo3_result = _both(name, nan, nan, nan, 9.81)
        expect(
            ok=ctypes_result[0] == "InvalidInputError",
            message=f"{name}: {ctypes_result}",
        )
        expect(ok=ctypes_result == pyo3_result, message=f"{name}: {pyo3_result}")


def _geo_frazil_cases() -> dict[str, list[tuple[Any, ...]]]:
    """Return good and bad arguments of each geostrophic and frazil function."""
    profile = ([35.0, 35.0, 35.0], [10.0, 8.0, 6.0], [0.0, 500.0, 1000.0])
    strf: list[tuple[Any, ...]] = [(*profile, 1000.0), (*profile, math.nan)]
    strf += [(profile[0], profile[1], [0.0], 1000.0), ([], [], [], 1000.0)]
    cases: dict[str, list[tuple[Any, ...]]] = {
        "coriolis": [(30.0,), (100.0,), (math.nan,)],
        "geostrophic_velocity": [(1.0, 2.0, 1000.0, 30.0), (1.0, 2.0, 0.0, 30.0)],
        "geo_strf_dyn_height_trapz": strf,
        "geo_strf_montgomery_trapz": strf,
    }
    for name in (
        "frazil_ratios_adiabatic",
        "frazil_properties",
        "frazil_properties_potential",
    ):
        good = [tuple(row[:3]) for row in rows(name)]
        cases[name] = [*good, (math.nan, math.nan, math.nan)]
    cases["melting_ice_into_seawater"] = [
        (35.0, 5.0, 100.0, 0.01, -10.0),
        (math.nan,) * 5,
    ]
    cases["ct_freezing_first_derivatives"] = [(35.0, 100.0), (math.nan, math.nan)]
    cases["ct_first_derivatives"] = [(35.0, 10.0), (math.nan, 10.0)]
    cases["pt_first_derivatives"] = [(35.0, 10.0), (math.nan, 10.0)]
    cases["ct_first_derivatives_wrt_t"] = [(35.0, 10.0, 100.0), (35.0, 10.0, -1.0)]
    return cases


def test_geo_frazil_agreement() -> None:
    """Scenario: geostrophic and frazil functions agree."""
    cases = _geo_frazil_cases()
    expect(
        ok=len(cases) * 2 == len(_geo_frazil_names.NAMES),
        message="a function has no case",
    )
    for base, arguments in cases.items():
        for name in (base, f"{base}_f32"):
            for args in arguments:
                ctypes_result, pyo3_result = _both(name, *args)
                expect(
                    ok=ctypes_result == pyo3_result,
                    message=f"{name}{args}: {pyo3_result}",
                )
            expect(
                ok=_both(name, *arguments[0])[0][0] == "ok",
                message=f"{name} did not run",
            )


def _profile_inputs(code: Literal["d", "f"]) -> list[tuple[Any, ...]]:
    """Return one profile of three bottles as an array, a memoryview and a bytes-backed view."""
    columns = ([35.0, 35.0, 35.0], [10.0, 8.0, 6.0], [0.0, 500.0, 1000.0])
    arrays = [array(code, c) for c in columns]
    views = [memoryview(a) for a in arrays]
    backed = [memoryview(a.tobytes()).cast(code) for a in arrays]
    return [tuple(arrays), tuple(views), tuple(backed)]


def test_buffer_protocol_inputs() -> None:
    """Scenario: buffer protocol inputs."""
    for name, code in FORMS:
        for sa, ct, p in _profile_inputs(code):
            ctypes_result, pyo3_result = _both(name, sa, ct, p, 9.81)
            expect(ok=ctypes_result[0] == "ok", message=f"{name}: {ctypes_result}")
            expect(ok=ctypes_result == pyo3_result, message=f"{name}: {pyo3_result}")
            expect(ok=len(pyo3_result[1]) == len(sa) - 1, message=f"{name}: n2 length")


def test_buffer_edge_cases() -> None:
    """Scenario: buffer edge cases."""
    for name, code in FORMS:
        empty = array(code)
        wide = array(code, [35.0, 0.0, 35.0, 0.0, 35.0, 0.0])
        strided = memoryview(wide)[::2]
        ct_nan = memoryview(array(code, [10.0, 0.0, math.nan, 0.0, 6.0, 0.0]))[::2]
        p = array(code, [0.0, 500.0, 1000.0])
        letters = memoryview(b"abc").cast("c")
        cases = (
            ("empty", (empty, empty, empty, 9.81), "InvalidInputError"),
            ("item type", (letters, strided, p, 9.81), "TypeError"),
            ("int items", (array("i", [35, 35, 35]), strided, p, 9.81), "ok"),
            ("non-contiguous", (strided, strided, p, 9.81), "ok"),
            ("non-contiguous NaN", (strided, ct_nan, p, 9.81), "InvalidInputError"),
            ("lengths", (strided, empty, p, 9.81), "ValueError"),
        )
        for label, args, want in cases:
            ctypes_result, pyo3_result = _both(name, *args)
            expect(ok=ctypes_result[0] == want, message=f"{name} {label}: {ctypes_result}")
            expect(
                ok=ctypes_result == pyo3_result,
                message=f"{name} {label}: {pyo3_result}",
            )


def test_stubs_match() -> None:
    """Scenario: stubs match."""
    module = native()
    files = ("__init__.pyi", "_native_pyo3.pyi")
    trees = [ast.parse((STUBS / f).read_text("utf-8")) for f in files]
    stubs = {n.name: n for t in trees for n in t.body if isinstance(n, ast.FunctionDef)}
    names = [
        n for n in dir(module) if not n.startswith("_") and inspect.isbuiltin(getattr(module, n))
    ]
    expect(ok=sorted(names) == sorted(stubs), message=f"stubs differ: {sorted(stubs)}")
    for name in names:
        arguments = stubs[name].args
        stub = [(a.arg, None) for a in arguments.args]
        for slot, default in zip(
            stub[len(stub) - len(arguments.defaults) :], arguments.defaults, strict=True
        ):
            stub[stub.index(slot)] = (slot[0], ast.literal_eval(default))
        params = inspect.signature(getattr(module, name)).parameters.values()
        empty = inspect.Parameter.empty
        actual = [(p.name, None if p.default is empty else p.default) for p in params]
        expect(ok=stub == actual, message=f"{name}: stub {stub} != {actual}")
        for parameter in params:
            kind = parameter.kind
            expect(ok=kind == parameter.POSITIONAL_OR_KEYWORD, message=f"{name}: {kind}")
