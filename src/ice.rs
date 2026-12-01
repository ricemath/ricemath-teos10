//! The Gibbs function of ice Ih (IAPWS-06) and the density of ice.
//!
//! Status: planned. Row `ICE-GIBBS` writes this module and its test file `tests/ice.rs`, and
//! sets `status: implemented` in `spec/ice.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn gibbs_ice<T: Float>(nt: u32, np: u32, t: T, p: T) -> Result<T, Error>
//! pub fn rho_ice<T: Float>(t: T, p: T) -> Result<T, Error>
//! pub(crate) fn gibbs_ice_unchecked<T: Float>(nt: u32, np: u32, t: T, p: T) -> T
//! ```
//!
//! `gibbs_ice_unchecked` is the computation without input checks; `gibbs_ice` and `rho_ice`
//! call it, and the freezing row calls it too. Fixture rows: `tests/fixtures/values.tsv` and
//! `values_f32.tsv`, function `gibbs_ice` (variant `nt,np`, arguments `a1 = t`, `a2 = p`) and
//! `rho_ice`.
//!
//! Inputs: `gibbs_ice`: `nt + np <= 2` (else `InvalidInput` `"order"`), then `t` by
//! `crate::error::check_finite("t", t)`, then `p` by `check_non_negative("p", p)`. `rho_ice`:
//! `t`, then `p`. Each result goes through `crate::error::value`. `t` in degrees C, `p` sea
//! pressure in dbar; derivatives per K and per Pa, as for the seawater function.
//!
//! The constants are in `src/generated/ice.rs` (written by the generator; do not edit it). This
//! row adds the one line `pub(crate) mod ice;` to `src/generated.rs`, where its comment says.
//! The function, with the constants of `crate::generated::ice` (`ICE_G0`, `ICE_S0`,
//! `ICE_T1`, `ICE_R1`, `ICE_T2`, `ICE_R2`, complex values as (real, imaginary) pairs),
//! `TT = 273.16` K, `PT = 611.657` Pa, `T0` and `DBAR_TO_PA` of `crate::constants`:
//!
//! ```text
//! tau = (T0 + t) / TT,   d = DBAR_TO_PA * p / PT          (the pressure above P0, in units of PT)
//! g0(d)  = sum_k ICE_G0[k] d^k   (k = 0..4),   r2(d) = sum_k ICE_R2[k] d^k   (k = 0..2, complex)
//! F(tk, tau)  = (tk - tau) ln(tk - tau) + (tk + tau) ln(tk + tau) - 2 tk ln(tk) - tau^2 / tk
//! F'(tk, tau) = -ln(tk - tau) + ln(tk + tau) - 2 tau / tk
//! F''(tk, tau) = 1 / (tk - tau) + 1 / (tk + tau) - 2 / tk
//! g    = g0 - ICE_S0 * TT * tau + TT * Re(r1 F(t1, tau) + r2 F(t2, tau))
//! g_t  = -ICE_S0 + Re(r1 F'(t1) + r2 F'(t2))
//! g_tt = Re(r1 F''(t1) + r2 F''(t2)) / TT
//! g_p  = g0'(d) / PT + TT * Re(r2'(d) F(t2)) / PT
//! g_tp = Re(r2'(d) F'(t2)) / PT
//! g_pp = g0''(d) / PT^2 + TT * Re(r2''(d) F(t2)) / PT^2
//! rho_ice = 1 / g_p
//! ```
//!
//! (`'` on `g0` and `r2` is the derivative with respect to `d`.) Write a small private complex
//! type in this file (add, sub, mul, div, and `ln(z) = ln(hypot(re, im)) + i atan2(im, re)`
//! with `Float::hypot` and `Float::atan2`); no allocation. Fixture rows: `k = 16`.
