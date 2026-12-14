//! Replays each function example of docs/matlab.md through the Rust library and compares it
//! with the printed result on the page (the MATLAB gate step runs the same blocks in Octave).

use ricemath_teos10 as r;

/// Formats `x` like the C format `%.12g`.
fn fmt_g12(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    let sci = format!("{x:.11e}");
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    if !(-4..12).contains(&exp) {
        let mant = if mant.contains('.') {
            mant.trim_end_matches('0').trim_end_matches('.')
        } else {
            mant
        };
        let sign = if exp < 0 { '-' } else { '+' };
        return format!("{mant}e{sign}{:02}", exp.abs());
    }
    let decimals = usize::try_from(11 - exp).unwrap();
    let fixed = format!("{x:.decimals$}");
    if fixed.contains('.') {
        fixed
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        fixed
    }
}

/// Returns the numbers of one argument list; `[a b c]` is one list argument.
fn parse_args(text: &str) -> Vec<Vec<f64>> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        if let Some(stripped) = rest.strip_prefix('[') {
            let (list, tail) = stripped.split_once(']').unwrap();
            out.push(
                list.split_whitespace()
                    .map(|v| v.parse().unwrap())
                    .collect(),
            );
            rest = tail.trim_start_matches(',').trim();
        } else {
            let (item, tail) = rest.split_once(',').unwrap_or((rest, ""));
            out.push(vec![item.trim().parse().unwrap()]);
            rest = tail.trim();
        }
    }
    out
}

macro_rules! f3 {
    ($f:path, $a:expr) => {
        vec![$f($a[0][0], $a[1][0], $a[2][0]).unwrap()]
    };
}
macro_rules! f2 {
    ($f:path, $a:expr) => {
        vec![$f($a[0][0], $a[1][0]).unwrap()]
    };
}

/// Calls the Rust function `name` with the parsed MATLAB arguments `a`.
fn call(name: &str, a: &[Vec<f64>]) -> Vec<f64> {
    let order = |v: f64| v as u32;
    match name {
        "gibbs" => vec![
            r::gibbs(
                order(a[0][0]),
                order(a[1][0]),
                order(a[2][0]),
                a[3][0],
                a[4][0],
                a[5][0],
            )
            .unwrap(),
        ],
        "gibbs_ice" => {
            vec![r::gibbs_ice(order(a[0][0]), order(a[1][0]), a[2][0], a[3][0]).unwrap()]
        }
        "pt_from_t" => vec![r::pt_from_t(a[0][0], a[1][0], a[2][0], a[3][0]).unwrap()],
        "pt0_from_t" => f3!(r::pt0_from_t, a),
        "pot_enthalpy_from_pt" => f2!(r::pot_enthalpy_from_pt, a),
        "ct_from_pt" => f2!(r::ct_from_pt, a),
        "pt_from_ct" => f2!(r::pt_from_ct, a),
        "ct_from_t" => f3!(r::ct_from_t, a),
        "t_from_ct" => f3!(r::t_from_ct, a),
        "rho_t" => f3!(r::rho_t, a),
        "specvol_t" => f3!(r::specvol_t, a),
        "alpha_wrt_t" => f3!(r::alpha_wrt_t, a),
        "beta_const_t" => f3!(r::beta_const_t, a),
        "kappa_t" => f3!(r::kappa_t, a),
        "kappa_const_t" => f3!(r::kappa_const_t, a),
        "sound_speed_t" => f3!(r::sound_speed_t, a),
        "entropy_t" => f3!(r::entropy_t, a),
        "enthalpy_t" => f3!(r::enthalpy_t, a),
        "internal_energy_t" => f3!(r::internal_energy_t, a),
        "cp_t" => f3!(r::cp_t, a),
        "rho" => f3!(r::rho, a),
        "specvol" => f3!(r::specvol, a),
        "alpha" => f3!(r::alpha, a),
        "beta" => f3!(r::beta, a),
        "sound_speed" => f3!(r::sound_speed, a),
        "sigma0" => f2!(r::sigma0, a),
        "sr_from_sp" => vec![r::sr_from_sp(a[0][0]).unwrap()],
        "sp_from_sr" => vec![r::sp_from_sr(a[0][0]).unwrap()],
        "sa_from_sp" => f2!(r::sa_from_sp, a),
        "sp_from_sa" => f2!(r::sp_from_sa, a),
        "chem_potential_water_t" => f3!(r::chem_potential_water_t, a),
        "chem_potential_relative_t" => f3!(r::chem_potential_relative_t, a),
        "dilution_coefficient_t" => f3!(r::dilution_coefficient_t, a),
        "rho_ice" => f2!(r::rho_ice, a),
        "t_freezing" => f2!(r::t_freezing, a),
        "ct_freezing" => f2!(r::ct_freezing, a),
        "n_squared" => vec![
            r::n_squared(
                a[0][0], a[1][0], a[2][0], a[3][0], a[4][0], a[5][0], a[6][0],
            )
            .unwrap(),
        ],
        "n_squared_profile" => {
            let mut n2 = vec![0.0; a[0].len() - 1];
            let mut mid = vec![0.0; a[0].len() - 1];
            r::n_squared_profile(&a[0], &a[1], &a[2], a[3][0], &mut n2, &mut mid).unwrap();
            n2
        }
        _ => panic!("no replay for {name}"),
    }
}

