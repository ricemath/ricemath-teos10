p = 'docs/go.md'
s = open(p).read()
s = s.replace("| `t_freezing_dp` | `TFreezingDp` | K/Pa |\n", "| `t_freezing_dp` | `TFreezingDp` | K/Pa |\n| `t_freezing_air`; `ct_freezing_air` | `TFreezingAir`; `CtFreezingAir` | °C |\n")
s = s.replace("Not in this language: `t_freezing_air`, `ct_freezing_air` — native ports remain to be added.", "`TFreezingAir(sa, p, saturationFraction)` and `CtFreezingAir(...)` take sa in g/kg, p in dbar and a fraction from 0 to 1, and return °C. They return `InvalidInputError` for a bad input, checked in that order. Example: `TFreezingAir(35.16504, 0, 1)` gives `-1.9210143154412254`. In the Go package the f64 result can differ from the Rust result by about 1e-13 K, because `TFreezing` has no two-component ice term.")
open(p, 'w').write(s)
p = 'go/README.md'
s = open(p).read()
s = s.replace("| `TFreezingDp` | Rust name `t_freezing_dp`; result unit: K/Pa |\n", "| `TFreezingDp` | Rust name `t_freezing_dp`; result unit: K/Pa |\n| `TFreezingAir` | Rust name `t_freezing_air`; result unit: °C |\n| `CtFreezingAir` | Rust name `ct_freezing_air`; result unit: °C |\n")
open(p, 'w').write(s)
p = 'docs/expansion/x63-air-saturated-freezing-corre.md'
s = open(p).read()
s += "\n## Language update 2026-12-23\n\nNative Go now has `TFreezingAir` and `CtFreezingAir` (`go/freezing_air.go`); its test reads `tests/data/freezing_air.tsv` and `freezing_air_f32.tsv` in place.\n"
open(p, 'w').write(s)
p = 'CHANGELOG.md'
s = open(p).read()
s = s.replace("## Unreleased\n\n", "## Unreleased\n\n- Add native Go `TFreezingAir` and `CtFreezingAir` (air-saturated freezing temperature).\n", 1)
open(p, 'w').write(s)
