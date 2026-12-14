//! README and guide examples and the complete crate-root function index.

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
    assert_eq!(
        count_tested_blocks(include_str!("../README.md")),
        README_RUST_BLOCKS
    );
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
                    readme.contains(&format!("| [`{name}`](#{name}) |")),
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
fn seawater_gibbs_derivatives_and_chemical_potentials_block_1()
-> Result<(), Box<dyn core::error::Error>> {
    use ricemath_teos10::{
        chem_potential_relative_t, chem_potential_water_t, dilution_coefficient_t, gibbs,
    };
    use std::io::Write;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let g = gibbs(0, 0, 0, sa, t, p)?; // Gibbs energy, J/kg
    let g_p = gibbs(0, 0, 1, sa, t, p)?; // pressure derivative, m^3/kg
    let mu_w = chem_potential_water_t(sa, t, p)?; // J/g
    let mu = chem_potential_relative_t(sa, t, p)?; // J/g
    let dilution = dilution_coefficient_t(sa, t, p)?; // J/g
    writeln!(
        std::io::stdout(),
        "g = {g} J/kg, 1/g_p = {} kg/m^3",
        1.0 / g_p
    )?;
    writeln!(
        std::io::stdout(),
        "mu_w = {mu_w} J/g, mu = {mu} J/g, dilution = {dilution} J/g"
    )?;
    assert!(g_p > 0.0 && mu_w.is_finite() && mu.is_finite() && dilution.is_finite());
    Ok(())
}

#[test]
fn ice_density_and_seawater_freezing_temperature_block_1() -> Result<(), Box<dyn core::error::Error>>
{
    use ricemath_teos10::{ct_freezing, gibbs_ice, rho_ice, t_freezing};
    use std::io::Write;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let p = 0.0; // sea pressure, dbar
    let t_f = t_freezing(sa, p)?; // in-situ freezing temperature, degrees C
    let ct_f = ct_freezing(sa, p)?; // Conservative freezing temperature, degrees C
    let ice = rho_ice(-10.0_f64, p)?; // ice Ih density, kg/m^3
    let volume = gibbs_ice(0, 1, -10.0_f64, p)?; // specific volume, m^3/kg
    writeln!(std::io::stdout(), "t_f = {t_f}, ct_f = {ct_f} degrees C")?;
    writeln!(std::io::stdout(), "ice = {ice} kg/m^3")?;
    assert!(t_f < t_freezing(0.0_f64, p)? && (1.0 / volume - ice).abs() < 1e-9);
    Ok(())
}

#[test]
fn buoyancy_frequency_from_water_column_profile_block_1() -> Result<(), Box<dyn core::error::Error>>
{
    use ricemath_teos10::{n_squared, n_squared_profile};
    use std::io::Write;
    let sa = [35.0_f64, 35.0, 35.0]; // Absolute Salinity, g/kg
    let ct = [10.0, 7.0, 5.0]; // Conservative Temperature, degrees C
    let p = [0.0, 500.0, 1000.0]; // sea pressure, dbar
    let grav = 9.81; // m/s^2, supplied by you
    let mut n2 = [0.0; 2]; // N^2, 1/s^2
    let mut p_mid = [0.0; 2]; // midpoint pressures, dbar
    n_squared_profile(&sa, &ct, &p, grav, &mut n2, &mut p_mid)?;
    let pair = n_squared(sa[0], ct[0], p[0], sa[1], ct[1], p[1], grav)?;
    writeln!(std::io::stdout(), "N2 = {n2:?} 1/s^2 at {p_mid:?} dbar")?;
    assert!(n2[0] > 0.0 && (n2[0] - pair).abs() < 1e-18);
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given README.md and the guide pages, when each relative link is followed, then the file exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        files.push(entry.unwrap().path());
    }
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let base = file.parent().unwrap();
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap();
            let path = target.split('#').next().unwrap();
            let path = path
                .strip_prefix("https://github.com/ricemath/ricemath-teos10/blob/main/")
                .unwrap_or(path);
            if path.is_empty() || path.contains("://") {
                continue;
            }
            assert!(
                base.join(path).exists(),
                "{} links to missing {path}",
                file.display()
            );
        }
    }
}

