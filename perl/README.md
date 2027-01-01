# Math::RiceMath::Teos10

Math::RiceMath::Teos10 calculates TEOS-10 seawater and ice properties.
It binds the ricemath-teos10 C library through FFI::Platypus.

## Install

```sh
cpanm Math::RiceMath::Teos10
```

The module needs the C library. Download a prebuilt archive from
<https://github.com/ricemath/ricemath-teos10/releases>.
Then set `RICEMATH_TEOS10_LIB` to the library file.
The file is `libricemath_teos10_capi.so` on Linux,
`libricemath_teos10_capi.dylib` on macOS and `ricemath_teos10_capi.dll` on Windows.

```sh
export RICEMATH_TEOS10_LIB=/path/to/libricemath_teos10_capi.so
```

## Example

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Teos10 qw(sa_from_sp rho_t);

my $sa = sa_from_sp( 35, 0 );
printf "Density: %.6f kg/m^3\n", rho_t( $sa, 10, 1000 );
```

## More

See [docs/perl.md](https://github.com/ricemath/ricemath-teos10/blob/HEAD/docs/perl.md).

Licence: MIT OR Apache-2.0.

## Freezing with dissolved air

### t_freezing_air

Plain call: `t_freezing_air(sa, p, 1.0)`.

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

Invalid input throws `InvalidInput`; undefined results throw `NoValue`; failed iteration throws `NoConvergence`.

Options: pass any fraction from 0 to 1. `t_freezing_air_f32` computes in single precision.

| Function | C export |
|---|---|
| `t_freezing_air` | `rm_teos10_t_freezing_air` |
| `t_freezing_air_f32` | `rm_teos10_t_freezing_air_f32` |

```perl
use Math::RiceMath::Teos10 qw(t_freezing_air);
printf "%.12f\n", t_freezing_air(35.16504, 0, 1);
```

```text
-1.921014315441
```

### ct_freezing_air

Plain call: `ct_freezing_air(sa, p, 1.0)`.

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

Invalid input throws `InvalidInput`; undefined results throw `NoValue`; failed iteration throws `NoConvergence`.

Options: pass any fraction from 0 to 1. `ct_freezing_air_f32` computes in single precision.

| Function | C export |
|---|---|
| `ct_freezing_air` | `rm_teos10_ct_freezing_air` |
| `ct_freezing_air_f32` | `rm_teos10_ct_freezing_air_f32` |

```perl
use Math::RiceMath::Teos10 qw(ct_freezing_air);
printf "%.12f\n", ct_freezing_air(35.16504, 0, 1);
```

```text
-1.918431173806
```


## Bulk calls and statistics

Use `Math::RiceMath::Teos10::Bulk` for plain f64 columns of functions in the C bulk registry. Nothing is exported by default.

| Function | Meaning |
| --- | --- |
| `function_id(name)` | C bulk function id; -1 for an unknown name |
| `input_count(id)` | Number of input columns; -1 for an unknown id |
| `output_count(id)` | Number of result columns; -1 for an unknown id |
| `stats_size()` | Size in bytes of the C statistics structure |
| `call_stats(id_or_name, columns, options)` | Run columns and return `{outputs, status, stats}` |
| `stats_merge(dst, other)` | Merge compatible statistics into `dst` and return it |
| `summary_merge(dst, other)` | Return a merged summary hash without changing either input |

```perl
use Math::RiceMath::Teos10::Bulk qw(call_stats);
my $result = call_stats('rho', [[35, 36], [10, 10], [1000, 1000]],
    {limits => [1025], histogram => [1000, 1100, 10]});
my $summary = $result->{stats}->summary;
```

Inputs and outputs are arrays of column array references. Each input column has the same
length. Each failed row has a nonzero `status` and NaN outputs; it is counted in `failed`
and omitted from the other statistics. A call error throws an exception with the C status.
Statistics describe the results, not input uncertainty. There is no uncertain form.

The options hash accepts `limits` (thresholds), `histogram` (`[low, high, bins]`), `groups`
(group ids for the whole file), `first_row` (default 0), `stats` (continue a prior object),
and `values => 0` (omit stored output and status columns). A statistics object provides
`summary`, `limits`, `histogram`, `groups` and `first_row` methods. Summary fields are
`count`, `failed`, `mean`, `m2`, `min_row`, `min_value`, `max_row`, `max_value`;
variance is `m2 / (count - 1)` when count exceeds 1. Empty summaries have no valid extrema.
Limits contain `limit`, `below`, `at_or_above`; a histogram contains `low`, `high`,
`counts`, `below`, `above`; groups contain summary hashes. Row numbers continue across
calls. Merges reject incompatible shapes before changing the destination. The C library
performs all statistics and merges, and the Perl object keeps its C buffers alive.
