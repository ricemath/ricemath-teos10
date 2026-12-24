# Copyright (c) 2026 Kevin J. Rice
"""Core bits, documented values and profile errors for the remaining bindings."""

from __future__ import annotations

import struct
from dataclasses import FrozenInstanceError
from pathlib import Path

import pyrmathteos10 as rm
import pytest

# Expected hex from one run of the Rust core through C: little-endian f64 and f32.
BITS = (
    ("pot_enthalpy_from_pt", (35.16504, 10.0), "e350714cc078e340", "00c61b47"),
    ("pot_enthalpy_from_pt", (30.0, 20.0), "963bc6fb14a4f340", "a6209d47"),
    ("ct_from_pt", (35.16504, 10.0), "ffd84a9ac8fa2340", "42d61f41"),
    ("ct_from_pt", (30.0, 20.0), "3f41e0a63e273440", "f339a141"),
    ("pt_from_ct", (35.16504, 10.0), "ad4e9e0038052440", "c2292041"),
    ("pt_from_ct", (30.0, 20.0), "86fdff990cd93340", "67c89e41"),
    ("ct_from_t", (35.16504, 10.0, 1000.0), "f96bddc7efbc2340", "7be71d41"),
    ("ct_from_t", (30.0, 20.0, 100.0), "0c02ae529e223440", "f114a141"),
    ("t_from_ct", (35.16504, 10.0, 1000.0), "94894ed091432440", "911c2241"),
    ("t_from_ct", (30.0, 20.0, 100.0), "a3425e119edd3340", "f4ec9e41"),
    ("rho", (35.16504, 10.0, 1000.0), "d8751768a11d9040", "0bed8044"),
    ("rho", (30.0, 20.0, 100.0), "999e081399ea8f40", "cb547f44"),
    ("specvol", (35.16504, 10.0, 1000.0), "19c9f4242ac54f3f", "51297e3a"),
    ("specvol", (30.0, 20.0, 100.0), "cd5479a3ba0a503f", "d455803a"),
    ("alpha", (35.16504, 10.0, 1000.0), "1230b4352c78283f", "63c14339"),
    ("alpha", (30.0, 20.0, 100.0), "76a604ea4451303f", "2b8a8239"),
    ("beta", (35.16504, 10.0, 1000.0), "cd5823e76458483f", "24c3423a"),
    ("beta", (30.0, 20.0, 100.0), "634f2ca92808483f", "4641403a"),
    ("sound_speed", (35.16504, 10.0, 1000.0), "c13617d5718a9740", "8e53bc44"),
    ("sound_speed", (30.0, 20.0, 100.0), "47a380c1e5b39740", "2e9fbd44"),
    ("sigma0", (35.16504, 10.0), "40e4863fcef33a40", "809ed741"),
    ("sigma0", (30.0, 20.0), "e0b122a2c3e33440", "201ea741"),
    ("entropy_t", (35.16504, 10.0, 1000.0), "45340a0cc6b56140", "2eae0d43"),
    ("entropy_t", (30.0, 20.0, 100.0), "735c20f7c6d17140", "368e8e43"),
    ("enthalpy_t", (35.16504, 10.0, 1000.0), "550c17f1fffae740", "00d83f47"),
    ("enthalpy_t", (30.0, 20.0, 100.0), "aaf1208ec8dcf340", "44e69e47"),
    ("internal_energy_t", (35.16504, 10.0, 1000.0), "bf60824ed032e340", "82961947"),
    ("internal_energy_t", (30.0, 20.0, 100.0), "1966d5b16299f340", "16cb9c47"),
    ("cp_t", (35.16504, 10.0, 1000.0), "9674a2332ff7ae40", "7db97745"),
    ("cp_t", (30.0, 20.0, 100.0), "f39e85471167af40", "8a387b45"),
    (
        "chem_potential_water_t",
        (35.16504, 10.0, 1000.0),
        "a922aaa4f2701b40",
        "a087db40",
    ),
    ("chem_potential_water_t", (30.0, 20.0, 100.0), "533c1c21903b10c0", "83dc81c0"),
    (
        "chem_potential_relative_t",
        (35.16504, 10.0, 1000.0),
        "b70cc4b0ef5a4e40",
        "7ad77242",
    ),
    ("chem_potential_relative_t", (30.0, 20.0, 100.0), "19e016f3ba924e40", "d6957442"),
    (
        "dilution_coefficient_t",
        (35.16504, 10.0, 1000.0),
        "c6182a0405715240",
        "28889342",
    ),
    ("dilution_coefficient_t", (30.0, 20.0, 100.0), "3f5c6a45d4ca5240", "a0569642"),
    ("t_freezing", (35.16504, 1000.0), "3036723a697705c0", "4fbb2bc0"),
    ("t_freezing", (30.0, 100.0), "67aa91fb073dfbbf", "3ee8d9bf"),
    ("ct_freezing", (35.16504, 1000.0), "8e42a5380c9b05c0", "69d82cc0"),
    ("ct_freezing", (30.0, 100.0), "90ebaa8cb81efbbf", "c3f5d8bf"),
    ("rho_ice", (-5.0, 1000.0), "ca71164e27b48c40", "3ba16544"),
    ("rho_ice", (-10.0, 0.0), "d940fc7e53b18c40", "9c8a6544"),
    (
        "n_squared",
        (35.0, 10.0, 0.0, 35.0, 5.0, 1000.0, 9.81),
        "4fcbbd6b3e7fdf3e",
        "f7f9fb36",
    ),
    (
        "n_squared",
        (34.0, 12.0, 500.0, 35.0, 4.0, 2000.0, 9.8),
        "0c4b12594058ed3e",
        "f8c16a37",
    ),
    ("gibbs_ice", (0, 0, -5.0, 1000.0), "80e597f5c7b7b240", "40be9545"),
    ("gibbs_ice", (0, 0, -10.0, 0.0), "8011e017ce66c8c0", "713643c6"),
    ("gibbs_ice", (1, 0, -5.0, 1000.0), "1a3ff10c8db39340", "689c9d44"),
    ("gibbs_ice", (1, 0, -10.0, 0.0), "88298c766d469440", "6c33a244"),
    ("gibbs_ice", (0, 1, -5.0, 1000.0), "646d004260d6513f", "02b38e3a"),
    ("gibbs_ice", (0, 1, -10.0, 0.0), "fa3f963a22d8513f", "12c18e3a"),
    ("gibbs_ice", (2, 0, -5.0, 1000.0), "f7dfccf051b41ec0", "90a2f5c0"),
    ("gibbs_ice", (2, 0, -10.0, 0.0), "6fafe9cc83c01ec0", "1e04f6c0"),
    ("gibbs_ice", (1, 1, -5.0, 1000.0), "77a36e91bebd863e", "f5ed3534"),
    ("gibbs_ice", (1, 1, -10.0, 0.0), "50ecddb651a4863e", "8e223534"),
    ("gibbs_ice", (0, 2, -5.0, 1000.0), "be0f816fc4ce41bd", "23760eaa"),
    ("gibbs_ice", (0, 2, -10.0, 0.0), "22a56de796c841bd", "b7440eaa"),
)
PROFILE_BITS = (
    (
        (
            "76155f32e187e03e",
            "357aaba59ca1df3e",
            "e04034c71143de3e",
            "12a50b3282f3dc3e",
        ),
        (
            "0000000000406f40",
            "0000000000708740",
            "0000000000889340",
            "0000000000589b40",
        ),
    ),
    (
        ("f83e0437", "350dfd36", "5f18f236", "5a9ce736"),
        ("00007a43", "00803b44", "00409c44", "00c0da44"),
    ),
)