#[test]
fn guide_index_lists_every_page() {
    // Given docs/guide, when index.md is read, then it links every other page.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    let index = std::fs::read_to_string(root.join("index.md")).unwrap();
    for entry in std::fs::read_dir(&root).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        assert!(
            name == "index.md" || index.contains(&format!("({name})")),
            "{name}"
        );
    }
}

#[test]
fn guide_rust_blocks_match_test_bodies() {
    // Given the guide pages, when Rust blocks are extracted, then each has a runnable test body.
    for page in [
        include_str!("../docs/guide/seawater-gibbs-derivatives-and-chemical-potentials.md"),
        include_str!("../docs/guide/ice-density-and-seawater-freezing-temperature.md"),
        include_str!("../docs/guide/buoyancy-frequency-from-water-column-profile.md"),
        include_str!("../docs/guide/seawater-density-and-sound-speed.md"),
        include_str!("../docs/guide/potential-and-conservative-temperature.md"),
        include_str!("../docs/guide/practical-reference-and-absolute-salinity.md"),
        include_str!("../docs/guide/seawater-entropy-enthalpy-and-heat-capacity.md"),
    ] {
        assert_eq!(count_tested_blocks(page), 1);
    }
}

// ---- README examples (made by a generator from the README blocks)

/// Returns the printed-result block that follows the Rust block `index` of the README.
fn readme_output(index: usize) -> &'static str {
    let readme = include_str!("../README.md");
    let block = readme.split("```rust\n").nth(index + 2).unwrap();
    let after = block.split("```text\n").nth(1).unwrap();
    after.split("```").next().unwrap()
}

fn readme_example_quick1(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::{ct_from_t, pt0_from_t, rho_t};
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // In-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // Sea pressure, dbar
    let density = rho_t(sa, t, p)?; // kg/m^3
    let pt = pt0_from_t(sa, t, p)?; // Potential temperature at 0 dbar, degrees C
    let ct = ct_from_t(sa, t, p)?; // Conservative Temperature, degrees C
    println!("{density:.4} {pt:.4} {ct:.4}");
    Ok(())
}

fn readme_example_quick2(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::rho_t;
    let sa = -1.0_f64; // Absolute Salinity, g/kg: a negative value is not allowed
    match rho_t(sa, 10.0, 1000.0) {
        Ok(density) => println!("{density:.4}"),
        Err(error) => println!("{error}"),
    }
    Ok(())
}

