# C library of ricemath-teos10

The full page is `docs/c-api.md`.

## Number types

Add an ending to a function name to choose its number form:

- `rm_teos10_NAME_f32`: `float` in, `float` out.
- `rm_teos10_NAME_ratio`: each real input is an `rm_ratio` `{ int64_t num; int64_t den; }`. A denominator of 0 is an error.
- `rm_teos10_NAME_i64`: each real input is an `int64_t`. An integer above 2^53 that `double` cannot hold, for example 2^53 + 1, is an error; it is never rounded.

The result of `_ratio` and `_i64` is a `double`. Example (`docs/c-api.md` has the checked output):

```c
double out = 0;
rm_ratio sa = {3516504, 100000}, t = {10, 1}, p = {1000, 1};
rm_teos10_rho_t_ratio(sa, t, p, &out, NULL); /* out = 1031.43276276798 */
rm_teos10_rho_t_i64(35, 10, 1000, &out, NULL); /* out = 1031.30562138847 */
```

The functions with an array or a group of results have no `_ratio` and `_i64` form. `docs/c-api.md` names them.
