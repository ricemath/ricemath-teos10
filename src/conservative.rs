//! Potential enthalpy and Conservative Temperature, and their inverses.
//!
//! Status: planned. Row `CONSERVATIVE-TEMPERATURE` writes this module and its test file
//! `tests/conservative.rs`, and sets `status: implemented` in `spec/conservative.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn pot_enthalpy_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error>
//! pub fn ct_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error>
//! pub fn pt_from_ct<T: Float>(sa: T, ct: T) -> Result<T, Error>
//! pub fn ct_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn t_from_ct<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments in the order of the signature).
//!
//! Inputs, in the order of the arguments: `sa` by `crate::error::check_non_negative("sa", sa)`;
//! `pt`, `ct`, `t` by `crate::error::check_finite` (names `"pt"`, `"ct"`, `"t"`); `p` by
//! `check_non_negative("p", p)`. Each result goes through `crate::error::value`.
//!
//! Method, with `g`, `g_t`, `g_tt` from `crate::gibbs::gibbs_unchecked(.., sa, x, 0)` at the
//! sea pressure 0 and `T0`, `CP0` of `crate::constants`:
//!
//! ```text
//! h0(x)                 = g(sa, x, 0) - (T0 + x) * g_t(sa, x, 0)        (J/kg)
//! pot_enthalpy_from_pt  = h0(pt)
//! ct_from_pt            = h0(pt) / CP0                                    (degrees C)
//! pt_from_ct            = root of r(x) = h0(x) / CP0 - ct, r'(x) = -(T0 + x) * g_tt(sa, x, 0) / CP0,
//!                         by crate::solve::newton from x0 = ct
//! ct_from_t             = ct_from_pt(sa, crate::potential::pt0_from_t(sa, t, p))
//! t_from_ct             = crate::potential::pt_from_t(sa, pt_from_ct(sa, ct), 0, p)
//! ```
//!
//! `r'` is positive in the TEOS-10 range (`g_tt < 0`), so the root is unique. Fixture rows:
//! `k = 16` for `pot_enthalpy_from_pt` and `ct_from_pt`, `k = 32` for the three functions with
//! a root.