/// Returns the code and output blocks of the example of each `### ` section.
fn examples(page: &str) -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    for section in page.split("\n### `").skip(1) {
        let name = section.split('`').next().unwrap().to_string();
        let Some((_, after)) = section.split_once("  ```matlab\n") else {
            continue;
        };
        let (code, rest) = after.split_once("  ```\n").unwrap();
        let (_, rest) = rest.split_once("  ```text\n").unwrap();
        let (printed, _) = rest.split_once("  ```\n").unwrap();
        let strip = |s: &str| {
            s.lines()
                .map(|l| l.trim_start().to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };
        found.push((name, strip(code), strip(printed)));
    }
    found
}

fn replay(code: &str) -> String {
    let line = code
        .lines()
        .find(|l| l.contains("ricemath.teos10."))
        .unwrap();
    let after = line.split("ricemath.teos10.").nth(1).unwrap();
    let (name, args) = after.split_once('(').unwrap();
    let args = args.rsplit_once(')').unwrap().0;
    let args = args.trim_end_matches(");").trim_end_matches(')');
    let values = call(name, &parse_args(args));
    values
        .iter()
        .map(|v| fmt_g12(*v))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Prints `name`, a tab and the replay of each example, to make a page from its code blocks.
#[test]
#[ignore = "prints values for the page maker"]
fn print_replays() {
    let page = std::fs::read_to_string("docs/matlab.md").unwrap();
    let mut text = String::new();
    for (name, code, _) in examples(&page) {
        text += &format!("{name}\t{}\n", replay(&code).replace('\n', "\\n"));
    }
    std::fs::write("/tmp/rm_fill.tsv", text).unwrap();
}

#[test]
fn page_examples_match_the_library() {
    let page = std::fs::read_to_string("docs/matlab.md").unwrap();
    let all = examples(&page);
    assert!(all.len() >= 38, "each of the 38 functions needs an example");
    for (name, code, printed) in &all {
        let got = replay(code);
        assert_eq!(&got, printed, "example of {name} differs");
    }
}

#[test]
fn every_library_function_has_a_section() {
    let page = std::fs::read_to_string("docs/matlab.md").unwrap();
    let names: Vec<String> = examples(&page).into_iter().map(|e| e.0).collect();
    for f in [
        "gibbs",
        "pt_from_t",
        "pt0_from_t",
        "pot_enthalpy_from_pt",
        "ct_from_pt",
        "pt_from_ct",
        "ct_from_t",
        "t_from_ct",
        "rho_t",
        "specvol_t",
        "alpha_wrt_t",
        "beta_const_t",
        "kappa_t",
        "kappa_const_t",
        "sound_speed_t",
        "entropy_t",
        "enthalpy_t",
        "internal_energy_t",
        "cp_t",
        "rho",
        "specvol",
        "alpha",
        "beta",
        "sound_speed",
        "sigma0",
        "sr_from_sp",
        "sp_from_sr",
        "sa_from_sp",
        "sp_from_sa",
        "chem_potential_water_t",
        "chem_potential_relative_t",
        "dilution_coefficient_t",
        "gibbs_ice",
        "rho_ice",
        "t_freezing",
        "ct_freezing",
        "n_squared",
        "n_squared_profile",
    ] {
        assert!(names.iter().any(|n| n == f), "no section for {f}");
    }
}

#[test]
fn format_matches_c_percent_g() {
    assert_eq!(fmt_g12(35.16504), "35.16504");
    assert_eq!(fmt_g12(1031.432762771), "1031.43276277");
    assert_eq!(fmt_g12(0.000012345), "1.2345e-05");
    assert_eq!(fmt_g12(-2.0), "-2");
}
