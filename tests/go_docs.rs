//! docs/go.md shows the plain call first and puts uncertainty in one later section.

use std::fs;

fn doc() -> String {
    fs::read_to_string("docs/go.md").expect("docs/go.md")
}

#[test]
fn go_guide_has_no_uncertainty_wording_before_its_section() {
    let d = doc();
    let at = d.find("## Uncertainty").expect("uncertainty section");
    let head = d[..at].to_lowercase();
    for word in ["uncertain", "measured", "std_dev", "stddev"] {
        assert!(
            !head.contains(word),
            "{word} before the uncertainty section"
        );
    }
    assert!(d.find("## Example").expect("example") < at);
}

#[test]
fn go_guide_pairs_plain_and_uncertain_calls_and_keeps_plain_unchanged() {
    let d = doc();
    let sec = &d[d.find("## Uncertainty").unwrap()..];
    let sec = &sec[..sec.find("\n## cgo").unwrap_or(sec.len())];
    assert!(sec.contains("plain calls do not change"));
    let plain = sec
        .find("teos10.Rho[float64](sa, ct, p)")
        .expect("plain call");
    let unc = sec.find("teos10.RhoU(sa, ct, p)").expect("uncertain call");
    assert!(plain < unc);
}
