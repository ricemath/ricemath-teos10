//! Replay both fixture files through the root API and print deterministic JSON.
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};

use ricemath_teos10::{self as teos, Error, Float};

type Fallible<T> = Result<T, Box<dyn core::error::Error>>;

#[derive(Debug, Default)]
struct Summary {
    rows: usize,
    error_rows: usize,
    max_error: f64,
    max_k: f64,
    x_rows: usize,
}

impl core::fmt::Display for Summary {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{{\"rows\":{},\"error_rows\":{},\"max_error\":{:.3},\"max_k\":{:.3},\"x_rows\":{}}}",
            self.rows, self.error_rows, self.max_error, self.max_k, self.x_rows
        )
    }
}

fn evaluate<T: Float>(name: &str, order: [u32; 3], args: [T; 7]) -> Result<T, Error> {
    let [a, b, c, d, e, f, g] = args;
    let [ns, nt, np] = order;
    macro_rules! calls {
        ($($name:ident $args:tt),+ $(,)?) => {
            match name {
                $(stringify!($name) => teos::$name $args,)+
                _ => return Err(Error::InvalidInput { name: "function", reason: "unknown fixture function" }),
            }
        };
    }
    calls!(
        gibbs(ns, nt, np, a, b, c),
        pt_from_t(a, b, c, d),
        pt0_from_t(a, b, c),
        rho_t(a, b, c),
        specvol_t(a, b, c),
        alpha_wrt_t(a, b, c),
        beta_const_t(a, b, c),
        kappa_t(a, b, c),
        kappa_const_t(a, b, c),
        sound_speed_t(a, b, c),
        entropy_t(a, b, c),
        enthalpy_t(a, b, c),
        internal_energy_t(a, b, c),
        cp_t(a, b, c),
        pot_enthalpy_from_pt(a, b),
        ct_from_pt(a, b),
        pt_from_ct(a, b),
        ct_from_t(a, b, c),
        t_from_ct(a, b, c),
        sr_from_sp(a),
        sp_from_sr(a),
        sa_from_sp(a, b),
        sp_from_sa(a, b),
        chem_potential_water_t(a, b, c),
        chem_potential_relative_t(a, b, c),
        dilution_coefficient_t(a, b, c),
        gibbs_ice(ns, nt, a, b),
        rho_ice(a, b),
        rho(a, b, c),
        specvol(a, b, c),
        alpha(a, b, c),
        beta(a, b, c),
        sound_speed(a, b, c),
        sigma0(a, b),
        t_freezing(a, b),
        ct_freezing(a, b),
        n_squared(a, b, c, d, e, f, g),
    )
}

fn report<T: Float>(file: &str) -> Fallible<BTreeMap<String, Summary>> {
    let text = fs::read_to_string(format!(
        "{}/tests/fixtures/{file}",
        env!("CARGO_MANIFEST_DIR")
    ))?;
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\to_dec\tscale\tk\tx")
    );
    let mut summaries = BTreeMap::<String, Summary>::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let [
            name,
            variant,
            a,
            b,
            c,
            d,
            e,
            f,
            g,
            error,
            oracle,
            _,
            scale,
            k,
            x,
        ]: [&str; 15] = fields.try_into().map_err(|_| "bad fixture column count")?;
        let mut args = [T::ZERO; 7];
        for (arg, field) in args.iter_mut().zip([a, b, c, d, e, f, g]) {
            if field != "-" {
                *arg = T::from_f64(field.parse()?);
            }
        }
        let mut order = [0; 3];
        if variant != "-" {
            for (part, field) in order.iter_mut().zip(variant.split(',')) {
                *part = field.parse()?;
            }
        }
        let got = evaluate(name, order, args);
        let summary = summaries.entry(name.to_string()).or_default();
        summary.rows += 1;
        if error != "-" {
            summary.error_rows += 1;
            let correct = match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => error == "NoValue" && matches!(got, Err(Error::NoValue { .. })),
            };
            assert!(correct, "{file}: {line}: expected {error}, got {got:?}");
            continue;
        }
        let y = got?.to_f64();
        let oracle: f64 = oracle.parse()?;
        let unit = T::EPSILON.to_f64() * scale.parse::<f64>()?;
        let k: f64 = k.parse()?;
        let err = (y - oracle).abs();
        assert!(err <= k * unit, "{file}: {line}: route O, got {y}");
        if unit > 0.0 {
            summary.max_error = summary.max_error.max(err / unit);
        }
        summary.max_k = summary.max_k.max(k);
        if x != "-" {
            let x: f64 = x.parse()?;
            assert!(
                (y - x).abs() <= k * unit + (x - oracle).abs(),
                "{file}: {line}: route X, got {y}"
            );
            summary.x_rows += 1;
        }
    }
    assert_eq!(summaries.len(), 37);
    Ok(summaries)
}

fn main() -> Fallible<()> {
    let f64_report = report::<f64>("values.tsv")?;
    let f32_report = report::<f32>("values_f32.tsv")?;
    assert!(f64_report.keys().eq(f32_report.keys()));
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{{")?;
    for (i, ((name, wide), (_, narrow))) in f64_report.iter().zip(&f32_report).enumerate() {
        let comma = if i + 1 == f64_report.len() { "" } else { "," };
        writeln!(
            out,
            "  \"{name}\": {{\"f64\":{wide},\"f32\":{narrow}}}{comma}"
        )?;
    }
    writeln!(out, "}}")?;
    out.flush()?;
    Ok(())
}