fn readme_example_gibbs(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::gibbs;
    let ns = 0; // salinity derivative order
    let nt = 0; // temperature derivative order
    let np = 0; // pressure derivative order
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = gibbs(ns, nt, np, sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_pt_from_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::pt_from_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let p_ref = 0.0; // reference sea pressure, dbar
    let result = pt_from_t(sa, t, p, p_ref)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_pt0_from_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::pt0_from_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = pt0_from_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_pot_enthalpy_from_pt(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::pot_enthalpy_from_pt;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let pt = 10.0; // potential temperature, degrees C
    let result = pot_enthalpy_from_pt(sa, pt)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_ct_from_pt(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::ct_from_pt;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let pt = 10.0; // potential temperature, degrees C
    let result = ct_from_pt(sa, pt)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_pt_from_ct(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::pt_from_ct;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let ct = 9.5; // Conservative Temperature, degrees C
    let result = pt_from_ct(sa, ct)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_ct_from_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::ct_from_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = ct_from_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_t_from_ct(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::t_from_ct;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let ct = 9.5; // Conservative Temperature, degrees C
    let p = 1000.0; // sea pressure, dbar
    let result = t_from_ct(sa, ct, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_rho_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::rho_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = rho_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_specvol_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::specvol_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = specvol_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_alpha_wrt_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::alpha_wrt_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = alpha_wrt_t(sa, t, p)?;
    println!("{result:.6e}");
    Ok(())
}

fn readme_example_beta_const_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::beta_const_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = beta_const_t(sa, t, p)?;
    println!("{result:.6e}");
    Ok(())
}

fn readme_example_kappa_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::kappa_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = kappa_t(sa, t, p)?;
    println!("{result:.6e}");
    Ok(())
}

fn readme_example_kappa_const_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::kappa_const_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = kappa_const_t(sa, t, p)?;
    println!("{result:.6e}");
    Ok(())
}

fn readme_example_sound_speed_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::sound_speed_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = sound_speed_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_entropy_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::entropy_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = entropy_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_enthalpy_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::enthalpy_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = enthalpy_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_internal_energy_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::internal_energy_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = internal_energy_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_cp_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::cp_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = cp_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_rho(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::rho;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let ct = 9.5; // Conservative Temperature, degrees C
    let p = 1000.0; // sea pressure, dbar
    let result = rho(sa, ct, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_specvol(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::specvol;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let ct = 9.5; // Conservative Temperature, degrees C
    let p = 1000.0; // sea pressure, dbar
    let result = specvol(sa, ct, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_alpha(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::alpha;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let ct = 9.5; // Conservative Temperature, degrees C
    let p = 1000.0; // sea pressure, dbar
    let result = alpha(sa, ct, p)?;
    println!("{result:.6e}");
    Ok(())
}

fn readme_example_beta(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::beta;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let ct = 9.5; // Conservative Temperature, degrees C
    let p = 1000.0; // sea pressure, dbar
    let result = beta(sa, ct, p)?;
    println!("{result:.6e}");
    Ok(())
}

fn readme_example_sound_speed(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::sound_speed;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let ct = 9.5; // Conservative Temperature, degrees C
    let p = 1000.0; // sea pressure, dbar
    let result = sound_speed(sa, ct, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_sigma0(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::sigma0;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let ct = 9.5; // Conservative Temperature, degrees C
    let result = sigma0(sa, ct)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_sr_from_sp(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::sr_from_sp;
    let sp = 35.0_f64; // Practical Salinity
    let result = sr_from_sp(sp)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_sp_from_sr(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::sp_from_sr;
    let sr = 35.16504_f64; // Reference Salinity, g/kg
    let result = sp_from_sr(sr)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_sa_from_sp(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::sa_from_sp;
    let sp = 35.0_f64; // Practical Salinity
    let delta_sa = 0.02; // Absolute Salinity Anomaly, g/kg
    let result = sa_from_sp(sp, delta_sa)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_sp_from_sa(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::sp_from_sa;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let delta_sa = 0.02; // Absolute Salinity Anomaly, g/kg
    let result = sp_from_sa(sa, delta_sa)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_chem_potential_water_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::chem_potential_water_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = chem_potential_water_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_chem_potential_relative_t(
    out: &mut String,
) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::chem_potential_relative_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = chem_potential_relative_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_dilution_coefficient_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::dilution_coefficient_t;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // in-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // sea pressure, dbar
    let result = dilution_coefficient_t(sa, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_gibbs_ice(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::gibbs_ice;
    let nt = 0; // temperature derivative order
    let np = 0; // pressure derivative order
    let t = -10.0_f64; // ice temperature, degrees C (ITS-90)
    let p = 100.0; // sea pressure, dbar
    let result = gibbs_ice(nt, np, t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_rho_ice(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::rho_ice;
    let t = -10.0_f64; // ice temperature, degrees C (ITS-90)
    let p = 100.0; // sea pressure, dbar
    let result = rho_ice(t, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_t_freezing(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::t_freezing;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let p = 100.0; // sea pressure, dbar
    let result = t_freezing(sa, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_ct_freezing(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::ct_freezing;
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let p = 100.0; // sea pressure, dbar
    let result = ct_freezing(sa, p)?;
    println!("{result:.4}");
    Ok(())
}

fn readme_example_n_squared(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::n_squared;
    let sa1 = 34.9_f64; // Absolute Salinity, upper point, g/kg
    let ct1 = 10.0; // Conservative Temperature, upper point, degrees C
    let p1 = 100.0; // sea pressure, upper point, dbar
    let sa2 = 35.0; // Absolute Salinity, lower point, g/kg
    let ct2 = 9.0; // Conservative Temperature, lower point, degrees C
    let p2 = 200.0; // sea pressure, lower point, dbar
    let grav = 9.81; // gravity, m/s^2
    let result = n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)?;
    println!("{result:.6e}");
    Ok(())
}

fn readme_example_n_squared_profile(out: &mut String) -> Result<(), ricemath_teos10::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_teos10::n_squared_profile;
    let sa = [34.9_f64, 35.0, 35.1]; // Absolute Salinity, g/kg
    let ct = [10.0, 9.0, 8.0]; // Conservative Temperature, degrees C
    let p = [100.0, 200.0, 300.0]; // sea pressure, dbar
    let grav = 9.81_f64; // gravity, m/s^2
    let mut n2 = [0.0; 2]; // output: N^2, 1/s^2
    let mut p_mid = [0.0; 2]; // output: middle pressure, dbar
    n_squared_profile(&sa, &ct, &p, grav, &mut n2, &mut p_mid)?;
    println!("{:.4e} {:.4e} {p_mid:?}", n2[0], n2[1]);
    Ok(())
}

#[test]
fn readme_import_line() {
    use ricemath_teos10::{rho_t, sound_speed_t};
    let _ = (rho_t::<f64>, sound_speed_t::<f64>);
}

#[test]
fn readme_examples_print_their_result() {
    // Given each README example, when it runs, then it prints the block after it.
    let mut wrong = String::new();
    let mut out = String::new();
    assert!(
        readme_example_quick1(&mut out).is_ok(),
        "readme_example_quick1"
    );
    if out != readme_output(0) {
        wrong.push_str(&format!("@@quick1\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_quick2(&mut out).is_ok(),
        "readme_example_quick2"
    );
    if out != readme_output(1) {
        wrong.push_str(&format!("@@quick2\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_gibbs(&mut out).is_ok(),
        "readme_example_gibbs"
    );
    if out != readme_output(2) {
        wrong.push_str(&format!("@@gibbs\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_pt_from_t(&mut out).is_ok(),
        "readme_example_pt_from_t"
    );
    if out != readme_output(3) {
        wrong.push_str(&format!("@@pt_from_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_pt0_from_t(&mut out).is_ok(),
        "readme_example_pt0_from_t"
    );
    if out != readme_output(4) {
        wrong.push_str(&format!("@@pt0_from_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_pot_enthalpy_from_pt(&mut out).is_ok(),
        "readme_example_pot_enthalpy_from_pt"
    );
    if out != readme_output(5) {
        wrong.push_str(&format!("@@pot_enthalpy_from_pt\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_ct_from_pt(&mut out).is_ok(),
        "readme_example_ct_from_pt"
    );
    if out != readme_output(6) {
        wrong.push_str(&format!("@@ct_from_pt\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_pt_from_ct(&mut out).is_ok(),
        "readme_example_pt_from_ct"
    );
    if out != readme_output(7) {
        wrong.push_str(&format!("@@pt_from_ct\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_ct_from_t(&mut out).is_ok(),
        "readme_example_ct_from_t"
    );
    if out != readme_output(8) {
        wrong.push_str(&format!("@@ct_from_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_t_from_ct(&mut out).is_ok(),
        "readme_example_t_from_ct"
    );
    if out != readme_output(9) {
        wrong.push_str(&format!("@@t_from_ct\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_rho_t(&mut out).is_ok(),
        "readme_example_rho_t"
    );
    if out != readme_output(10) {
        wrong.push_str(&format!("@@rho_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_specvol_t(&mut out).is_ok(),
        "readme_example_specvol_t"
    );
    if out != readme_output(11) {
        wrong.push_str(&format!("@@specvol_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_alpha_wrt_t(&mut out).is_ok(),
        "readme_example_alpha_wrt_t"
    );
    if out != readme_output(12) {
        wrong.push_str(&format!("@@alpha_wrt_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_beta_const_t(&mut out).is_ok(),
        "readme_example_beta_const_t"
    );
    if out != readme_output(13) {
        wrong.push_str(&format!("@@beta_const_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_kappa_t(&mut out).is_ok(),
        "readme_example_kappa_t"
    );
    if out != readme_output(14) {
        wrong.push_str(&format!("@@kappa_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_kappa_const_t(&mut out).is_ok(),
        "readme_example_kappa_const_t"
    );
    if out != readme_output(15) {
        wrong.push_str(&format!("@@kappa_const_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_sound_speed_t(&mut out).is_ok(),
        "readme_example_sound_speed_t"
    );
    if out != readme_output(16) {
        wrong.push_str(&format!("@@sound_speed_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_entropy_t(&mut out).is_ok(),
        "readme_example_entropy_t"
    );
    if out != readme_output(17) {
        wrong.push_str(&format!("@@entropy_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_enthalpy_t(&mut out).is_ok(),
        "readme_example_enthalpy_t"
    );
    if out != readme_output(18) {
        wrong.push_str(&format!("@@enthalpy_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_internal_energy_t(&mut out).is_ok(),
        "readme_example_internal_energy_t"
    );
    if out != readme_output(19) {
        wrong.push_str(&format!("@@internal_energy_t\n{out}"));
    }
    let mut out = String::new();
    assert!(readme_example_cp_t(&mut out).is_ok(), "readme_example_cp_t");
    if out != readme_output(20) {
        wrong.push_str(&format!("@@cp_t\n{out}"));
    }
    let mut out = String::new();
    assert!(readme_example_rho(&mut out).is_ok(), "readme_example_rho");
    if out != readme_output(21) {
        wrong.push_str(&format!("@@rho\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_specvol(&mut out).is_ok(),
        "readme_example_specvol"
    );
    if out != readme_output(22) {
        wrong.push_str(&format!("@@specvol\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_alpha(&mut out).is_ok(),
        "readme_example_alpha"
    );
    if out != readme_output(23) {
        wrong.push_str(&format!("@@alpha\n{out}"));
    }
    let mut out = String::new();
    assert!(readme_example_beta(&mut out).is_ok(), "readme_example_beta");
    if out != readme_output(24) {
        wrong.push_str(&format!("@@beta\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_sound_speed(&mut out).is_ok(),
        "readme_example_sound_speed"
    );
    if out != readme_output(25) {
        wrong.push_str(&format!("@@sound_speed\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_sigma0(&mut out).is_ok(),
        "readme_example_sigma0"
    );
    if out != readme_output(26) {
        wrong.push_str(&format!("@@sigma0\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_sr_from_sp(&mut out).is_ok(),
        "readme_example_sr_from_sp"
    );
    if out != readme_output(27) {
        wrong.push_str(&format!("@@sr_from_sp\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_sp_from_sr(&mut out).is_ok(),
        "readme_example_sp_from_sr"
    );
    if out != readme_output(28) {
        wrong.push_str(&format!("@@sp_from_sr\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_sa_from_sp(&mut out).is_ok(),
        "readme_example_sa_from_sp"
    );
    if out != readme_output(29) {
        wrong.push_str(&format!("@@sa_from_sp\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_sp_from_sa(&mut out).is_ok(),
        "readme_example_sp_from_sa"
    );
    if out != readme_output(30) {
        wrong.push_str(&format!("@@sp_from_sa\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_chem_potential_water_t(&mut out).is_ok(),
        "readme_example_chem_potential_water_t"
    );
    if out != readme_output(31) {
        wrong.push_str(&format!("@@chem_potential_water_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_chem_potential_relative_t(&mut out).is_ok(),
        "readme_example_chem_potential_relative_t"
    );
    if out != readme_output(32) {
        wrong.push_str(&format!("@@chem_potential_relative_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_dilution_coefficient_t(&mut out).is_ok(),
        "readme_example_dilution_coefficient_t"
    );
    if out != readme_output(33) {
        wrong.push_str(&format!("@@dilution_coefficient_t\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_gibbs_ice(&mut out).is_ok(),
        "readme_example_gibbs_ice"
    );
    if out != readme_output(34) {
        wrong.push_str(&format!("@@gibbs_ice\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_rho_ice(&mut out).is_ok(),
        "readme_example_rho_ice"
    );
    if out != readme_output(35) {
        wrong.push_str(&format!("@@rho_ice\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_t_freezing(&mut out).is_ok(),
        "readme_example_t_freezing"
    );
    if out != readme_output(36) {
        wrong.push_str(&format!("@@t_freezing\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_ct_freezing(&mut out).is_ok(),
        "readme_example_ct_freezing"
    );
    if out != readme_output(37) {
        wrong.push_str(&format!("@@ct_freezing\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_n_squared(&mut out).is_ok(),
        "readme_example_n_squared"
    );
    if out != readme_output(38) {
        wrong.push_str(&format!("@@n_squared\n{out}"));
    }
    let mut out = String::new();
    assert!(
        readme_example_n_squared_profile(&mut out).is_ok(),
        "readme_example_n_squared_profile"
    );
    if out != readme_output(39) {
        wrong.push_str(&format!("@@n_squared_profile\n{out}"));
    }
    assert!(wrong.is_empty(), "{wrong}");
}

/// The number of Rust blocks in the README: 1 import line and the examples.
const README_RUST_BLOCKS: usize = 41;