def expect(*, ok: bool, message: str) -> None:
    """Fail with context when a result differs from the expected value."""
    if not ok:
        pytest.fail(message)


def test_documented_lines() -> None:
    """Given C example inputs, when bound calls run, then documented lines match."""
    lines = (
        (Path(__file__).resolve().parents[2] / "docs" / "c-api.md")
        .read_text()
        .splitlines()
    )
    sa = rm.sa_from_sp(35.0, 0.0)
    ct = rm.ct_from_t(sa, 10.0, 1000.0)
    results = {
        "ct_from_t": ct,
        "rho": rm.rho(sa, ct, 1000.0),
        "t_freezing": rm.t_freezing(sa, 1000.0),
        "n_squared": rm.n_squared(sa, 10.0, 0.0, sa, 5.0, 1000.0, 9.81),
    }
    for name, value in results.items():
        expect(ok=f"{name}: {value:.15g}" in lines, message=name)


@pytest.mark.parametrize(("name", "args", "bits64", "bits32"), BITS)
def test_core_bits(
    name: str, args: tuple[float, ...], bits64: str, bits32: str
) -> None:
    """Given two states per scalar, when both twins run, then core bits match."""
    expect(ok=struct.pack("<d", getattr(rm, name)(*args)).hex() == bits64, message=name)
    expect(
        ok=struct.pack("<f", getattr(rm, f"{name}_f32")(*args)).hex() == bits32,
        message=name,
    )


