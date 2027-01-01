//! COBOL numeric calls have public CALL forms, aliases and replay coverage.

use std::path::Path;

const FUNCTIONS: [&str; 43] = [
    "adiabatic_lapse_rate_ice",
    "alpha_on_beta",
    "alpha_wrt_t_ice",
    "chem_potential_water_ice",
    "cp_ice",
    "ct_first_derivatives",
    "ct_first_derivatives_wrt_t",
    "ct_freezing_first_derivatives",
    "ct_from_enthalpy",
    "ct_from_entropy",
    "ct_maxdensity",
    "dynamic_enthalpy",
    "enthalpy_ice",
    "entropy_from_ct",
    "entropy_from_pt",
    "entropy_ice",
    "frazil_properties",
    "frazil_properties_potential",
    "frazil_ratios_adiabatic",
    "geostrophic_velocity",
    "helmholtz_energy_ice",
    "internal_energy",
    "internal_energy_ice",
    "kappa_ice",
    "kappa_t_ice",
    "latentheat_melting",
    "melting_ice_into_seawater",
    "pot_enthalpy_ice_freezing",
    "pressure_coefficient_ice",
    "pressure_freezing_ct",
    "pt0_from_t_ice",
    "pt_first_derivatives",
    "pt_from_entropy",
    "pt_from_t_ice",
    "sa_freezing_from_ct",
    "sa_freezing_from_t",
    "sa_from_rho",
    "sound_speed_ice",
    "specvol_anom_standard",
    "specvol_ice",
    "t_freezing_dp",
    "t_freezing_dsa",
    "t_from_pt0_ice",
];

#[test]
fn all_calls_have_anchors_aliases_and_replay_cases() {
    // Given the 86 numeric call forms, when reading their public entries, then each has replay coverage.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() {
        println!("SKIPPED: COBOL entry checks need cobol/");
        return;
    }
    let read = |path: &str| std::fs::read_to_string(root.join(path)).expect("repository file");
    let page = read("cobol/README.md");
    let copy = read("cobol/copybooks/RMTEOS10U.cpy");
    let dispatch = read("cobol/tests/dispatch.cpy");
    let replay = read("cobol/tests/replay.cob");
    let coverage = read("docs/language-coverage.md");
    let swift = read("swift/README.md");
    let gaps = read("tools/language_gaps/cobol.txt");
    for name in FUNCTIONS {
        // Given a generated Swift cross-link, when resolved, then it reaches this COBOL anchor.
        for part in swift.split("](").skip(1) {
            let link = part.split(')').next().expect("link");
            if link.ends_with(&format!("cobol/README.md#{name}")) {
                let path = link.split('#').next().expect("path");
                assert!(
                    root.join("swift").join(path).is_file(),
                    "broken Swift link: {link}"
                );
            }
        }
        let heading = format!("\n### {name}\n");
        let section = page.split_once(&heading).expect(name).1;
        let section = section.split("\n### ").next().expect("section");
        let plain = format!("CALL \"rm_teos10_{name}\"");
        let uncertain = format!("CALL \"rm_teos10_{name}_propagate\"");
        let alias = format!("RM-{}-U", name.replace('_', "-").to_uppercase());
        assert!(section.contains(&plain), "{name}: plain call");
        assert!(section.contains(&uncertain), "{name}: uncertain call");
        assert!(section.contains(&alias), "{name}: public alias");
        assert!(copy.contains(&format!("VALUE \"rm_teos10_{name}_propagate\".")));
        assert!(dispatch.contains(&plain), "{name}: plain replay dispatch");
        assert!(
            replay.contains(&uncertain),
            "{name}: uncertain replay dispatch"
        );
        assert!(
            replay.contains(&format!("WHEN \"{name}\" MOVE")),
            "{name}: fixture replay"
        );
        assert!(coverage.contains(&format!("| cobol | {name}_u | the name is {alias};")));
        for form in [name.to_owned(), format!("{name}_u")] {
            assert!(
                !gaps.split_whitespace().any(|gap| gap == form),
                "{form}: gap remains"
            );
        }
    }
}

#[test]
fn bulk_metadata_has_call_forms_and_replay_cases() {
    // Given metadata helpers, when published for COBOL, then valid and invalid ids are tested.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() {
        println!("SKIPPED: COBOL metadata checks need cobol/");
        return;
    }
    let read = |path: &str| std::fs::read_to_string(root.join(path)).expect("repository file");
    let page = read("cobol/README.md");
    let replay = read("cobol/tests/replay.cob");
    let gaps = read("tools/language_gaps/cobol.txt");
    for name in ["function_id", "input_count", "output_count"] {
        let call = format!("CALL \"rm_teos10_bulk_{name}\"");
        assert!(page.contains(&call), "{name}: published CALL form");
        assert!(
            replay.matches(&call).count() >= 2,
            "{name}: valid and invalid inputs"
        );
        assert!(!gaps.split_whitespace().any(|gap| gap == name));
    }
}

#[test]
fn size_and_version_have_call_forms_and_replay_cases() {
    // Given C metadata, when published for COBOL, then size and version are checked by replay.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() {
        println!("SKIPPED: COBOL metadata checks need cobol/");
        return;
    }
    let read = |path: &str| std::fs::read_to_string(root.join(path)).expect("repository file");
    let page = read("cobol/README.md");
    let replay = read("cobol/tests/replay.cob");
    let gaps = read("tools/language_gaps/cobol.txt");
    for (name, export) in [("stats_size", "bulk_stats_size"), ("version", "version")] {
        let call = format!(r#"CALL "rm_teos10_{export}""#);
        assert!(page.contains(&format!("\n### {name}\n")));
        assert!(page.contains(&call), "{name}: published CALL form");
        assert!(replay.contains(&call), "{name}: replay CALL form");
        assert!(!gaps.split_whitespace().any(|gap| gap == name));
    }
    assert!(replay.contains("WS-STATS-SIZE = 0 OR WS-STATS-SIZE NOT = WS-STATS-AGAIN"));
    assert!(replay.contains("WS-VERSION-PTR = NULL"));
    assert!(replay.contains("WS-VERSION-TEXT = SPACES"));
}
