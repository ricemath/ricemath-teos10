# ricemath-teos10

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

## In plain words

ricemath-teos10 computes the physical properties of seawater, such as its density, the speed of sound in it and its freezing point. You give it the salinity, the temperature and the pressure (the depth) of the water, and it follows the international standard [TEOS-10](https://en.wikipedia.org/wiki/TEOS-10).

**What you can do with it:**

- Find how heavy the water is at a depth: [rho_t](#rho_t) for a thermometer temperature, [rho](#rho) for Conservative Temperature, [sigma0](#sigma0) for the density anomaly at the surface.
- Find how fast sound travels in the water: [sound_speed_t](#sound_speed_t) and [sound_speed](#sound_speed).
- Change one kind of temperature into another: [pt0_from_t](#pt0_from_t), [ct_from_t](#ct_from_t) and [t_from_ct](#t_from_ct).
- Change one kind of salinity into another: [sa_from_sp](#sa_from_sp), [sr_from_sp](#sr_from_sp) and their inverses.
- Find how much heat the water holds: [enthalpy_t](#enthalpy_t), [cp_t](#cp_t) and [entropy_t](#entropy_t).
- Find the temperature at which seawater starts to freeze, and the density of ice: [t_freezing](#t_freezing), [t_freezing_air](#t_freezing_air) and [rho_ice](#rho_ice).
- Check if the layers of the water are stable: [n_squared](#n_squared) for two points and [n_squared_profile](#n_squared_profile) for a whole cast.
- Get any other property from the Gibbs function: [gibbs](#gibbs).
- Know how much a result can vary when the inputs are measured: in JavaScript, Perl, and MATLAB and Octave, give a number as `value` and `std_dev` (a scalar struct in MATLAB) and the same function also gives the standard deviation and the gradient. Plain calls do not change.

**Who uses it:**

- Physical oceanographers track water masses and the heat content of the ocean from ship and float data.
- Sonar engineers need the <abbr title="How fast a sound wave moves, in metres per second.">speed of sound</abbr> at depth to predict how sound travels in the sea.
- Ship and offshore designers need the density of seawater to find the buoyancy of hulls and platforms.
- Ocean modellers and climate scientists need the same formulas in every model, so that the heat and the salt add up.
- Polar scientists need the freezing point of seawater and the density of ice to know when sea ice forms and how it floats.

**Main topics:**

- [TEOS-10](https://en.wikipedia.org/wiki/TEOS-10): the 2010 standard for seawater. This library follows it.
- [Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy): one formula from which all other properties follow by taking rates of change.
- [Seawater density](https://en.wikipedia.org/wiki/Density) and [thermal expansion](https://en.wikipedia.org/wiki/Thermal_expansion): how heavy the water is and how it reacts to heat, salt and pressure.
- [Salinity](https://en.wikipedia.org/wiki/Salinity): how much salt the water holds, in three kinds (Practical, Reference and Absolute).
- [Potential temperature](https://en.wikipedia.org/wiki/Potential_temperature): the temperature of water that you move to another pressure without heat exchange. Conservative Temperature is a close relative that follows heat content.
- [Speed of sound](https://en.wikipedia.org/wiki/Speed_of_sound) and [compressibility](https://en.wikipedia.org/wiki/Compressibility): how fast sound travels, and how much the water shrinks when you squeeze it.
- [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy), [entropy](https://en.wikipedia.org/wiki/Entropy) and [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity): how much heat and energy the water holds.
- [Chemical potential](https://en.wikipedia.org/wiki/Chemical_potential): how strongly the salt and the water drive changes of salinity.
- [Freezing-point depression](https://en.wikipedia.org/wiki/Freezing-point_depression) and [ice Ih](https://en.wikipedia.org/wiki/Ice_Ih): the temperature at which seawater freezes, and the properties of ice.
- [Buoyancy frequency](https://en.wikipedia.org/wiki/Brunt%E2%80%93V%C3%A4is%C3%A4l%C3%A4_frequency): how strongly layers of water resist mixing up and down.

**Worked example.** Water has a Practical Salinity of 35, a thermometer temperature of 10 degrees C and a sea pressure of 1000 dbar. The results below are the same in every language of the library.

```text
sa      = sa_from_sp(35.0, 0.0)       ->  35.16504         g/kg
ct      = ct_from_t(sa, 10.0, 1000.0) ->  9.86901688173201 degrees C
density = rho(sa, ct, 1000.0)       ->  1031.43276276798 kg/m^3
```

One cubic metre of this water weighs about 1031 kg.

## Words to know

- **[TEOS-10](https://en.wikipedia.org/wiki/TEOS-10)**: The international standard for the properties of seawater, from 2010.
- **[Gibbs function](https://en.wikipedia.org/wiki/Gibbs_free_energy)**: One formula for seawater from which all other properties follow by taking rates of change (<abbr title="A rate of change: how fast one quantity changes when you change another.">derivatives</abbr>).
- **[Absolute Salinity](https://en.wikipedia.org/wiki/Salinity) (`sa`)**: The mass of dissolved salt in 1 kg of seawater, in g/kg.
- **[Practical Salinity](https://en.wikipedia.org/wiki/Salinity) (`sp`)**: The salinity that an instrument gets from the electrical conductivity of the water. It has no unit.
- **Reference Salinity (`sr`)**: Practical Salinity changed into g/kg with a fixed factor.
- **Absolute Salinity Anomaly (`delta_sa`)**: The small difference between Absolute Salinity and Reference Salinity at one place in the ocean.
- **[In-situ temperature](https://en.wikipedia.org/wiki/International_Temperature_Scale_of_1990) (`t`)**: The temperature that a thermometer shows in the water, in degrees C (ITS-90). "In situ" means "in the place".
- **[Potential temperature](https://en.wikipedia.org/wiki/Potential_temperature) (`pt`)**: The temperature that the water would have if you moved it to the surface without heat exchange.
- **Conservative Temperature (`ct`)**: A temperature that measures the heat content of the water, in degrees C.
- **Sea pressure (`p`)**: The water pressure above the air pressure at the surface, in <abbr title="Decibar: one tenth of a bar. 10 dbar is about 10 m of water depth.">dbar</abbr>. 10 dbar is about 10 m of depth.
- **[Specific volume](https://en.wikipedia.org/wiki/Specific_volume)**: The space that 1 kg of the water fills, in m^3/kg.
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy)**: The heat content of the water, in J/kg.
- **[Entropy](https://en.wikipedia.org/wiki/Entropy)**: A measure of the heat that the water cannot turn into work.
- **[Buoyancy frequency](https://en.wikipedia.org/wiki/Brunt%E2%80%93V%C3%A4is%C3%A4l%C3%A4_frequency)**: A measure of how strongly the layers of water resist mixing up and down.
- **[Newton search](https://en.wikipedia.org/wiki/Newton%27s_method)**: A method that finds a number by trying better and better guesses.
- **[dbar](https://en.wikipedia.org/wiki/Bar_%28unit%29)**: A unit of pressure: one tenth of a bar.
- **[Chemical potential](https://en.wikipedia.org/wiki/Chemical_potential)**: How much the Gibbs energy of the water changes when you add a little more of one part of it.
- **[Isentropic](https://en.wikipedia.org/wiki/Isentropic_process)**: With no heat exchange and no change of entropy. Sound waves squeeze water in this way.
- **[Isothermal](https://en.wikipedia.org/wiki/Isothermal_process)**: At a constant temperature.
- **[Compressibility](https://en.wikipedia.org/wiki/Compressibility)**: The fraction by which the volume shrinks when the pressure rises by 1 Pa.
- **[Ice Ih](https://en.wikipedia.org/wiki/Ice_Ih)**: The common kind of ice in nature.
- **<abbr title="Haline means: about salt.">Haline</abbr>**: Of salt. The haline contraction coefficient tells how much the water shrinks when you add salt.

## How the parts fit together

- **Salinity** ([sr_from_sp](#sr_from_sp), [sp_from_sr](#sp_from_sr), [sa_from_sp](#sa_from_sp), [sp_from_sa](#sp_from_sa)): turn the reading of an instrument into Absolute Salinity `sa`. Almost every other function needs `sa`.
- **Temperature** ([pt_from_t](#pt_from_t), [pt0_from_t](#pt0_from_t), [pot_enthalpy_from_pt](#pot_enthalpy_from_pt), [ct_from_pt](#ct_from_pt), [pt_from_ct](#pt_from_ct), [ct_from_t](#ct_from_t), [t_from_ct](#t_from_ct)): move between thermometer temperature, potential temperature and Conservative Temperature.
- **Gibbs function** ([gibbs](#gibbs)): the one formula under the property groups. You rarely call it yourself.
- **Properties from thermometer temperature**: density, sound and compressibility ([rho_t](#rho_t) and its neighbours) and heat and energy ([entropy_t](#entropy_t), [enthalpy_t](#enthalpy_t), [internal_energy_t](#internal_energy_t), [cp_t](#cp_t)).
- **Properties from Conservative Temperature** ([rho](#rho), [specvol](#specvol), [alpha](#alpha), [beta](#beta), [sound_speed](#sound_speed), [sigma0](#sigma0)): the same idea as the density group, with another temperature as input. Use them when your data come as `ct`.
- **Chemical potential** ([chem_potential_water_t](#chem_potential_water_t), [chem_potential_relative_t](#chem_potential_relative_t), [dilution_coefficient_t](#dilution_coefficient_t)): salt-and-water balance, from the thermometer temperature.
- **Ice and freezing** ([gibbs_ice](#gibbs_ice), [rho_ice](#rho_ice), [t_freezing](#t_freezing), [ct_freezing](#ct_freezing), [t_freezing_air](#t_freezing_air), [ct_freezing_air](#ct_freezing_air)): freezing uses the Gibbs energy of ice and of seawater.
- **Stability** ([n_squared](#n_squared), [n_squared_profile](#n_squared_profile)): built on [rho](#rho), [alpha](#alpha) and [beta](#beta), so it takes Conservative Temperature.

The usual order of calls: first convert the salinity (`sa_from_sp`), then convert the temperature (`ct_from_t` if the next function wants `ct`), then call the property that you need. When both a thermometer form and a Conservative form exist, such as [rho_t](#rho_t) and [rho](#rho), pick the one that matches the temperature that you hold.

![A map of the function groups of ricemath-teos10: salinity and temperature conversions feed the Gibbs function, and the property groups read from it.](../images/teos10-function-map.svg)

![The three kinds of temperature and the functions that change one into another: in-situ t, potential temperature pt and Conservative Temperature ct.](../images/teos10-temperature-conversions.svg)

![A parcel of water at depth is moved up to the surface without heat exchange; the temperature that it then has is the potential temperature. Illustration, not to scale.](../images/teos10-potential-temperature.svg)

![Stable layers have heavy water below light water and a positive N squared; unstable layers have heavy water above and a negative N squared. Illustration, not to scale.](../images/teos10-stable-layers.svg)

**Number types.** Each function `name` takes `f64`. Its generic `T` also lets the same name take `f32` and compute in `f32`; there is no separate `name_f32` function. `name_u` takes measured numbers, a value with its standard deviation, and returns an uncertain result. `name_ratio` takes integers (`i32`, `u32`, `i64`, `u64`) and exact ratios (a `Fraction` or a pair of `i64`), and rounds its one result to `f64` one time. That result is exact only when the true value is a number that `f64` holds. A 64-bit integer that `f64` cannot hold is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of which number types each function takes.

Examples, with their output:

- `f64`: `rho_t(35.0_f64, 10.0, 1000.0)` gives `Ok(1031.305621388466)`.
- `f32`: `rho_t(35.0_f32, 10.0_f32, 1000.0_f32)` gives `Ok(1031.3053)`.
- ratio: `rho_t_ratio(35_i32, 10_i32, 1000_i32)` gives `Ok(1031.305621388466)`.
- measured: `rho_t_u(Measured::new(35.0_f64, 0.1), Measured::exact(10.0), Measured::exact(1000.0))` gives `Ok(Uncertain { value: 1031.305621388466, std_dev: 0.07703464790692385, warning: None })`.

## Bulk calls

A bulk call runs one function for all rows of a column, in Rust (`call_batch`), in C
(`rm_teos10_bulk_call`), in Python (`call_batch`, `call_array`), in R (`teos10_bulk`), in MATLAB
(`ricemath_teos10_bulk`), in Go (`Bulk`), in JavaScript (wasm, `bulk`), in Java (`Bulk.call`), in C# (`Bulk.Call`) in Fortran (`teos10_bulk`) and in Perl (`Math::RiceMath::Teos10::Bulk::call_stats`).
Each row uses the plain function of the same name, so a bulk call has no formula of its own. Its sources are the sources
of that function: read the "Sources" line of the function below. A function whose sources are
not read yet is on `docs/bulk-citation-gaps.txt`. A bad row gives NaN and a status that is not 0.
See [the bulk guide](../guide/bulk-data.md) (`docs/guide/bulk-data.md`) and [the speed measurements](../benchmarks.md).

### call_batch_stats

`call_batch_stats(function, inputs, rows, output, row_status, first_row, stats)` (Rust) runs the
bulk call and fills a `BulkStatistics` in the same pass: a summary (count, failed rows, mean,
standard deviation, smallest and largest value with their row), counts below and above limits, a
histogram and a summary for each group. `output` and `row_status` can be `None`: the call then
keeps its rows in a small buffer on the stack and allocates nothing. `first_row` is the row number
of the first row in the whole file, so a file in chunks keeps the row numbers and the same
statistics continue over the chunks; two `BulkStatistics` filled apart (for example by four
threads) join with `RunningSummary::merge`. A failed row is counted and left out of the other
statistics. The statistics describe the results of the formula, not the uncertainty of the inputs.
A percentile from a histogram is a range between two bin edges.

The same statistics are in the other languages, calculated by the library and never in the slow language: R (`teos10_bulk` with `stats`, `teos10_bulk_merge`), MATLAB (`ricemath_teos10_bulk_stats`, `ricemath_teos10_bulk_merge`), Go (`cgo.BulkWithStats`, `Merge`), JavaScript (wasm: the options object of `bulk`, `mergeBulkStatistics`), Java (`Bulk.callWithStats`, `merge`), C# (`Bulk.Call` with `statistics`, `Merge`) and Fortran (the optional argument `stats` of `teos10_bulk`, `teos10_bulk_stats_merge`). A call with no statistics works as before. Perl exposes `call_stats`, `stats_merge`, `summary_merge`, `function_id`, `input_count`, `output_count` and `stats_size` in `Math::RiceMath::Teos10::Bulk`; see [the Perl README](../../perl/README.md#bulk-calls-and-statistics). Ada, COBOL and Excel list these names as missing.

In R, `teos10_bulk_output_count(name)` gives the output column count for a bulk function
or `-1L` for an unknown name. `teos10_bulk_summary_merge(a, b)` joins the `$summary` lists
of two bulk results, preserving their row numbers and leaving both inputs unchanged.

**Uncertainty:** this call takes plain numbers only and has no uncertain form. Each row uses the plain function, so a row near a limit of that function (`near_limit`) is not flagged here; there is no corner or jump that the statistics add.

Sources: Welford, B. P. (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022 (the
update of the mean and of the sum of squares; locator missing, not read); Chan, T. F., Golub, G. H.
and LeVeque, R. J. (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115
(the merge of two parts; locator missing, not read).

### call_batch and call_array with statistics (Python)

`call_batch(function, inputs, outputs, status, **statistics)` and `call_array(name, inputs, **statistics)` (Python) take the optional keywords `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=[...]`, `values=False`, `first_row=n` and `stats=`. They call `rm_teos10_bulk_call_stats`, so the library calculates the statistics in the same pass, never in a Python loop. `call_batch` returns a `BulkStatistics` object and `call_array` returns `(results, status, stats)`; with `values=False` no result array is made (`call_array` returns `(None, None, stats)`). The object has the fields `summary` (count, failed, mean, variance, std_dev, smallest and largest value with their rows), `limits`, `histogram` and `groups`, and the method `merge` for parts filled apart (for example by four threads). With no statistics keyword the return value is the same as before. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out of the other statistics. A percentile from a histogram is a range between two bin edges.

**Uncertainty:** this call takes plain numbers only and has no uncertain form. Each row uses the plain function, so a row near a limit of that function (`near_limit`) is not flagged here; there is no corner or jump that the statistics add.

Sources: Welford, B. P. (1962), doi:10.1080/00401706.1962.10490022 (locator missing, not read); Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), doi:10.1080/00031305.1983.10483115 (the merge of two parts; locator missing, not read); the same as the Rust `call_batch_stats`.

### rm_teos10_bulk_call_stats

`rm_teos10_bulk_call_stats(function, rows, inputs, n_inputs, outputs, n_outputs, status, stats)` (C)
is the C form of `call_batch_stats`. It is a second function: `rm_teos10_bulk_call` does not change.
`stats` points to an `rm_teos10_bulk_stats` structure whose first field is its own size (set it to
`rm_teos10_bulk_stats_size()`), so the structure can grow later. `stats` NULL gives the result bits of
`rm_teos10_bulk_call`. The structure holds the same parts as the Rust form: a summary (count, failed
rows, mean, sum of squares for the standard deviation, smallest and largest value with their row),
counts below and above each limit, a histogram and a summary for each group. `first_row` is the row
number of the first row in the whole file; the call adds its rows to it, so a file in chunks keeps
the row numbers. `outputs` and `status` can be NULL when only statistics are wanted. A size that is
too small or unknown gives error code 10, and the call reads nothing past the size field. A failed row
is counted and left out of the other statistics. The statistics describe the results of the formula,
not the uncertainty of the inputs. A percentile from a histogram is a range between two bin edges.

**Uncertainty:** this call takes plain numbers only and has no uncertain form. Each row uses the plain function, so a row near a limit of that function (`near_limit`) is not flagged here; there is no corner or jump that the statistics add.

Sources: the same as `call_batch_stats` (the Rust rustdoc `# References` part): Welford, B. P. (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022 (the update of the mean and of the sum of squares; locator missing, not read); Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115 (the merge of two parts; locator missing, not read).

The number of bulk result columns is available as `teos10_bulk_output_count(name)` in Fortran,
`teos10cgo.OutputCount(name)` in Go, and `Bulk.outputCount(name)` in Java. An unknown name gives -1.

Standalone summaries merge as `BulkSummary.Merge(other)` in C#, `BulkSummary.Merge(other)` in the
Go `cgo` package, `BulkStatistics.Summary.merge(other)` in Java, and
`ricemath_teos10_summary_merge(a, b)` in MATLAB and Octave. The Go method updates its receiver;
the other forms return a new summary. Each uses the C library.

### rm_teos10_bulk_stats_merge

`rm_teos10_bulk_stats_merge(dst, other)` (C) adds the statistics `other` to `dst`, for two parts filled apart (for example by four threads). It checks the size field of both structures and answers 10 when a size is too small or unknown; it answers 11 when the limits, the histogram edges and bins or the number of groups differ. Nothing changes on an error. The count, the failed count, the smallest and the largest value (a tie goes to the smaller row) are those of one call over all rows; the last bits of the mean and the sum of squares can differ. `rm_teos10_bulk_summary_merge(dst, other)` merges two summaries.

**Uncertainty:** this call takes plain numbers only and has no uncertain form. Each row uses the plain function, so a row near a limit of that function (`near_limit`) is not flagged here; there is no corner or jump that the statistics add.

Sources: the same as `call_batch_stats`: Welford, B. P. (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022 (locator missing, not read); Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115 (the pairwise merge of two parts; locator missing, not read).

## Gibbs function

The Gibbs function is the one formula that all other seawater properties come from.

### gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**It fails when:** `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

**Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

**More detail:** The [Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) `g` is one function of salinity, temperature and pressure. Every other property in this library is `g` or a derivative of `g`. The numbers `ns`, `nt` and `np` say how often to differentiate: `gibbs(0, 0, 1, sa, t, p)` is the specific volume, and minus `gibbs(0, 1, 0, sa, t, p)` is the entropy. A pressure derivative is per Pa, although `p` is in dbar. TEOS-10 builds `g` from a pure-water part and a saline part (IAPWS-08). Example: `gibbs(0, 1, 0, 35.0, 10.0, 0.0)` is -143.466207246708.

**How it fits:** Call it only for a property that has no function of its own. [specvol_t](#specvol_t), [entropy_t](#entropy_t) and [rho_t](#rho_t) are already written for you.

**Uncertainty:** `gibbs_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### gibbs_u

**In plain words:** Gives the Gibbs energy of seawater for inputs that come with a spread, and gives the spread of the result. Use it when each input is a measured number.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change. Whole numbers, as in `gibbs`.
- `sa`, `t`, `p`: each a measured number (a value and a standard deviation, 0 or more). The units are those of `gibbs`.

**Result:** The same value as `gibbs`, with its standard deviation. A warning near_limit shows when a value is within 2 standard deviations of the edge of its range.

**It fails when:** a standard deviation is negative, infinite or not a number; or `gibbs` fails for the values.

**Method:** It adds the exact partial rates of change of the Gibbs polynomial, each times its standard deviation.

**More detail:** The result has the same bits as `gibbs`. A standard deviation of 0 is an exact input.

**How it fits:** [gibbs_propagate](#gibbs_propagate) is the lower-level form with arrays and a correlation matrix.

### gibbs_propagate

**In plain words:** Gives the Gibbs energy of seawater, the spread of the result and the full gradient, from arrays of values and standard deviations.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change. Whole numbers.
- values and standard deviations of `sa`, `t`, `p`, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `gibbs_u` and the partial rate of change for each input.

**It fails when:** a standard deviation is negative, infinite or not a number; the matrix is not valid; or `gibbs` fails for the values.

**Method:** It sums g[i] g[j] u[i] u[j] r[i][j] over the inputs and takes the square root.

**More detail:** The gradient also holds the rate of change for an exact input.

**How it fits:** [gibbs_u](#gibbs_u) is the same call with one measured number for each input.

Each function section below ends with a line on its uncertain form. The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

## Numbers with a spread in Excel

The Excel XLL has the `_U` form of 66 functions, for example `TEOS10.RHO_T_U`. Each real input is followed by its standard deviation. The result has the columns value, std_dev and note, one row for each output. A function that takes a callback is not in the XLL. See [docs/excel-xll.md](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel-xll.md).

The Excel add-in has the `_U` form of 60 functions, for example `TEOS10.RHO_T_U`. Each real input is followed by its standard deviation, and the result has the columns value, std_dev and note. See [docs/excel.md](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md).

The Office add-in also provides `TEOS10.INTERNAL_ENERGY(sa, ct, p)` (J/kg) and
`TEOS10.KAPPA(sa, ct, p)` (1/Pa), using Conservative Temperature. Their uncertainty
forms require CT gradient entries that the WebAssembly dispatcher does not expose;
composing measured temperature calls would lose input correlations. The
[Office add-in README](https://github.com/ricemath/ricemath-teos10/blob/main/excel/README.md)
and [language coverage table](https://github.com/ricemath/ricemath-teos10/blob/main/docs/language-coverage.md)
explain these and the native C bulk utility exclusions.

## Numbers with a spread: Conservative Temperature group

Each function below has a `_u` form (one measured number for each input) and a `_propagate` form (arrays, a correlation matrix and the gradient). The value has the same bits as the plain call.

- `rho_u`, `specvol_u`, `alpha_u`, `beta_u`, `sound_speed_u`, `sigma0_u` to `sigma4_u`, `enthalpy_u`, `internal_energy_u`, `ct_from_enthalpy_u`: one result with its standard deviation.
- `ct_first_derivatives_u`, `ct_first_derivatives_wrt_t_u`, `pt_first_derivatives_u`: one result for each output; an output with no finite slope is unavailable and the others stay normal.
- Warning near_limit: shown when `sa` or `p` (or `h` for `ct_from_enthalpy_u`) is within 2 standard deviations of 0.
- Unavailable: at `sa = 0` the slope with respect to `sa` is infinite, so a result is unavailable when `sa` has a standard deviation above 0. The first output of the derivative functions is unavailable at `sa = 0`.

## Numbers with a spread: in-situ temperature group

Each function below has a `_u` form (one measured number for each input, in the order of the plain call) and a `_propagate` form (arrays, a correlation matrix and the gradient). The value has the same bits as the plain call.

- `chem_potential_water_t_u`, `chem_potential_relative_t_u`, `dilution_coefficient_t_u`, `rho_t_u`, `specvol_t_u`, `alpha_wrt_t_u`, `beta_const_t_u`, `kappa_t_u`, `kappa_const_t_u`, `sound_speed_t_u`, `entropy_t_u`, `enthalpy_t_u`, `internal_energy_t_u`, `cp_t_u`: one result with its standard deviation, in the unit of the plain result. The inputs are `sa`, `t`, `p`.
- Warning near_limit: shown when `sa` or `p` is within 2 standard deviations of 0. The temperature `t` has no limit.
- Corner and jump: none. These functions have no seam inside their range.
- Unavailable: at `sa = 0` the slope with respect to `sa` is infinite, so the result is an error when `sa` has a standard deviation above 0 (the `_propagate` form gives the error at `sa = 0` also for exact inputs). `chem_potential_relative_t_u`, `dilution_coefficient_t_u` and `beta_const_t_u` give the plain error at `sa = 0`.

## Numbers with a spread: freezing, frazil, air, geostrophy and stability group

Each function below has a `_u` form (one measured number for each input) and a `_propagate` form (arrays, a correlation matrix and the gradient). The value has the same bits as the plain call.

- `sa_freezing_from_ct_u`, `pressure_freezing_ct_u`, `pot_enthalpy_ice_freezing_u`, `t_freezing_air_u`, `ct_freezing_air_u`, `coriolis_u`, `geostrophic_velocity_u`, `n_squared_u`, `turner_angle_u`, `stability_ratio_u`, `grav_u`: one result with its standard deviation.
- `frazil_ratios_adiabatic_u`, `frazil_properties_u`, `frazil_properties_potential_u`: one result for each of the three outputs.
- Warning near_limit: shown when an input is within 2 standard deviations of its limit (`sa`, `p`, `distance`, `grav` at 0; `lat` at 90 degrees; `z` at 0; `w_ih` and the saturation fraction at 1 or 0).
- Corner: the clamp of `sa_freezing_from_ct_u` and `pressure_freezing_ct_u` at 0, the regime change of the frazil functions at the freezing enthalpy, and the saturation fraction 0 give the result with the warning near_limit.
- Unavailable: `turner_angle_u` has no single slope within 2 standard deviations of the point where both density terms are 0, so it is an error there. At `sa = 0` the slope with respect to `sa` is infinite for the freezing functions.

## Added to the language folders

These functions of the C library are in the Python, Perl and Excel folders. Inputs and results are plain numbers. A result with several values is a tuple in Python and an array reference in Perl. Each page gives its error rule: an input that is not a finite number, or is outside its limit, is an invalid input and names its field.

### enthalpy_ice

**In plain words:** The specific enthalpy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.enthalpy_ice(-10.0, 100.0)` gives `-352914.1648305413`.


**In COBOL:** `CALL "rm_teos10_enthalpy_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ENTHALPY-ICE-U`, using `rm_teos10_enthalpy_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#enthalpy_ice).
### entropy_ice

**In plain words:** The specific entropy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_ice(-10.0, 100.0)` gives `-1297.7754874001123`.


**In COBOL:** `CALL "rm_teos10_entropy_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ENTROPY-ICE-U`, using `rm_teos10_entropy_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#entropy_ice).
### internal_energy_ice

**In plain words:** The specific internal energy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.internal_energy_ice(-10.0, 100.0)` gives `-354113.5095531509`.

### cp_ice

**In plain words:** The isobaric heat capacity of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.cp_ice(-10.0, 100.0)` gives `2022.945436767887`.


**In COBOL:** `CALL "rm_teos10_cp_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CP-ICE-U`, using `rm_teos10_cp_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#cp_ice).
### specvol_ice

**In plain words:** The specific volume of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** m^3/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.specvol_ice(-10.0, 100.0)` gives `0.0010890016322244482`.

### alpha_wrt_t_ice

**In plain words:** The thermal expansion coefficient of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.alpha_wrt_t_ice(-10.0, 100.0)` gives `0.00015471477117556587`.


**In COBOL:** `CALL "rm_teos10_alpha_wrt_t_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ALPHA-WRT-T-ICE-U`, using `rm_teos10_alpha_wrt_t_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#alpha_wrt_t_ice).
### kappa_t_ice

**In plain words:** The isothermal compressibility of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.kappa_t_ice(-10.0, 100.0)` gives `1.1595089012802497e-10`.

### kappa_ice

**In plain words:** The isentropic compressibility of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.kappa_ice(-10.0, 100.0)` gives `1.1256001892064586e-10`.

### pt0_from_t_ice

**In plain words:** The potential temperature of ice at zero sea pressure.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt0_from_t_ice(-10.0, 100.0)` gives `-10.021928913819735`.

### sound_speed_ice

**In plain words:** The speed of sound in ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** m/s.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sound_speed_ice(-10.0, 100.0)` gives `3110.442566570281`.

### adiabatic_lapse_rate_ice

**In plain words:** The adiabatic lapse rate of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** K/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.adiabatic_lapse_rate_ice(-10.0, 100.0)` gives `2.1916919642606466e-08`.


**In COBOL:** `CALL "rm_teos10_adiabatic_lapse_rate_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ADIABATIC-LAPSE-RATE-ICE-U`, using `rm_teos10_adiabatic_lapse_rate_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#adiabatic_lapse_rate_ice).
### pressure_coefficient_ice

**In plain words:** The pressure coefficient of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** Pa/K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pressure_coefficient_ice(-10.0, 100.0)` gives `1334312.923382826`.

### helmholtz_energy_ice

**In plain words:** The Helmholtz energy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.helmholtz_energy_ice(-10.0, 100.0)` gives `-12603.89004381138`.

### chem_potential_water_ice

**In plain words:** The chemical potential of water in ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.chem_potential_water_ice(-10.0, 100.0)` gives `-11404.54532120179`.


**In COBOL:** `CALL "rm_teos10_chem_potential_water_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CHEM-POTENTIAL-WATER-ICE-U`, using `rm_teos10_chem_potential_water_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#chem_potential_water_ice).
### pt_from_t_ice

**In plain words:** The potential temperature of ice at a reference pressure.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
- `p_ref`: reference sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_from_t_ice(-10.0, 100.0, 0.0)` gives `-10.021928913819735`.

### t_from_pt0_ice

**In plain words:** The in-situ temperature of ice from its potential temperature at zero sea pressure.

**Inputs:**
- `pt0`: potential temperature at zero sea pressure in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.t_from_pt0_ice(-10.0, 100.0)` gives `-9.978069351425493`.

### sigma1

**In plain words:** The potential density anomaly at 1000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma1(35.0, 10.0)` gives `31.281156245312104`.

### sigma2

**In plain words:** The potential density anomaly at 2000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma2(35.0, 10.0)` gives `35.63890805482765`.

### sigma3

**In plain words:** The potential density anomaly at 3000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma3(35.0, 10.0)` gives `39.900149512706776`.

### sigma4

**In plain words:** The potential density anomaly at 4000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma4(35.0, 10.0)` gives `44.067187441569104`.

### entropy_from_pt

**In plain words:** The specific entropy from potential temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `pt`: potential temperature in degrees C. Finite.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_from_pt(35.0, 10.0)` gives `143.4662072467082`.


**In COBOL:** `CALL "rm_teos10_entropy_from_pt"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ENTROPY-FROM-PT-U`, using `rm_teos10_entropy_from_pt_propagate`; see [the COBOL call forms](../../cobol/README.md#entropy_from_pt).
### entropy_from_ct

**In plain words:** The specific entropy from Conservative Temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_from_ct(35.0, 10.0)` gives `143.56694012765777`.


**In COBOL:** `CALL "rm_teos10_entropy_from_ct"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ENTROPY-FROM-CT-U`, using `rm_teos10_entropy_from_ct_propagate`; see [the COBOL call forms](../../cobol/README.md#entropy_from_ct).
### pt_from_entropy

**In plain words:** The potential temperature from specific entropy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `entropy`: specific entropy in J/(kg K). Finite.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_from_entropy(35.0, 300.0)` gives `21.316732894017516`.

### ct_from_entropy

**In plain words:** The Conservative Temperature from specific entropy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `entropy`: specific entropy in J/(kg K). Finite.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_from_entropy(35.0, 300.0)` gives `21.316560267327095`.


**In COBOL:** `CALL "rm_teos10_ct_from_entropy"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FROM-ENTROPY-U`, using `rm_teos10_ct_from_entropy_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_from_entropy).
### ct_from_enthalpy

**In plain words:** The Conservative Temperature from specific enthalpy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `h`: specific enthalpy in J/kg. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_from_enthalpy(35.0, 40000.0, 100.0)` gives `9.776469045755055`.


**In COBOL:** `CALL "rm_teos10_ct_from_enthalpy"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FROM-ENTHALPY-U`, using `rm_teos10_ct_from_enthalpy_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_from_enthalpy).
### ct_first_derivatives

**In plain words:** The two first derivatives of Conservative Temperature with Absolute Salinity and potential temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `pt`: potential temperature in degrees C. Finite.
**Result:** K per (g/kg) and K per K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_first_derivatives(35.0, 10.0)` gives `(-0.018425761797586742, 0.9997670190831555)`.


**In COBOL:** `CALL "rm_teos10_ct_first_derivatives"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FIRST-DERIVATIVES-U`, using `rm_teos10_ct_first_derivatives_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_first_derivatives).
### pt_first_derivatives

**In plain words:** The two first derivatives of potential temperature with Absolute Salinity and Conservative Temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** K per (g/kg) and K per K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_first_derivatives(35.0, 10.0)` gives `(0.018439599145996948, 1.0002320249445085)`.

### ct_first_derivatives_wrt_t

**In plain words:** The three first derivatives of Conservative Temperature with Absolute Salinity, in-situ temperature and pressure.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** K per (g/kg), K per K and K per Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_first_derivatives_wrt_t(35.0, 10.0, 100.0)` gives `(-0.018554574394478277, 0.9990360999793452, -1.1591780116862879e-08)`.


**In COBOL:** `CALL "rm_teos10_ct_first_derivatives_wrt_t"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FIRST-DERIVATIVES-WRT-T-U`, using `rm_teos10_ct_first_derivatives_wrt_t_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_first_derivatives_wrt_t).
## Temperature

These functions change one kind of temperature into another.

### pt_from_t

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It keeps entropy constant and finds the temperature with a Newton search.

**More detail:** Potential temperature is the temperature the water would have after a slow, [adiabatic](https://en.wikipedia.org/wiki/Adiabatic_process) move to the pressure `p_ref`. No heat flows in such a move, so the entropy of the water stays the same. The function looks for the temperature `x` with `g_t(sa, x, p_ref)` equal to `g_t(sa, t, p)`, which means equal entropy. It solves this with [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) and starts at `t`. Example: water with `sa` = 35.16504 g/kg and `t` = 10 degrees C at 1000 dbar has a potential temperature of 9.87914928453021 degrees C at `p_ref` = 0. See [potential temperature](https://en.wikipedia.org/wiki/Potential_temperature).

**How it fits:** [pt0_from_t](#pt0_from_t) is this function with `p_ref` = 0. [ct_from_t](#ct_from_t) goes one step further to Conservative Temperature.

**Uncertainty:** `pt_from_t_u(sa, t, p, p_ref)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### pt0_from_t

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It calls `pt_from_t` with a reference pressure of 0.

**More detail:** This is the potential temperature for the reference pressure 0, the sea surface. It removes the effect of pressure, so you can compare water from different depths. The function calls [pt_from_t](#pt_from_t) with a reference pressure of 0, so entropy stays constant. Example: `sa` = 35.16504, `t` = 10, `p` = 1000 gives 9.87914928453021 degrees C. The result is a little below `t`, because the water cools when it expands on the way up.

**How it fits:** It is the first step of [ct_from_t](#ct_from_t). Use [pt_from_t](#pt_from_t) when the reference pressure is not 0.

**Uncertainty:** `pt0_from_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### pot_enthalpy_from_pt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

**More detail:** [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy) is the heat content of the water, including the work of the pressure. Potential enthalpy `h0` is the enthalpy at sea pressure 0. The formula is `h0 = g - (273.15 + pt) * g_t`, with `g` and `g_t` taken at `(sa, pt, 0)`. Example: `sa` = 35.16504 and `pt` = 10 give 39878.009331377 J/kg. Divide `h0` by a fixed heat capacity and you get Conservative Temperature.

**How it fits:** [ct_from_pt](#ct_from_pt) divides the result by a fixed heat capacity. [enthalpy_t](#enthalpy_t) gives the enthalpy at the real pressure.

**Uncertainty:** `pot_enthalpy_from_pt_u(sa, pt)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### ct_from_pt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**Method:** It divides the potential enthalpy by a fixed heat capacity.

**More detail:** Conservative Temperature `ct` is the potential enthalpy divided by a fixed heat capacity: `ct = h0 / cp0`, with `cp0` = 3991.86795711963 J/(kg K). It has the unit of a temperature, but it follows the heat content of the water. A change of `ct` times `cp0` is a change of potential enthalpy. Example: `sa` = 35.16504 and `pt` = 10 give 9.98981172717731 degrees C.

**How it fits:** [pot_enthalpy_from_pt](#pot_enthalpy_from_pt) gives the heat content before the division. [pt_from_ct](#pt_from_ct) is the inverse. When you hold the in-situ temperature, use [ct_from_t](#ct_from_t).

**Uncertainty:** `ct_from_pt_u(sa, pt)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### pt_from_ct

**In plain words:** Changes Conservative Temperature into potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

**More detail:** This function is the inverse of [ct_from_pt](#ct_from_pt). It looks for the potential temperature `x` with `h0(sa, x) / cp0` equal to `ct`. [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) does the search: it starts at `ct` and uses the slope `-(273.15 + x) * g_tt / cp0`. Example: `sa` = 35.16504 and `ct` = 10 give 10.0101928895231 degrees C. The result belongs to sea pressure 0.

**How it fits:** [t_from_ct](#t_from_ct) goes on from here to the temperature at a depth. [ct_from_pt](#ct_from_pt) is the inverse.

**Uncertainty:** `pt_from_ct_u(sa, ct)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### ct_from_t

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the potential temperature first, then converts it.

**More detail:** You give the temperature that a thermometer reads at pressure `p`. The function first moves the water to the surface with [pt0_from_t](#pt0_from_t). Then it converts the potential temperature with [ct_from_pt](#ct_from_pt). Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 9.86901688173201 degrees C. Use the result as `ct` in [rho](#rho), [alpha](#alpha), [beta](#beta) and [n_squared](#n_squared).

**How it fits:** Call it first when your data are in-situ temperatures and you need the Conservative Temperature group ([rho](#rho), [specvol](#specvol), [alpha](#alpha), [beta](#beta), [sound_speed](#sound_speed), [sigma0](#sigma0)). [t_from_ct](#t_from_ct) is the inverse.

**Uncertainty:** `ct_from_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### t_from_ct

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

**More detail:** This function is the inverse of [ct_from_t](#ct_from_t). It finds the potential temperature with [pt_from_ct](#pt_from_ct). Then it moves that water from sea pressure 0 to the pressure `p` with [pt_from_t](#pt_from_t). Example: `sa` = 35.16504, `ct` = 10 and `p` = 1000 give 10.131971845233 degrees C. The result is higher than the potential temperature (10.0101928895231), because compression at depth warms the water.

**How it fits:** Each function of the Conservative Temperature group does this step inside. Call it yourself when you want the thermometer temperature.

**Uncertainty:** `t_from_ct_u(sa, ct, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

## Density, sound and compressibility

These functions answer how heavy the water is and how it reacts to heat, salt and pressure. They take in-situ temperature.

### rho_t

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

**More detail:** [Density](https://en.wikipedia.org/wiki/Density) is mass per volume. In TEOS-10 the specific volume is the pressure derivative `g_p` of the Gibbs function, so the density is `1 / g_p`. More salt and more pressure make the water denser. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 1031.43276276798 kg/m^3.

**How it fits:** [specvol_t](#specvol_t) is the inverse. Use [rho](#rho) when your temperature is a Conservative Temperature. [sigma0](#sigma0) gives the density anomaly at the surface.

**Uncertainty:** `rho_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### specvol_t

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the first pressure derivative of the Gibbs function.

**More detail:** [Specific volume](https://en.wikipedia.org/wiki/Specific_volume) is the volume of 1 kg of water. It is the inverse of the density. In TEOS-10 it is the first pressure derivative `g_p` of the Gibbs function. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 0.000969525146085502 m^3/kg, a little less than one litre per kilogram.

**How it fits:** [rho_t](#rho_t) is its inverse. [specvol](#specvol) takes Conservative Temperature.

**Uncertainty:** `specvol_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### alpha_wrt_t

**In plain words:** Tells you how much the water expands when it gets warmer.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

**More detail:** The [thermal expansion](https://en.wikipedia.org/wiki/Thermal_expansion) coefficient is the fraction by which the volume grows when the temperature rises by 1 K. The salinity and the pressure stay the same. In terms of the Gibbs function it is `g_tp / g_p`. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 0.000184079796190368 1/K, so 1 K of warming makes the volume grow by about 0.018 percent.

**How it fits:** [alpha](#alpha) does the same for a change of Conservative Temperature. [beta_const_t](#beta_const_t) is the matching response to salt.

**Uncertainty:** `alpha_wrt_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### beta_const_t

**In plain words:** Tells you how much the water shrinks when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

**More detail:** The haline contraction coefficient is the fraction by which the volume shrinks when 1 g of salt is added to 1 kg of water. (Haline means: about [salt](https://en.wikipedia.org/wiki/Salinity).) The temperature and the pressure stay the same. In terms of the Gibbs function it is `-g_sp / g_p`. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 0.000746910186523466 kg/g. The function needs `sa` above 0, because it uses a salinity derivative.

**How it fits:** [beta](#beta) holds Conservative Temperature fixed instead. [alpha_wrt_t](#alpha_wrt_t) is the matching response to heat.

**Uncertainty:** `beta_const_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### kappa_t

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines three second derivatives of the Gibbs function.

**More detail:** [Compressibility](https://en.wikipedia.org/wiki/Compressibility) is the fraction by which the volume shrinks when the pressure rises by 1 Pa. This function holds the entropy fixed, so no heat flows in or out while you squeeze ([isentropic](https://en.wikipedia.org/wiki/Isentropic_process) process). A sound wave squeezes water in this way, so this value sets the sound speed. The formula is `(g_tp^2 - g_tt * g_pp) / (g_p * g_tt)`. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 4.27396196459297e-10 1/Pa. That is a little less than the isothermal value of [kappa_const_t](#kappa_const_t).

**How it fits:** [kappa_const_t](#kappa_const_t) holds the temperature fixed instead. [sound_speed_t](#sound_speed_t) uses this value together with the density.

**Uncertainty:** `kappa_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### kappa_const_t

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

**More detail:** [Compressibility](https://en.wikipedia.org/wiki/Compressibility) is the fraction by which the volume shrinks when the pressure rises by 1 Pa. This function holds the temperature fixed, so heat can leave the water while you squeeze ([isothermal](https://en.wikipedia.org/wiki/Isothermal_process) process). The formula is `-g_pp / g_p`. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 4.2974311993515e-10 1/Pa. That is a little more than the isentropic value of [kappa_t](#kappa_t).

**How it fits:** [kappa_t](#kappa_t) holds the entropy fixed instead. [specvol_t](#specvol_t) is the volume whose pressure derivative sets the compression.

**Uncertainty:** `kappa_const_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### sound_speed_t

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the specific volume with three second derivatives of the Gibbs function.

**More detail:** [Sound](https://en.wikipedia.org/wiki/Speed_of_sound) is a pressure wave. It moves so fast that heat has no time to flow, so the squeezing is isentropic. The speed is `c = 1 / sqrt(rho * kappa_t)`. In terms of the Gibbs function it is `g_p * sqrt(g_tt / (g_tp^2 - g_tt * g_pp))`. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 1506.13608015083 m/s.

**How it fits:** [kappa_t](#kappa_t) and [rho_t](#rho_t) give the same value through the formula above. [sound_speed](#sound_speed) takes Conservative Temperature.

**Uncertainty:** `sound_speed_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

## Heat and energy

These functions tell you how much energy the water holds.

### entropy_t

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the negative temperature derivative of the Gibbs function.

**More detail:** [Entropy](https://en.wikipedia.org/wiki/Entropy) measures the heat that the water cannot turn into work. In terms of the Gibbs function it is minus the first temperature derivative: `-g_t`. Entropy stays the same when water moves slowly without heat exchange, so [pt_from_t](#pt_from_t) keeps it fixed. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 141.680425662928 J/(kg K).

**How it fits:** [pt_from_t](#pt_from_t) keeps this value fixed. [cp_t](#cp_t) tells how fast the entropy changes with temperature.

**Uncertainty:** `entropy_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### enthalpy_t

**In plain words:** Tells you the heat content of the water at its pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

**More detail:** [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy) is the energy in the water plus the work that the pressure does to make room for it. The formula is `g - T * g_t`, with `T = 273.15 + t` in kelvin. The code sums in f64 and rounds once. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 49111.9981799355 J/kg.

**How it fits:** [internal_energy_t](#internal_energy_t) subtracts the pressure work. [pot_enthalpy_from_pt](#pot_enthalpy_from_pt) is the value at sea pressure 0 that leads to Conservative Temperature.

**Uncertainty:** `enthalpy_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### internal_energy_t

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It subtracts the pressure term from the specific enthalpy.

**More detail:** [Internal energy](https://en.wikipedia.org/wiki/Internal_energy) is the energy that the water stores inside itself. It equals the enthalpy minus the absolute pressure times the specific volume: `g - T * g_t - P * g_p`. Here `T = 273.15 + t` in kelvin and `P = 101325 + 10^4 * p` in Pa, so the pressure term uses the absolute pressure. The code sums in f64 and rounds once, because the terms cancel strongly in f32. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 39318.5095836534 J/kg.

**How it fits:** [enthalpy_t](#enthalpy_t) includes the pressure work. [specvol_t](#specvol_t) gives the volume that the pressure term uses.

**Uncertainty:** `internal_energy_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### cp_t

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

**More detail:** [Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) tells how much heat you must add to warm the water by 1 K. The formula is `-T * g_tt`, with `T = 273.15 + t` in kelvin. It equals `T` times the change of entropy with temperature. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 3963.59219081567 J/(kg K), a little below the fixed `cp0` = 3991.86795711963 of [ct_from_pt](#ct_from_pt).

**How it fits:** [enthalpy_t](#enthalpy_t) changes with temperature at this rate. [entropy_t](#entropy_t) is the entropy whose temperature derivative leads to it.

**Uncertainty:** `cp_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

## Properties from Conservative Temperature

These functions are like the density group, but they take Conservative Temperature. Use them when your data comes as Conservative Temperature.

### rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

**More detail:** [Density](https://en.wikipedia.org/wiki/Density) is mass per volume. This function takes Conservative Temperature, finds the in-situ temperature with [pt_from_ct](#pt_from_ct) and [pt_from_t](#pt_from_t), and then takes `1 / g_p`. Example: `sa` = 35.16504, `ct` = 10 and `p` = 1000 give 1031.4076236406 kg/m^3.

**How it fits:** [rho_t](#rho_t) takes in-situ temperature. [specvol](#specvol) is the inverse. [sigma0](#sigma0) is the same density at the surface minus 1000.

**Uncertainty:** `rho_u(sa, ct, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

**More detail:** [Specific volume](https://en.wikipedia.org/wiki/Specific_volume) is the volume of 1 kg of water. The function finds the in-situ temperature first, then takes the pressure derivative `g_p`. Example: `sa` = 35.16504, `ct` = 10 and `p` = 1000 give 0.000969548776913495 m^3/kg.

**How it fits:** [rho](#rho) is its inverse. [specvol_t](#specvol_t) takes in-situ temperature.

**Uncertainty:** `specvol_u(sa, ct, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

**More detail:** The [thermal expansion](https://en.wikipedia.org/wiki/Thermal_expansion) coefficient is the fraction by which the volume grows when the temperature rises by 1 K. Here the temperature is Conservative Temperature, and the salinity and the pressure stay the same. The code finds the in-situ temperature first. Then it uses `-g_tp * cp0 / (g_p * (273.15 + pt) * g_tt)`, with `pt` the potential temperature. Example: `sa` = 35.16504, `ct` = 10 and `p` = 1000 give 0.000186686894132371 1/K.

**How it fits:** [alpha_wrt_t](#alpha_wrt_t) uses in-situ temperature. [beta](#beta) is the matching response to salt. [n_squared](#n_squared) uses both.

**Uncertainty:** `alpha_u(sa, ct, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

**More detail:** The haline contraction coefficient is the fraction by which the volume shrinks when 1 g of salt is added to 1 kg of water. (Haline means: about [salt](https://en.wikipedia.org/wiki/Salinity).) Here the Conservative Temperature stays the same, so the code adds the small change of in-situ temperature that the salt causes. Example: `sa` = 35.16504, `ct` = 10 and `p` = 1000 give 0.000742959279046906 kg/g. The function needs `sa` above 0.

**How it fits:** [beta_const_t](#beta_const_t) holds the in-situ temperature fixed instead. [alpha](#alpha) is the matching response to heat. [n_squared](#n_squared) uses both.

**Uncertainty:** `beta_u(sa, ct, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### sound_speed

**In plain words:** Tells you how fast sound travels in the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

**More detail:** [Sound](https://en.wikipedia.org/wiki/Speed_of_sound) is a pressure wave. It moves so fast that heat has no time to flow. The function finds the in-situ temperature first. Then it uses `g_p * sqrt(g_tt / (g_tp^2 - g_tt * g_pp))`, the same formula as [sound_speed_t](#sound_speed_t). Example: `sa` = 35.16504, `ct` = 10 and `p` = 1000 give 1506.61116443893 m/s.

**How it fits:** [sound_speed_t](#sound_speed_t) takes in-situ temperature. [t_from_ct](#t_from_ct) gives the temperature that the function uses inside.

**Uncertainty:** `sound_speed_u(sa, ct, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**It fails when:** an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It calls `rho` at pressure 0 and subtracts 1000.

**More detail:** Oceanographers use the density at the surface to see which water floats on which, whatever the depth of the sample. The function calls [rho](#rho) at sea pressure 0 with the same Conservative Temperature and subtracts 1000 kg/m^3. A larger value means heavier water. Example: `sa` = 35.16504 and `ct` = 10 give 26.9523658470464 kg/m^3.

**How it fits:** [rho](#rho) gives the full density at any pressure. Feed the function with the result of [ct_from_t](#ct_from_t) if you have in-situ temperatures.

**Uncertainty:** `sigma0_u(sa, ct)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

## Salinity

Salinity tells how salty the water is. These functions change one kind of salinity into another.

### sr_from_sp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; or the result is too large for the number type.

**Method:** It multiplies Practical Salinity by a fixed factor.

**More detail:** [Practical Salinity](https://en.wikipedia.org/wiki/Salinity) is the number that an instrument gets from the electrical conductivity of the water. It has no unit. Reference Salinity is the same value in g/kg: `SR = UPS * SP`. The factor `UPS` is 35.16504 / 35 = 1.0047154285714286 g/kg. Example: `sp` = 35 gives 35.16504 g/kg, the salinity of standard seawater.

**How it fits:** [sp_from_sr](#sp_from_sr) is the inverse. [sa_from_sp](#sa_from_sp) adds a local anomaly to get Absolute Salinity.

**Uncertainty:** `sr_from_sp_u(sp)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: a salinity input is within 2 std_dev of 0, or `p` is within 2 std_dev of 0. There is no jump. No output is unavailable.

### sp_from_sr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sr` is not a finite number or is below 0; or the result is too large for the number type.

**Method:** It divides Reference Salinity by a fixed factor.

**More detail:** This function is the inverse of [sr_from_sp](#sr_from_sp). It divides the Reference Salinity in g/kg by the factor `UPS` = 1.0047154285714286 g/kg. The result has no unit. Example: `sr` = 35.16504 gives 35.

**How it fits:** [sr_from_sp](#sr_from_sp) is the inverse. [sp_from_sa](#sp_from_sa) removes a local anomaly first.

**Uncertainty:** `sp_from_sr_u(sr)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: a salinity input is within 2 std_dev of 0, or `p` is within 2 std_dev of 0. There is no jump. No output is unavailable.

### sa_from_sp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

**Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

**More detail:** Absolute Salinity is the mass of dissolved salt in 1 kg of seawater. It is the Reference Salinity plus a small local anomaly `delta_sa`, which comes from the mix of salts at that place in the ocean. You supply `delta_sa`; with 0 you get the Reference Salinity. Example: `sp` = 35 and `delta_sa` = 0 give 35.16504 g/kg. The function fails if the result is below 0.

**How it fits:** Use the result as `sa` in the other sections. [sp_from_sa](#sp_from_sa) is the inverse. [sr_from_sp](#sr_from_sp) is the same without an anomaly.

**Uncertainty:** `sa_from_sp_u(sp, delta_sa)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: a salinity input is within 2 std_dev of 0, or `p` is within 2 std_dev of 0. There is no jump. No output is unavailable.

### sp_from_sa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

**Method:** It subtracts the anomaly and divides by a fixed factor.

**More detail:** This function is the inverse of [sa_from_sp](#sa_from_sp). It subtracts the anomaly `delta_sa` to get the Reference Salinity, then divides by `UPS` = 1.0047154285714286 g/kg. The result has no unit. Example: `sa` = 35.16504 and `delta_sa` = 0 give 35. The function fails if `sa - delta_sa` is below 0.

**How it fits:** [sa_from_sp](#sa_from_sp) is the inverse. [sp_from_sr](#sp_from_sr) is the same without an anomaly.

**Uncertainty:** `sp_from_sa_u(sa, delta_sa)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: a salinity input is within 2 std_dev of 0, or `p` is within 2 std_dev of 0. There is no jump. No output is unavailable.

## Chemical potential

Chemical potential tells how strongly a part of the water moves towards a place with less of it. Chemists and ocean modellers use it.

### chem_potential_water_t

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the Gibbs function with its salinity derivative.

**More detail:** [Chemical potential](https://en.wikipedia.org/wiki/Chemical_potential) tells how much the Gibbs energy of the water changes when you add a little more of one part of it. For the water itself the formula is `g - sa * g_s` in J/kg, divided by 1000 to get J/g. For `sa` = 0 it is `g` alone. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 6.8603006104319 J/g.

**How it fits:** [chem_potential_relative_t](#chem_potential_relative_t) gives the chemical potential of the salt relative to the water. [t_freezing](#t_freezing) sets this value equal to that of ice.

**Uncertainty:** `chem_potential_water_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### chem_potential_relative_t

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the salinity derivative of the Gibbs function.

**More detail:** [Chemical potential](https://en.wikipedia.org/wiki/Chemical_potential) tells how much the Gibbs energy changes when you add a little more of one part of the water. The relative potential is the first salinity derivative `g_s` of the Gibbs function. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 60.7104397732996 J/g. The function needs `sa` above 0.

**How it fits:** [chem_potential_water_t](#chem_potential_water_t) gives the potential of the water itself. [dilution_coefficient_t](#dilution_coefficient_t) multiplies the next salinity derivative by `sa`.

**Uncertainty:** `chem_potential_relative_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### dilution_coefficient_t

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

**More detail:** The dilution coefficient tells how fast the relative [chemical potential](https://en.wikipedia.org/wiki/Chemical_potential) of the water grows when you add salt. The formula is `sa * g_ss`, with `g_ss` the second salinity derivative of the Gibbs function. Example: `sa` = 35.16504, `t` = 10 and `p` = 1000 give 73.7659311686612 J/g. The function needs `sa` above 0.

**How it fits:** [chem_potential_relative_t](#chem_potential_relative_t) gives the potential that this value differentiates. [chem_potential_water_t](#chem_potential_water_t) gives the potential of the water itself.

**Uncertainty:** `dilution_coefficient_t_u(sa, t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

## Ice and freezing

These functions describe ice and the point where seawater freezes.

### gibbs_ice

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**It fails when:** `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

**More detail:** [Ice Ih](https://en.wikipedia.org/wiki/Ice_Ih) is the common ice of nature. Its [Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) `g` comes from the IAPWS-06 polynomial. The numbers `nt` and `np` say how often to differentiate with respect to temperature and pressure; their sum is at most 2. Example: `gibbs_ice(0, 0, -10.0, 100.0)` is -11404.5453212018 J/kg.

**How it fits:** [rho_ice](#rho_ice) is `1 / g_p` of this function. [gibbs](#gibbs) is the same for seawater.

**Uncertainty:** `gibbs_ice_u(nt, np, t, p)` takes a measured `t` and `p` and gives the value with its standard deviation. It warns `near_limit` for `p` when `p - 2 std_dev` is below 0. There is no seam and no jump. `gibbs_ice_propagate` gives the gradient too.

### rho_ice

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

**More detail:** Ice is lighter than seawater, so it floats. The density comes from the first pressure derivative `g_p` of the IAPWS-06 Gibbs energy of [ice Ih](https://en.wikipedia.org/wiki/Ice_Ih): `rho = 1 / g_p`. Example: `t` = -10 and `p` = 100 give 918.272269213546 kg/m^3. Compare this with about 1031 kg/m^3 for seawater from [rho_t](#rho_t).

**How it fits:** [gibbs_ice](#gibbs_ice) gives the Gibbs energy that this value comes from. [rho_t](#rho_t) gives the density of the liquid.

**Uncertainty:** `rho_ice_u(t, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `p` is within 2 std_dev of 0. There is no corner and no jump. No output is unavailable.

### t_freezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

**More detail:** Salt in the water lowers the temperature at which it freezes ([freezing-point depression](https://en.wikipedia.org/wiki/Freezing-point_depression)). Pressure lowers it too. Seawater and ice are in balance when the chemical potential of the water in the seawater equals the chemical potential of ice. The function solves this with Newton's method, with the ice Gibbs energy of [gibbs_ice](#gibbs_ice). Example: `sa` = 35.16504 and `p` = 100 give -1.99410014812952 degrees C.

**How it fits:** [ct_freezing](#ct_freezing) gives the same point as Conservative Temperature. [t_freezing_air](#t_freezing_air) lowers it for dissolved air.

**Uncertainty:** `t_freezing_u(sa, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### ct_freezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

**More detail:** This is the freezing point of [t_freezing](#t_freezing), written as a Conservative Temperature. The function finds the freezing temperature first. Then it converts that temperature with [ct_from_t](#ct_from_t). Example: `sa` = 35.16504 and `p` = 100 give -1.99324496541676 degrees C.

**How it fits:** [t_freezing](#t_freezing) gives the in-situ value. [ct_freezing_air](#ct_freezing_air) lowers the point for dissolved air.

**Uncertainty:** `ct_freezing_u(sa, p)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### t_freezing_air

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Finite, 0 or more.
- `p`: sea pressure in dbar. Finite, 0 or more.
- `saturation_fraction`: air saturation from 0 (air-free) to 1 (saturated).

**Result:** Freezing temperature in degrees C.

**It fails when:** an input is not finite, `sa` or `p` is below 0, or `saturation_fraction` is outside 0 to 1.

**Method:** It subtracts a lowering from `t_freezing`. The lowering is a straight line in `sa` through 2.4 mK (pure water) and 1.9 mK (`sa` = 35.16504 g/kg), the two values stated in TEOS-10 manual section 3.33, times the fraction. It has no pressure term and is an approximation.

**More detail:** Dissolved air lowers the freezing point a little. The function subtracts a lowering from [t_freezing](#t_freezing). The lowering is a straight line in `sa` through 2.4 mK for pure water and 1.9 mK at `sa` = 35.16504 g/kg (TEOS-10 manual, section 3.33), times the saturation fraction. It has no pressure term, so it is an approximation. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water.

**How it fits:** [t_freezing](#t_freezing) is the air-free value. [ct_freezing_air](#ct_freezing_air) gives the result as Conservative Temperature.

**Sources:** IOC, SCOR and IAPSO (2010), The international thermodynamic equation of seawater - 2010 (the TEOS-10 manual), section 3.33, printed pages 53 to 54: air saturation lowers the freezing point by about 2.4 mK for pure water and about 1.9 mK at SA = 35.16504 g/kg.

**Uncertainty:** `t_freezing_air_u(sa, p, saturation_fraction)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0, or `saturation_fraction` is within 2 std_dev of 0 or 1. The saturation fraction 0 and `sa` = 0 are corners: the result is given with the warning. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

### ct_freezing_air

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

**Inputs:** as `t_freezing_air`.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** as `t_freezing_air`.

**Method:** It converts the result of `t_freezing_air` to Conservative Temperature.

**More detail:** This is the freezing point of [t_freezing_air](#t_freezing_air), written as a Conservative Temperature. The function finds the in-situ freezing temperature first. Then it converts it with [ct_from_t](#ct_from_t). The same approximation holds: a straight-line lowering with no pressure term. Plain call: `ct_freezing_air(sa, p, 1.0)`.

**How it fits:** [t_freezing_air](#t_freezing_air) gives the in-situ value. [ct_freezing](#ct_freezing) is the air-free value.

**Sources:** IOC, SCOR and IAPSO (2010), The international thermodynamic equation of seawater - 2010 (the TEOS-10 manual), section 3.33, printed pages 53 to 54: air saturation lowers the freezing point by about 2.4 mK for pure water and about 1.9 mK at SA = 35.16504 g/kg.

**Uncertainty:** `ct_freezing_air_u()` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` or `p` is within 2 std_dev of 0, or `saturation_fraction` is within 2 std_dev of 0 or 1. The saturation fraction 0 and `sa` = 0 are corners: the result is given with the warning. There is no jump. At `sa` 0 the slope with respect to `sa` is infinite, so an output is unavailable when `sa` has a std_dev above 0; use an exact `sa` there.

## Stability

Stability tells if the water layers stay in place or mix. Water is stable when the heavy water is below the light water.

### n_squared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**It fails when:** an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

**More detail:** The [buoyancy frequency](https://en.wikipedia.org/wiki/Brunt%E2%80%93V%C3%A4is%C3%A4l%C3%A4_frequency) `N` is the rate at which a parcel of water swings up and down when you push it out of its layer. The square `N^2` is positive for stable layers and negative for unstable ones. The function takes the mean of `sa`, `ct` and `p` of the two points, finds the density, `alpha` and `beta` there, and uses `grav^2 * rho * (beta * dSA - alpha * dCT) / dp`, with `dp` in Pa. Example: `sa` 35.0 and 35.1, `ct` 10.0 and 9.0, `p` 100 and 200 dbar and `grav` 9.81 give 2.3708043728158e-05 1/s^2.

**How it fits:** It calls [rho](#rho), [alpha](#alpha) and [beta](#beta), so give Conservative Temperature; [ct_from_t](#ct_from_t) makes it from in-situ temperature. [n_squared_profile](#n_squared_profile) does the same for a whole column.

**Uncertainty:** `n_squared_u(grav)` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the same value with its std_dev. Warning near_limit: `sa` (either bottle) or `p` is within 2 std_dev of 0. The point `sa` = 0 is a corner: the result is given with the warning near_limit. There is no jump. An output is unavailable when the slope has no finite value, as at `sa` 0 with a std_dev above 0.

### n_squared_profile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**It fails when:** a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

**Method:** It calls `n_squared` for each pair of neighbouring points.

**More detail:** A profile is a list of measurements from top to bottom. The function calls [n_squared](#n_squared) for each pair of neighbouring points. It writes the `N^2` of the pair into `n2` and the mean pressure of the pair into `p_mid`. Both output lists have one place less than the input lists. The function fails on the first bad pair; the pairs before it stay written.

**How it fits:** Convert in-situ temperatures with [ct_from_t](#ct_from_t) and practical salinities with [sa_from_sp](#sa_from_sp) before you call it. [n_squared](#n_squared) does one pair.

**Ada:** `sa_from_rho`, `ct_maxdensity`, `frazil_properties`, `frazil_properties_potential` and `frazil_ratios_adiabatic` are in the Ada port as `Sa_From_Rho`, `Ct_Maxdensity`, `Frazil_Properties`, `Frazil_Properties_Potential` and `Frazil_Ratios_Adiabatic`. Units and errors are as on this page; the Ada page `docs/ada.md` gives an example of each. The Ada port has no `_u` form of these five.

**In Fortran and COBOL:** Fortran calls `teos10_n_squared_profile(sa, ct, p, grav, n2, p_mid)` and COBOL calls `rm_teos10_n_squared_profile`. For `sa` = 34, 35, 35.5 g/kg, `ct` = 20, 10, 5 degrees C, `p` = 0, 100, 200 dbar and `grav` = 9.81, Fortran gives `n2` = 2.839426E-04 and 1.089795E-04 (1/s2) at `p_mid` = 50 and 150 dbar.

**Uncertainty:** `n_squared_profile` takes plain numbers only. It has no uncertain form because it takes arrays. Use [n_squared](#n_squared) for one pair of bottles.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Uncertain numbers in Rust

In Rust, each `_u` and `_propagate` function takes the shared type `ricemath_core::measured::Measured`, re-exported at `ricemath_teos10::uncertain`. Rust API change for release 0.2.0.

### alpha_on_beta

**In plain words:** The ratio of thermal expansion to haline contraction.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and greater than 0.
- `ct`: Conservative Temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** (g/kg)/K.

**In COBOL:** `CALL "rm_teos10_alpha_on_beta"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ALPHA-ON-BETA-U`, using `rm_teos10_alpha_on_beta_propagate`; see [the COBOL call forms](../../cobol/README.md#alpha_on_beta).

### ct_freezing_first_derivatives

**In plain words:** The derivatives of the Conservative freezing temperature with respect to salinity and pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** K per (g/kg) and K per Pa, in that order.

**In COBOL:** `CALL "rm_teos10_ct_freezing_first_derivatives"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FREEZING-FIRST-DERIVATIVES-U`, using `rm_teos10_ct_freezing_first_derivatives_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_freezing_first_derivatives).

### ct_maxdensity

**In plain words:** The Conservative Temperature at maximum density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** degrees C.

**In COBOL:** `CALL "rm_teos10_ct_maxdensity"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-MAXDENSITY-U`, using `rm_teos10_ct_maxdensity_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_maxdensity).

### dynamic_enthalpy

**In plain words:** The specific enthalpy minus the potential enthalpy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `ct`: Conservative Temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** J/kg.

**In COBOL:** `CALL "rm_teos10_dynamic_enthalpy"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-DYNAMIC-ENTHALPY-U`, using `rm_teos10_dynamic_enthalpy_propagate`; see [the COBOL call forms](../../cobol/README.md#dynamic_enthalpy).
