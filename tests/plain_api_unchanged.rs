//! Pins the plain (no uncertainty) API: every public Rust signature, every function of the C
//! header and the result bits (f64 and f32) of every public scalar function at three points.
//!
//! The data is `tests/data/plain_api.txt`. This test only reads it and never writes it. To write
//! the data again after an intended change, run from the repository root:
//!
//! ```text
//! cargo test --offline --test plain_api_unchanged print_plain_api_data -- --ignored --nocapture \
//!   | grep -a '^\(sig\|cdecl\|val\) ' > tests/data/plain_api.txt
//! ```
//!
//! A new function is allowed: the data need not list it.

use core::fmt::Write as _;
use ricemath_teos10::{
    Error, chemical, conservative, ct_props, density, energy, frazil, freezing, freezing_air,
    geostrophy, ice, potential, salinity, stability,
};
use std::collections::BTreeMap;

const DATA: &str = "tests/data/plain_api.txt";

/// Numbers that can be written as result bits.
trait Bits {
    fn push_bits(&self, s: &mut Vec<String>);
}
impl Bits for f64 {
    fn push_bits(&self, s: &mut Vec<String>) {
        s.push(format!("{:016x}", self.to_bits()));
    }
}
impl Bits for f32 {
    fn push_bits(&self, s: &mut Vec<String>) {
        s.push(format!("{:08x}", self.to_bits()));
    }
}
impl<T: Bits> Bits for (T, T) {
    fn push_bits(&self, s: &mut Vec<String>) {
        self.0.push_bits(s);
        self.1.push_bits(s);
    }
}
impl<T: Bits> Bits for (T, T, T) {
    fn push_bits(&self, s: &mut Vec<String>) {
        self.0.push_bits(s);
        self.1.push_bits(s);
        self.2.push_bits(s);
    }
}
impl<T: Bits, const N: usize> Bits for [T; N] {
    fn push_bits(&self, s: &mut Vec<String>) {
        for x in self {
            x.push_bits(s);
        }
    }
}

/// The result as text: the bits, or `err` for an error.
fn flat<T: Bits>(r: Result<T, Error>) -> String {
    match r {
        Ok(v) => {
            let mut s = Vec::new();
            v.push_bits(&mut s);
            s.join(",")
        }
        Err(_) => "err".to_string(),
    }
}

fn case(
    out: &mut BTreeMap<String, String>,
    name: &str,
    pts: &[&[f64]],
    f64_fn: &dyn Fn(&[f64]) -> String,
    f32_fn: &dyn Fn(&[f32]) -> String,
) {
    for (i, p) in pts.iter().enumerate() {
        let p32: Vec<f32> = p
            .iter()
            .map(|x| x.to_string().parse().unwrap_or(0.0))
            .collect();
        out.insert(format!("val {name} f64 {i}"), f64_fn(p));
        out.insert(format!("val {name} f32 {i}"), f32_fn(&p32));
    }
}

/// Small integer index stored as a number in the point tables.
fn idx<T: Into<f64>>(x: T) -> u32 {
    let x: f64 = x.into();
    u32::from(x >= 0.5) + u32::from(x >= 1.5)
}

/// Every scalar function at three points, f64 and f32.
fn values_0(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "chemical::chem_potential_water_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(chemical::chem_potential_water_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(chemical::chem_potential_water_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "chemical::chem_potential_relative_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(chemical::chem_potential_relative_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(chemical::chem_potential_relative_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "chemical::dilution_coefficient_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(chemical::dilution_coefficient_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(chemical::dilution_coefficient_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "conservative::entropy_from_pt",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(conservative::entropy_from_pt(v[0], v[1])),
        &|v: &[f32]| flat(conservative::entropy_from_pt(v[0], v[1])),
    );
    case(
        out,
        "conservative::pt_from_entropy",
        &[&[35.0, 100.0], &[34.0, 200.0], &[30.0, 300.0]],
        &|v: &[f64]| flat(conservative::pt_from_entropy(v[0], v[1])),
        &|v: &[f32]| flat(conservative::pt_from_entropy(v[0], v[1])),
    );
}

fn values_1(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "conservative::entropy_from_ct",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(conservative::entropy_from_ct(v[0], v[1])),
        &|v: &[f32]| flat(conservative::entropy_from_ct(v[0], v[1])),
    );
    case(
        out,
        "conservative::ct_from_entropy",
        &[&[35.0, 100.0], &[34.0, 200.0], &[30.0, 300.0]],
        &|v: &[f64]| flat(conservative::ct_from_entropy(v[0], v[1])),
        &|v: &[f32]| flat(conservative::ct_from_entropy(v[0], v[1])),
    );
    case(
        out,
        "conservative::pot_enthalpy_from_pt",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(conservative::pot_enthalpy_from_pt(v[0], v[1])),
        &|v: &[f32]| flat(conservative::pot_enthalpy_from_pt(v[0], v[1])),
    );
    case(
        out,
        "conservative::ct_from_pt",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(conservative::ct_from_pt(v[0], v[1])),
        &|v: &[f32]| flat(conservative::ct_from_pt(v[0], v[1])),
    );
    case(
        out,
        "conservative::pt_from_ct",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(conservative::pt_from_ct(v[0], v[1])),
        &|v: &[f32]| flat(conservative::pt_from_ct(v[0], v[1])),
    );
}

