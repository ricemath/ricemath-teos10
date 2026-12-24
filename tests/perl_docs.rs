//! docs/perl.md shows the plain call first and puts uncertainty in one later section.

use std::fs;

fn doc() -> String {
    fs::read_to_string("docs/perl.md").expect("docs/perl.md")
}

#[test]
fn perl_guide_has_no_uncertainty_wording_before_its_section() {
    // Given docs/perl.md, when the text before the uncertainty section is read, then no word of it appears.
    let d = doc();
    let at = d.find("## Uncertainty").expect("uncertainty section");
    let head = d[..at].to_lowercase();
    for word in ["uncertain", "measured", "std_dev", "stddev"] {
        assert!(
            !head.contains(word),
            "{word} before the uncertainty section"
        );
    }
    assert!(d.find("## Quick start").expect("quick start") < at);
}

#[test]
fn perl_guide_pairs_plain_and_uncertain_calls_and_keeps_plain_unchanged() {
    // Given the section, when read, then it has both calls, independence, the gradient and the promise.
    let d = doc();
    let sec = &d[d.find("## Uncertainty").unwrap()..];
    let sec = &sec[..sec.find("\n## Release notes").unwrap_or(sec.len())];
    assert!(sec.contains("Plain calls do not change"));
    let plain = sec.find("rho_t( 35, 10, 1000 )").expect("plain call");
    let unc = sec.find("rho_t( { value => 35").expect("uncertain call");
    assert!(plain < unc);
    assert!(sec.contains("count as independent"));
    assert!(sec.contains("r[i][j]"));
}
