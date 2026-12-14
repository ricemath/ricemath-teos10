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
    let result = rho_t(sa, 10.0, 1000.0);
    match &result {
        Ok(density) => println!("{density:.4}"),
        Err(error) => println!("{error}"),
    }
    result.map(|_density| ())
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

fn readme_example_chem_potential_relative_t(out: &mut String) -> Result<(), ricemath_teos10::Error> {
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

type Example = fn(&mut String) -> Result<(), ricemath_teos10::Error>;

/// Each README example with its name, in the order of the README.
const EXAMPLES: [(&str, Example); 40] = [
    ("quick1", readme_example_quick1),
    ("quick2", readme_example_quick2),
    ("gibbs", readme_example_gibbs),
    ("pt_from_t", readme_example_pt_from_t),
    ("pt0_from_t", readme_example_pt0_from_t),
    ("pot_enthalpy_from_pt", readme_example_pot_enthalpy_from_pt),
    ("ct_from_pt", readme_example_ct_from_pt),
    ("pt_from_ct", readme_example_pt_from_ct),
    ("ct_from_t", readme_example_ct_from_t),
    ("t_from_ct", readme_example_t_from_ct),
    ("rho_t", readme_example_rho_t),
    ("specvol_t", readme_example_specvol_t),
    ("alpha_wrt_t", readme_example_alpha_wrt_t),
    ("beta_const_t", readme_example_beta_const_t),
    ("kappa_t", readme_example_kappa_t),
    ("kappa_const_t", readme_example_kappa_const_t),
    ("sound_speed_t", readme_example_sound_speed_t),
    ("entropy_t", readme_example_entropy_t),
    ("enthalpy_t", readme_example_enthalpy_t),
    ("internal_energy_t", readme_example_internal_energy_t),
    ("cp_t", readme_example_cp_t),
    ("rho", readme_example_rho),
    ("specvol", readme_example_specvol),
    ("alpha", readme_example_alpha),
    ("beta", readme_example_beta),
    ("sound_speed", readme_example_sound_speed),
    ("sigma0", readme_example_sigma0),
    ("sr_from_sp", readme_example_sr_from_sp),
    ("sp_from_sr", readme_example_sp_from_sr),
    ("sa_from_sp", readme_example_sa_from_sp),
    ("sp_from_sa", readme_example_sp_from_sa),
    ("chem_potential_water_t", readme_example_chem_potential_water_t),
    ("chem_potential_relative_t", readme_example_chem_potential_relative_t),
    ("dilution_coefficient_t", readme_example_dilution_coefficient_t),
    ("gibbs_ice", readme_example_gibbs_ice),
    ("rho_ice", readme_example_rho_ice),
    ("t_freezing", readme_example_t_freezing),
    ("ct_freezing", readme_example_ct_freezing),
    ("n_squared", readme_example_n_squared),
    ("n_squared_profile", readme_example_n_squared_profile),
];

#[test]
fn readme_examples_print_their_result() {
    // Given each README example, when it runs, then it prints the block after it.
    let mut wrong = Vec::new();
    for (index, (key, example)) in EXAMPLES.iter().enumerate() {
        let mut out = String::new();
        let _ignored = example(&mut out);
        if out != readme_output(index) {
            wrong.push(format!("@@{key}\n{out}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.concat());
}

/// The number of Rust blocks in the README: 1 import line and the examples.
const README_RUST_BLOCKS: usize = 41;
