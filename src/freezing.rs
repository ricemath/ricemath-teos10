//! The freezing temperature of seawater (air-free) and its Conservative Temperature.
//!
//! Status: planned. Row `FREEZING` writes this module and its test file `tests/freezing.rs`,
//! and sets `status: implemented` in `spec/freezing.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn t_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>
//! pub fn ct_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments `a1 = sa`, `a2 = p`).
//!
//! Inputs: `sa` by `crate::error::check_non_negative("sa", sa)`, then `p` by
//! `check_non_negative("p", p)`. Each result goes through `crate::error::value`.
//!
//! Method: at the freezing temperature the chemical potential of water in seawater equals the
//! Gibbs energy of ice Ih. With `g`, `g_s`, `g_t`, `g_st` from `crate::gibbs::gibbs_unchecked`
//! and `gi`, `gi_t` from `crate::ice::gibbs_ice_unchecked`:
//!
//! ```text
//! t_freezing:  root of r(x) = g(sa, x, p) - sa * g_s(sa, x, p) - gi(x, p),
//!              r'(x) = g_t(sa, x, p) - sa * g_st(sa, x, p) - gi_t(x, p),
//!              by crate::solve::newton from x0 = 0; at sa = 0 the terms with g_s and g_st
//!              are left out (their product with sa is 0, and g_s is not finite at sa = 0)
//! ct_freezing = crate::conservative::ct_from_t(sa, t_freezing(sa, p), p)
//! ```
//!
//! The water is air-free: the air saturation term of other TEOS-10 tools is not in 0.1
//! (`PLAN.md`). Fixture rows: `k = 32`.