fn values_2(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "conservative::ct_from_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(conservative::ct_from_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(conservative::ct_from_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "conservative::t_from_ct",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(conservative::t_from_ct(v[0], v[1], v[2])),
        &|v: &[f32]| flat(conservative::t_from_ct(v[0], v[1], v[2])),
    );
    case(
        out,
        "conservative::ct_from_enthalpy",
        &[
            &[35.0, 40000.0, 0.0],
            &[34.0, 60000.0, 1000.0],
            &[30.0, 80000.0, 2000.0],
        ],
        &|v: &[f64]| flat(conservative::ct_from_enthalpy(v[0], v[1], v[2])),
        &|v: &[f32]| flat(conservative::ct_from_enthalpy(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::rho",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::rho(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::rho(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::specvol",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::specvol(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::specvol(v[0], v[1], v[2])),
    );
}

fn values_3(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "ct_props::alpha",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::alpha(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::alpha(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::beta",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::beta(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::beta(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::sound_speed",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::sound_speed(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::sound_speed(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::sigma0",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(ct_props::sigma0(v[0], v[1])),
        &|v: &[f32]| flat(ct_props::sigma0(v[0], v[1])),
    );
    case(
        out,
        "ct_props::sigma1",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(ct_props::sigma1(v[0], v[1])),
        &|v: &[f32]| flat(ct_props::sigma1(v[0], v[1])),
    );
}

fn values_4(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "ct_props::sigma2",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(ct_props::sigma2(v[0], v[1])),
        &|v: &[f32]| flat(ct_props::sigma2(v[0], v[1])),
    );
    case(
        out,
        "ct_props::sigma3",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(ct_props::sigma3(v[0], v[1])),
        &|v: &[f32]| flat(ct_props::sigma3(v[0], v[1])),
    );
    case(
        out,
        "ct_props::sigma4",
        &[&[35.0, 10.0], &[34.0, 5.0], &[30.0, 15.0]],
        &|v: &[f64]| flat(ct_props::sigma4(v[0], v[1])),
        &|v: &[f32]| flat(ct_props::sigma4(v[0], v[1])),
    );
    case(
        out,
        "ct_props::enthalpy",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::enthalpy(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::enthalpy(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::internal_energy",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::internal_energy(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::internal_energy(v[0], v[1], v[2])),
    );
}

fn values_5(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "ct_props::kappa",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::kappa(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::kappa(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::alpha_on_beta",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::alpha_on_beta(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::alpha_on_beta(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::specvol_anom_standard",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::specvol_anom_standard(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::specvol_anom_standard(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::dynamic_enthalpy",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::dynamic_enthalpy(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::dynamic_enthalpy(v[0], v[1], v[2])),
    );
    case(
        out,
        "ct_props::sa_from_rho",
        &[
            &[1026.0, 10.0, 0.0],
            &[1027.0, 5.0, 1000.0],
            &[1025.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(ct_props::sa_from_rho(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ct_props::sa_from_rho(v[0], v[1], v[2])),
    );
}

fn values_6(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "ct_props::ct_maxdensity",
        &[&[5.0, 0.0], &[10.0, 100.0], &[15.0, 200.0]],
        &|v: &[f64]| flat(ct_props::ct_maxdensity(v[0], v[1])),
        &|v: &[f32]| flat(ct_props::ct_maxdensity(v[0], v[1])),
    );
    case(
        out,
        "density::rho_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(density::rho_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(density::rho_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "density::specvol_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(density::specvol_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(density::specvol_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "density::alpha_wrt_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(density::alpha_wrt_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(density::alpha_wrt_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "density::beta_const_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(density::beta_const_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(density::beta_const_t(v[0], v[1], v[2])),
    );
}

fn values_7(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "density::kappa_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(density::kappa_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(density::kappa_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "density::kappa_const_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(density::kappa_const_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(density::kappa_const_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "density::sound_speed_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(density::sound_speed_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(density::sound_speed_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "energy::entropy_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(energy::entropy_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(energy::entropy_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "energy::enthalpy_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(energy::enthalpy_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(energy::enthalpy_t(v[0], v[1], v[2])),
    );
}

fn values_8(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "energy::internal_energy_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(energy::internal_energy_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(energy::internal_energy_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "energy::cp_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(energy::cp_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(energy::cp_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "frazil::frazil_ratios_adiabatic",
        &[
            &[35.0, 0.0, 0.1],
            &[34.0, 1000.0, 0.2],
            &[30.0, 2000.0, 0.3],
        ],
        &|v: &[f64]| flat(frazil::frazil_ratios_adiabatic(v[0], v[1], v[2])),
        &|v: &[f32]| flat(frazil::frazil_ratios_adiabatic(v[0], v[1], v[2])),
    );
    case(
        out,
        "frazil::frazil_properties",
        &[
            &[35.0, 100_000.0, 0.0],
            &[34.0, 150_000.0, 1000.0],
            &[30.0, 200_000.0, 2000.0],
        ],
        &|v: &[f64]| flat(frazil::frazil_properties(v[0], v[1], v[2])),
        &|v: &[f32]| flat(frazil::frazil_properties(v[0], v[1], v[2])),
    );
    case(
        out,
        "frazil::frazil_properties_potential",
        &[
            &[35.0, 100_000.0, 0.0],
            &[34.0, 150_000.0, 1000.0],
            &[30.0, 200_000.0, 2000.0],
        ],
        &|v: &[f64]| flat(frazil::frazil_properties_potential(v[0], v[1], v[2])),
        &|v: &[f32]| flat(frazil::frazil_properties_potential(v[0], v[1], v[2])),
    );
}

fn values_9(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "freezing::t_freezing",
        &[&[35.0, 0.0], &[34.0, 500.0], &[30.0, 1000.0]],
        &|v: &[f64]| flat(freezing::t_freezing(v[0], v[1])),
        &|v: &[f32]| flat(freezing::t_freezing(v[0], v[1])),
    );
    case(
        out,
        "freezing::ct_freezing",
        &[&[35.0, 0.0], &[34.0, 500.0], &[30.0, 1000.0]],
        &|v: &[f64]| flat(freezing::ct_freezing(v[0], v[1])),
        &|v: &[f32]| flat(freezing::ct_freezing(v[0], v[1])),
    );
    case(
        out,
        "freezing::t_freezing_dsa",
        &[&[35.0, 0.0], &[34.0, 1000.0], &[30.0, 2000.0]],
        &|v: &[f64]| flat(freezing::t_freezing_dsa(v[0], v[1])),
        &|v: &[f32]| flat(freezing::t_freezing_dsa(v[0], v[1])),
    );
    case(
        out,
        "freezing::t_freezing_dp",
        &[&[35.0, 0.0], &[34.0, 1000.0], &[30.0, 2000.0]],
        &|v: &[f64]| flat(freezing::t_freezing_dp(v[0], v[1])),
        &|v: &[f32]| flat(freezing::t_freezing_dp(v[0], v[1])),
    );
    case(
        out,
        "freezing::latentheat_melting",
        &[&[35.0, 0.0], &[34.0, 1000.0], &[30.0, 2000.0]],
        &|v: &[f64]| flat(freezing::latentheat_melting(v[0], v[1])),
        &|v: &[f32]| flat(freezing::latentheat_melting(v[0], v[1])),
    );
}

fn values_10(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "freezing::sa_freezing_from_t",
        &[&[-2.0, 0.0], &[-1.8, 100.0], &[-1.6, 200.0]],
        &|v: &[f64]| flat(freezing::sa_freezing_from_t(v[0], v[1])),
        &|v: &[f32]| flat(freezing::sa_freezing_from_t(v[0], v[1])),
    );
    case(
        out,
        "freezing::melting_ice_sa_ct_ratio",
        &[
            &[35.0, 10.0, 0.0, -10.0],
            &[34.0, 5.0, 1000.0, -20.0],
            &[30.0, 15.0, 2000.0, -5.0],
        ],
        &|v: &[f64]| flat(freezing::melting_ice_sa_ct_ratio(v[0], v[1], v[2], v[3])),
        &|v: &[f32]| flat(freezing::melting_ice_sa_ct_ratio(v[0], v[1], v[2], v[3])),
    );
    case(
        out,
        "freezing::melting_ice_equilibrium_sa_ct_ratio",
        &[&[35.0, 100.0], &[34.0, 500.0], &[30.0, 1000.0]],
        &|v: &[f64]| flat(freezing::melting_ice_equilibrium_sa_ct_ratio(v[0], v[1])),
        &|v: &[f32]| flat(freezing::melting_ice_equilibrium_sa_ct_ratio(v[0], v[1])),
    );
    case(
        out,
        "freezing::melting_ice_into_seawater",
        &[
            &[35.0, 10.0, 0.0, 0.1, -10.0],
            &[34.0, 5.0, 1000.0, 0.2, -20.0],
            &[30.0, 15.0, 2000.0, 0.3, -5.0],
        ],
        &|v: &[f64]| {
            flat(freezing::melting_ice_into_seawater(
                v[0], v[1], v[2], v[3], v[4],
            ))
        },
        &|v: &[f32]| {
            flat(freezing::melting_ice_into_seawater(
                v[0], v[1], v[2], v[3], v[4],
            ))
        },
    );
    case(
        out,
        "freezing::sa_freezing_from_ct",
        &[&[-2.0, 0.0], &[-1.8, 100.0], &[-1.6, 200.0]],
        &|v: &[f64]| flat(freezing::sa_freezing_from_ct(v[0], v[1])),
        &|v: &[f32]| flat(freezing::sa_freezing_from_ct(v[0], v[1])),
    );
}

fn values_11(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "freezing::pressure_freezing_ct",
        &[&[35.0, -2.1], &[34.0, -2.2], &[30.0, -2.3]],
        &|v: &[f64]| flat(freezing::pressure_freezing_ct(v[0], v[1])),
        &|v: &[f32]| flat(freezing::pressure_freezing_ct(v[0], v[1])),
    );
    case(
        out,
        "freezing::pot_enthalpy_ice_freezing",
        &[&[35.0, 0.0], &[34.0, 1000.0], &[30.0, 2000.0]],
        &|v: &[f64]| flat(freezing::pot_enthalpy_ice_freezing(v[0], v[1])),
        &|v: &[f32]| flat(freezing::pot_enthalpy_ice_freezing(v[0], v[1])),
    );
    case(
        out,
        "freezing_air::t_freezing_air",
        &[&[35.0, 0.0, 1.0], &[34.0, 500.0, 0.8], &[30.0, 1000.0, 0.5]],
        &|v: &[f64]| flat(freezing_air::t_freezing_air(v[0], v[1], v[2])),
        &|v: &[f32]| flat(freezing_air::t_freezing_air(v[0], v[1], v[2])),
    );
    case(
        out,
        "freezing_air::ct_freezing_air",
        &[&[35.0, 0.0, 1.0], &[34.0, 500.0, 0.8], &[30.0, 1000.0, 0.5]],
        &|v: &[f64]| flat(freezing_air::ct_freezing_air(v[0], v[1], v[2])),
        &|v: &[f32]| flat(freezing_air::ct_freezing_air(v[0], v[1], v[2])),
    );
    case(
        out,
        "geostrophy::coriolis",
        &[&[30.0], &[45.0], &[60.0]],
        &|v: &[f64]| flat(geostrophy::coriolis(v[0])),
        &|v: &[f32]| flat(geostrophy::coriolis(v[0])),
    );
}

fn values_12(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "geostrophy::geostrophic_velocity",
        &[
            &[10.0, 11.0, 10000.0, 30.0],
            &[20.0, 22.0, 20000.0, 45.0],
            &[30.0, 33.0, 30000.0, 60.0],
        ],
        &|v: &[f64]| flat(geostrophy::geostrophic_velocity(v[0], v[1], v[2], v[3])),
        &|v: &[f32]| flat(geostrophy::geostrophic_velocity(v[0], v[1], v[2], v[3])),
    );
    case(
        out,
        "gibbs::gibbs",
        &[
            &[0.0, 0.0, 0.0, 35.0, 10.0, 0.0],
            &[1.0, 0.0, 0.0, 34.0, 5.0, 1000.0],
            &[0.0, 1.0, 1.0, 30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| {
            flat(ricemath_teos10::gibbs::gibbs(
                idx(v[0]),
                idx(v[1]),
                idx(v[2]),
                v[3],
                v[4],
                v[5],
            ))
        },
        &|v: &[f32]| {
            flat(ricemath_teos10::gibbs::gibbs(
                idx(v[0]),
                idx(v[1]),
                idx(v[2]),
                v[3],
                v[4],
                v[5],
            ))
        },
    );
    case(
        out,
        "ice::gibbs_ice",
        &[
            &[0.0, 0.0, -10.0, 0.0],
            &[0.0, 0.0, -20.0, 1000.0],
            &[1.0, 1.0, -5.0, 2000.0],
        ],
        &|v: &[f64]| flat(ice::gibbs_ice(idx(v[0]), idx(v[1]), v[2], v[3])),
        &|v: &[f32]| flat(ice::gibbs_ice(idx(v[0]), idx(v[1]), v[2], v[3])),
    );
    case(
        out,
        "ice::rho_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::rho_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::rho_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::entropy_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::entropy_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::entropy_ice(v[0], v[1])),
    );
}

fn values_13(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "ice::enthalpy_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::enthalpy_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::enthalpy_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::internal_energy_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::internal_energy_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::internal_energy_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::cp_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::cp_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::cp_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::specvol_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::specvol_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::specvol_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::alpha_wrt_t_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::alpha_wrt_t_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::alpha_wrt_t_ice(v[0], v[1])),
    );
}

fn values_14(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "ice::kappa_t_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::kappa_t_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::kappa_t_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::pt0_from_t_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::pt0_from_t_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::pt0_from_t_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::kappa_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::kappa_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::kappa_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::sound_speed_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::sound_speed_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::sound_speed_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::adiabatic_lapse_rate_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::adiabatic_lapse_rate_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::adiabatic_lapse_rate_ice(v[0], v[1])),
    );
}

fn values_15(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "ice::pressure_coefficient_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::pressure_coefficient_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::pressure_coefficient_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::helmholtz_energy_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::helmholtz_energy_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::helmholtz_energy_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::chem_potential_water_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::chem_potential_water_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::chem_potential_water_ice(v[0], v[1])),
    );
    case(
        out,
        "ice::pt_from_t_ice",
        &[
            &[-10.0, 0.0, 0.0],
            &[-20.0, 1000.0, 0.0],
            &[-5.0, 2000.0, 0.0],
        ],
        &|v: &[f64]| flat(ice::pt_from_t_ice(v[0], v[1], v[2])),
        &|v: &[f32]| flat(ice::pt_from_t_ice(v[0], v[1], v[2])),
    );
    case(
        out,
        "ice::t_from_pt0_ice",
        &[&[-10.0, 0.0], &[-20.0, 1000.0], &[-5.0, 2000.0]],
        &|v: &[f64]| flat(ice::t_from_pt0_ice(v[0], v[1])),
        &|v: &[f32]| flat(ice::t_from_pt0_ice(v[0], v[1])),
    );
}

fn values_16(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "potential::pt_from_t",
        &[
            &[35.0, 10.0, 0.0, 0.0],
            &[34.0, 5.0, 1000.0, 0.0],
            &[30.0, 15.0, 2000.0, 0.0],
        ],
        &|v: &[f64]| flat(potential::pt_from_t(v[0], v[1], v[2], v[3])),
        &|v: &[f32]| flat(potential::pt_from_t(v[0], v[1], v[2], v[3])),
    );
    case(
        out,
        "potential::pt0_from_t",
        &[
            &[35.0, 10.0, 0.0],
            &[34.0, 5.0, 1000.0],
            &[30.0, 15.0, 2000.0],
        ],
        &|v: &[f64]| flat(potential::pt0_from_t(v[0], v[1], v[2])),
        &|v: &[f32]| flat(potential::pt0_from_t(v[0], v[1], v[2])),
    );
    case(
        out,
        "salinity::sr_from_sp",
        &[&[35.0], &[34.0], &[30.0]],
        &|v: &[f64]| flat(salinity::sr_from_sp(v[0])),
        &|v: &[f32]| flat(salinity::sr_from_sp(v[0])),
    );
    case(
        out,
        "salinity::sp_from_sr",
        &[&[35.0], &[34.0], &[30.0]],
        &|v: &[f64]| flat(salinity::sp_from_sr(v[0])),
        &|v: &[f32]| flat(salinity::sp_from_sr(v[0])),
    );
    case(
        out,
        "salinity::sa_from_sp",
        &[&[35.0, 0.005], &[34.0, 0.002], &[30.0, 0.01]],
        &|v: &[f64]| flat(salinity::sa_from_sp(v[0], v[1])),
        &|v: &[f32]| flat(salinity::sa_from_sp(v[0], v[1])),
    );
}

fn values_17(out: &mut BTreeMap<String, String>) {
    case(
        out,
        "salinity::sp_from_sa",
        &[&[35.0, 0.005], &[34.0, 0.002], &[30.0, 0.01]],
        &|v: &[f64]| flat(salinity::sp_from_sa(v[0], v[1])),
        &|v: &[f32]| flat(salinity::sp_from_sa(v[0], v[1])),
    );
    case(
        out,
        "stability::n_squared",
        &[
            &[35.0, 10.0, 0.0, 35.5, 9.0, 100.0, 9.8],
            &[34.0, 5.0, 1000.0, 34.5, 4.0, 1100.0, 9.81],
            &[30.0, 15.0, 2000.0, 30.5, 14.0, 2100.0, 9.79],
        ],
        &|v: &[f64]| {
            flat(stability::n_squared(
                v[0], v[1], v[2], v[3], v[4], v[5], v[6],
            ))
        },
        &|v: &[f32]| {
            flat(stability::n_squared(
                v[0], v[1], v[2], v[3], v[4], v[5], v[6],
            ))
        },
    );
    case(
        out,
        "stability::turner_angle",
        &[
            &[35.0, 10.0, 0.0, 35.5, 9.0, 100.0],
            &[34.0, 5.0, 1000.0, 34.5, 4.0, 1100.0],
            &[30.0, 15.0, 2000.0, 30.5, 14.0, 2100.0],
        ],
        &|v: &[f64]| flat(stability::turner_angle(v[0], v[1], v[2], v[3], v[4], v[5])),
        &|v: &[f32]| flat(stability::turner_angle(v[0], v[1], v[2], v[3], v[4], v[5])),
    );
    case(
        out,
        "stability::stability_ratio",
        &[
            &[35.0, 10.0, 0.0, 35.5, 9.0, 100.0],
            &[34.0, 5.0, 1000.0, 34.5, 4.0, 1100.0],
            &[30.0, 15.0, 2000.0, 30.5, 14.0, 2100.0],
        ],
        &|v: &[f64]| {
            flat(stability::stability_ratio(
                v[0], v[1], v[2], v[3], v[4], v[5],
            ))
        },
        &|v: &[f32]| {
            flat(stability::stability_ratio(
                v[0], v[1], v[2], v[3], v[4], v[5],
            ))
        },
    );
    case(
        out,
        "stability::grav",
        &[&[30.0, -100.0], &[45.0, -1000.0], &[60.0, -2000.0]],
        &|v: &[f64]| flat(stability::grav(v[0], v[1])),
        &|v: &[f32]| flat(stability::grav(v[0], v[1])),
    );
}

fn values() -> BTreeMap<String, String> {
    let out = &mut BTreeMap::new();
    values_0(out);
    values_1(out);
    values_2(out);
    values_3(out);
    values_4(out);
    values_5(out);
    values_6(out);
    values_7(out);
    values_8(out);
    values_9(out);
    values_10(out);
    values_11(out);
    values_12(out);
    values_13(out);
    values_14(out);
    values_15(out);
    values_16(out);
    values_17(out);
    core::mem::take(out)
}

fn norm(s: &str) -> String {
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    t.replace("( ", "(")
        .replace(" )", ")")
        .replace(", )", ")")
        .replace(",)", ")")
}

/// Public Rust signatures, key `module::name`, read from `src/*.rs`.
fn signatures() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut files: Vec<_> = std::fs::read_dir("src")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    for f in files {
        let module = f.file_stem().unwrap().to_str().unwrap().to_string();
        let text = std::fs::read_to_string(&f).unwrap();
        let mut cur: Option<String> = None;
        for line in text.lines() {
            if cur.is_none() && line.starts_with("pub fn ") {
                cur = Some(String::new());
            }
            if let Some(c) = cur.as_mut() {
                c.push(' ');
                c.push_str(line);
                if line.contains('{') || line.trim_end().ends_with(';') {
                    let sig = c.split('{').next().unwrap().trim().to_string();
                    let sig = norm(&sig);
                    let name = sig["pub fn ".len()..]
                        .split(['<', '('])
                        .next()
                        .unwrap()
                        .to_string();
                    map.insert(format!("{module}::{name}"), sig);
                    cur = None;
                }
            }
        }
    }
    map
}

/// Function declarations of the C header, key = function name.
fn c_decls() -> BTreeMap<String, String> {
    let text = std::fs::read_to_string("capi/include/ricemath_teos10.h").unwrap();
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let l = line.trim();
        if l.ends_with(");")
            && !l.starts_with('#')
            && !l.starts_with('*')
            && !l.starts_with("typedef")
        {
            let head = l.split('(').next().unwrap();
            let name = head.rsplit([' ', '*']).next().unwrap().to_string();
            map.insert(name, norm(l));
        }
    }
    map
}

fn render() -> String {
    let mut s = String::new();
    for (k, v) in signatures() {
        writeln!(s, "sig {k} = {v}").unwrap();
    }
    for (k, v) in c_decls() {
        writeln!(s, "cdecl {k} = {v}").unwrap();
    }
    for (k, v) in values() {
        writeln!(s, "{k} = {v}").unwrap();
    }
    s
}

/// Prints the data. The command in the header of this file writes it to the data file.
#[test]
#[ignore = "prints the data for tests/data/plain_api.txt"]
fn print_plain_api_data() {
    println!();
    print!("{}", render());
}

/// Given the pinned data, when a signature, a C declaration or a result bit changed or is
/// missing, then the test fails and names the function.
#[test]
fn plain_api_unchanged() {
    let data = std::fs::read_to_string(DATA).unwrap();
    let mut now: BTreeMap<String, String> = BTreeMap::new();
    for l in render().lines() {
        let (k, v) = l.split_once(" = ").unwrap();
        now.insert(k.to_string(), v.to_string());
    }
    let mut bad = Vec::new();
    let mut count = 0;
    for l in data.lines() {
        let (k, v) = l.split_once(" = ").expect("data line");
        count += 1;
        match now.get(k) {
            None => bad.push(format!("missing: {k}")),
            Some(x) if x != v => bad.push(format!("changed: {k}\n  pinned {v}\n  now    {x}")),
            _ => {}
        }
    }
    assert!(count > 300, "data too short: {count} lines");
    assert!(bad.is_empty(), "plain API changed:\n{}", bad.join("\n"));
}

/// Given a pinned entry, when the function is removed, then the comparison names it.
#[test]
fn removed_function_is_named() {
    let now = signatures();
    assert!(now.contains_key("ct_props::rho"));
    let mut data = std::fs::read_to_string(DATA).unwrap();
    data.push_str("sig salinity::no_such_function = pub fn no_such_function() -> u8\n");
    let missing: Vec<_> = data
        .lines()
        .filter_map(|l| l.strip_prefix("sig "))
        .filter_map(|l| l.split_once(" = "))
        .filter(|(k, _)| !now.contains_key(*k))
        .map(|(k, _)| k.to_string())
        .collect();
    assert_eq!(missing, vec!["salinity::no_such_function".to_string()]);
}

/// Given a manifest dependency, its libm requirement must select the pinned implementation.
#[test]
fn libm_version_is_exact() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut folders = vec![root.to_path_buf()];
    let mut found = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if !matches!(
                    path.file_name().and_then(|n| n.to_str()),
                    Some("vendor" | "target" | ".git" | "node_modules" | ".venv")
                ) {
                    folders.push(path);
                }
            } else if path.file_name().is_some_and(|n| n == "Cargo.toml") {
                let text = std::fs::read_to_string(&path).unwrap();
                for line in text.lines().map(str::trim) {
                    if line.starts_with("libm ") || line.starts_with("libm=") {
                        assert!(line.contains("\"=0.2.16\""), "{}: {line}", path.display());
                        assert!(
                            !line.contains("force-soft-floats"),
                            "{}: {line}",
                            path.display()
                        );
                        found += 1;
                    }
                }
            }
        }
    }
    assert!(found > 0, "no libm dependency checked");
}

/// Aggregate calls are covered alongside the stored scalar results.
#[test]
fn aggregate_plain_calls() {
    let (s, t, p) = (35.0_f64, 10.0_f64, 100.0_f64);
    let ct = conservative::ct_from_t(s, t, p).unwrap();
    for result in [
        flat(conservative::ct_first_derivatives(s, t)),
        flat(conservative::ct_first_derivatives_wrt_t(s, t, p)),
        flat(conservative::pt_first_derivatives(s, ct)),
        flat(freezing::ct_freezing_first_derivatives(s, p)),
    ] {
        assert!(!result.contains("err"));
    }
    let (sa, temp, pressure) = ([s, s + 0.1], [ct, ct - 0.1], [p, p + 100.0]);
    let (mut out, mut mid, mut ratio) = ([0.0], [0.0], [0.0]);
    stability::n_squared_profile(&sa, &temp, &pressure, 9.8, &mut out, &mut mid).unwrap();
    assert_eq!(
        out[0].to_bits(),
        stability::n_squared(
            sa[0],
            temp[0],
            pressure[0],
            sa[1],
            temp[1],
            pressure[1],
            9.8
        )
        .unwrap()
        .to_bits()
    );
    stability::turner_profile(&sa, &temp, &pressure, &mut out, &mut ratio, &mut mid).unwrap();
    assert_eq!(
        out[0].to_bits(),
        stability::turner_angle(sa[0], temp[0], pressure[0], sa[1], temp[1], pressure[1])
            .unwrap()
            .to_bits()
    );
    let mut stream = [0.0; 2];
    geostrophy::geo_strf_dyn_height_trapz(&sa, &temp, &pressure, p, &mut stream).unwrap();
    assert!(stream.iter().all(|v| v.is_finite()));
    geostrophy::geo_strf_montgomery_trapz(&sa, &temp, &pressure, p, &mut stream).unwrap();
    assert!(stream.iter().all(|v| v.is_finite()));
}

// not here: batch_kernel: kernel selector gives text; tested in tests/batch.rs
// not here: error_kind: C status decoder has exact integer tests in capi/tests/smoke.c
// not here: error_kind_name: C status decoder gives text; tested in capi/tests/smoke.c
// not here: version: C version accessor gives text; tested in capi/tests/smoke.c
// not here: note_text: C uncertainty note accessor gives text; tested in capi/tests/uncertain_abi.rs
// not here: status_code: error enum conversion gives exact integers; tested in tests/bulk.rs
// not here: function_count: metadata count has no numeric inputs; tested in tests/bulk.rs
// not here: function_id: metadata lookup accepts text; tested in tests/bulk.rs
// not here: function_info: metadata lookup returns descriptors; tested in tests/bulk.rs
// not here: call_batch: column dispatcher delegates to scalar functions; tested in tests/bulk.rs
// not here: call_batch_stats: statistics dispatcher delegates to scalar functions; tested in tests/bulk_stats.rs
// not here: bulk_call: C column dispatcher delegates to scalar functions; tested in capi/tests/bulk.rs
// not here: bulk_call_stats: C statistics dispatcher; tested in capi/tests/bulk_stats.rs
// not here: bulk_function_id: C metadata lookup accepts text; tested in capi/tests/bulk.rs
// not here: bulk_input_count: C metadata lookup gives exact integers; tested in capi/tests/bulk.rs
// not here: bulk_output_count: C metadata lookup gives exact integers; tested in capi/tests/bulk.rs
// not here: bulk_stats_merge: C accumulator helper; tested in capi/tests/bulk_stats.rs
// not here: bulk_stats_size: C buffer size helper gives exact integers; tested in capi/tests/bulk_stats.rs
// not here: bulk_summary_merge: C summary helper; tested in capi/tests/bulk_stats.rs