@pytest.mark.parametrize("single", [False, True])
def test_profile_bits(*, single: bool) -> None:
    """Given five levels, when evaluated, then core bits and neighbouring pairs match."""
    sa = (35.0, 35.1, 35.2, 35.3, 35.4)
    ct = (10.0, 8.0, 6.0, 4.0, 2.0)
    p = (0.0, 500.0, 1000.0, 1500.0, 2000.0)
    suffix, fmt = ("_f32", "<f") if single else ("", "<d")
    result = getattr(rm, f"n_squared_profile{suffix}")(sa, ct, p, 9.81)
    expect(ok=isinstance(result, rm.Profile), message="type")
    n2, mid = PROFILE_BITS[int(single)]
    expect(
        ok=tuple(struct.pack(fmt, v).hex() for v in result.n2) == n2, message="n2 bits"
    )
    expect(
        ok=tuple(struct.pack(fmt, v).hex() for v in result.p_mid) == mid,
        message="mid bits",
    )
    for i, value in enumerate(result.n2):
        pair = getattr(rm, f"n_squared{suffix}")(
            sa[i],
            ct[i],
            p[i],
            sa[i + 1],
            ct[i + 1],
            p[i + 1],
            9.81,
        )
        expect(ok=value == pair, message=f"pair {i}")
    with pytest.raises(FrozenInstanceError):
        result.n2 = ()  # type: ignore[misc]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("lengths", [(1, 2, 2), (2, 1, 2), (2, 2, 1)])
def test_unequal_lengths(suffix: str, lengths: tuple[int, int, int]) -> None:
    """Given unequal lengths, when called, then ValueError precedes native validation."""
    with pytest.raises(ValueError, match="equal lengths"):
        getattr(rm, f"n_squared_profile{suffix}")(
            *[(float("nan"),) * n for n in lengths], 9.81
        )


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("n", [0, 1])
def test_short_profile(suffix: str, n: int) -> None:
    """Given fewer than two levels, when called, then the core error is preserved."""
    with pytest.raises(rm.InvalidInputError) as caught:
        getattr(rm, f"n_squared_profile{suffix}")(
            (35.0,) * n, (10.0,) * n, (0.0,) * n, 9.81
        )
    err = caught.value
    expect(
        ok=(err.code, err.position, err.field) == (257, 0, "sa"),
        message="short profile",
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_profile_pair_error(suffix: str) -> None:
    """Given a NaN in a later pair, when called, then an error replaces partial results."""
    with pytest.raises(rm.InvalidInputError) as caught:
        getattr(rm, f"n_squared_profile{suffix}")(
            (35.0,) * 3,
            (10.0, 8.0, float("nan")),
            (0.0, 500.0, 1000.0),
            9.81,
        )
    err = caught.value
    expect(
        ok=(err.code, err.position, err.field) == (1, None, "ct2"), message="pair error"
    )
