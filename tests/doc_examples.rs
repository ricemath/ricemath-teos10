//! README and guide examples and the complete crate-root function index.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_teos10::Error> {
    use ricemath_teos10::{ct_from_t, pt0_from_t, rho_t};
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // In-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // Sea pressure, dbar
    let density = rho_t(sa, t, p)?; // kg/m^3
    let pt = pt0_from_t(sa, t, p)?; // Potential temperature at 0 dbar, degrees C
    let ct = ct_from_t(sa, t, p)?; // Conservative Temperature, degrees C
    assert!(density.is_finite() && pt.is_finite() && ct.is_finite());
    assert!(pt < t);
    Ok(())
}

/// Counts the Rust blocks of `page`; each must be the body of a test in this file.
fn count_tested_blocks(page: &str) -> usize {
    let tests = include_str!("doc_examples.rs");
    let blocks = page.split("```rust\n").skip(1);
    blocks
        .map(|block| {
            let body = block.split("```").next().unwrap();
            let indented: Vec<_> = body.lines().map(|line| format!("    {line}\n")).collect();
            assert!(
                tests.contains(&indented.concat()),
                "Rust block needs a test"
            );
        })
        .fold(0, |count, ()| count + 1)
}

#[test]
fn readme_rust_blocks_match_test_bodies() {
    // Given the README, when Rust blocks are extracted, then each has a runnable test body.
    assert_eq!(count_tested_blocks(include_str!("../README.md")), 1);
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when reading the index, then every function has its own row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let mut count = 0;
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if declaration.starts_with("error::") || declaration.starts_with("float::") {
            continue;
        }
        let (_, names) = declaration.split_once("::").unwrap();
        for name in names.split(|c: char| c == '{' || c == '}' || c == ',' || c.is_whitespace()) {
            if !name.is_empty() {
                assert!(
                    readme.contains(&format!("| `{name}` |")),
                    "missing index row: {name}"
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 38);
}

#[test]
fn seawater_density_and_sound_speed_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_teos10::{alpha_wrt_t, beta_const_t, kappa_t, rho_t, sound_speed_t};
    use std::io::Write;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let rho = rho_t(sa, t, p)?; // kg/m^3
    let c = sound_speed_t(sa, t, p)?; // m/s
    let alpha = alpha_wrt_t(sa, t, p)?; // 1/K
    let beta = beta_const_t(sa, t, p)?; // kg/g
    let kappa = kappa_t(sa, t, p)?; // 1/Pa
    writeln!(std::io::stdout(), "rho = {rho} kg/m^3, c = {c} m/s")?;
    writeln!(
        std::io::stdout(),
        "alpha = {alpha}, beta = {beta}, kappa = {kappa}"
    )?;
    assert!((rho - 1031.3).abs() < 0.1 && (c - 1506.0).abs() < 1.0);
    Ok(())
}

#[test]
fn potential_and_conservative_temperature_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_teos10::{
        ct_from_t, pot_enthalpy_from_pt, pt_from_ct, pt_from_t, pt0_from_t, t_from_ct,
    };
    use std::io::Write;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let pt0 = pt0_from_t(sa, t, p)?; // potential temperature at 0 dbar, degrees C
    let pt500 = pt_from_t(sa, t, p, 500.0)?; // reference pressure 500 dbar
    let ct = ct_from_t(sa, t, p)?; // Conservative Temperature, degrees C
    let h0 = pot_enthalpy_from_pt(sa, pt0)?; // J/kg
    writeln!(
        std::io::stdout(),
        "pt0 = {pt0}, pt500 = {pt500}, CT = {ct}, h0 = {h0}"
    )?;
    let back_pt = pt_from_ct(sa, ct)?;
    let insitu_again = t_from_ct(sa, ct, p)?;
    writeln!(
        std::io::stdout(),
        "pt = {back_pt}, t = {insitu_again} degrees C"
    )?;
    assert!((back_pt - pt0).abs() < 1e-9 && (insitu_again - t).abs() < 1e-9);
    Ok(())
}

#[test]
fn practical_reference_and_absolute_salinity_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_teos10::{sa_from_sp, sp_from_sa, sp_from_sr, sr_from_sp};
    use std::io::Write;
    let sp = 35.0_f64; // Practical Salinity, dimensionless
    let delta_sa = 0.0; // Absolute Salinity Anomaly, g/kg (0 gives Reference Salinity)
    let sr = sr_from_sp(sp)?; // g/kg
    let sa = sa_from_sp(sp, delta_sa)?; // g/kg
    writeln!(std::io::stdout(), "SR = {sr} g/kg, SA = {sa} g/kg")?;
    let back = sp_from_sa(sa, delta_sa)?;
    let also = sp_from_sr(sr)?;
    writeln!(std::io::stdout(), "SP = {back}, {also}")?;
    assert!((sr - 35.165_04).abs() < 1e-9 && (back - sp).abs() < 1e-9);
    Ok(())
}

#[test]
fn seawater_entropy_enthalpy_and_heat_capacity_block_1() -> Result<(), Box<dyn core::error::Error>>
{
    use ricemath_teos10::{cp_t, enthalpy_t, entropy_t, internal_energy_t};
    use std::io::Write;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let eta = entropy_t(sa, t, p)?; // J/(kg K)
    let h = enthalpy_t(sa, t, p)?; // J/kg
    let u = internal_energy_t(sa, t, p)?; // J/kg
    let cp = cp_t(sa, t, p)?; // J/(kg K)
    writeln!(
        std::io::stdout(),
        "entropy = {eta} J/(kg K), cp = {cp} J/(kg K)"
    )?;
    writeln!(std::io::stdout(), "h = {h} J/kg, u = {u} J/kg")?;
    assert!(cp > 0.0 && h > u);
    Ok(())
}

#[test]
fn guide_rust_blocks_match_test_bodies() {
    // Given the guide pages, when Rust blocks are extracted, then each has a runnable test body.
    for page in [
        include_str!("../docs/guide/seawater-density-and-sound-speed.md"),
        include_str!("../docs/guide/potential-and-conservative-temperature.md"),
        include_str!("../docs/guide/practical-reference-and-absolute-salinity.md"),
        include_str!("../docs/guide/seawater-entropy-enthalpy-and-heat-capacity.md"),
    ] {
        assert_eq!(count_tested_blocks(page), 1);
    }
}
