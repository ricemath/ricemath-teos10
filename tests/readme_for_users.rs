//! README.md is the crate page: it is for users of the library.

#[path = "support/generated_forms.rs"]
mod generated_forms;

const README: &str = include_str!("../README.md");

/// The line number of the heading line that equals `heading`.
fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_title_languages_and_description() {
    // Given README.md, when read, then the title, the Languages line and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-teos10"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|line| line.starts_with("**Languages:** [Rust]("))
    );
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|line| line.starts_with("ricemath-teos10 is a library"))
    );
    assert!(line_of("## Install") > Some(4));
}

#[test]
fn readme_sections_are_in_order() {
    // Given README.md, when headings are found, then the sections are in the planned order.
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in headings {
        let at = line_of(heading);
        assert!(at > Some(last), "heading out of order: {heading}");
        last = at.unwrap_or(0);
    }
    assert!(README.contains("cargo add ricemath-teos10"));
    assert!(line_of("## Other languages").is_none());
}

#[test]
fn readme_has_a_section_for_each_function() {
    // Given the crate root, when README.md is read, then each function has all its parts.
    let root = include_str!("../src/lib.rs");
    // Generated forms share their plain function's README section.
    let generated = generated_forms::names();
    let mut count = 0;
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if declaration.starts_with("error::")
            || declaration.starts_with("float::")
            || declaration.starts_with("number::{ExactNumber, Fraction}")
        {
            continue;
        }
        let (_, names) = declaration.split_once("::").unwrap();
        for name in names.split(|c: char| c == '{' || c == '}' || c == ',' || c.is_whitespace()) {
            if name.is_empty() || generated.contains(name) {
                continue;
            }
            let (_, rest) = README
                .split_once(&format!("\n### `{name}`\n"))
                .unwrap_or_else(|| panic!("no section: {name}"));
            let section = rest
                .split("\n### ")
                .next()
                .unwrap()
                .split("\n## ")
                .next()
                .unwrap();
            for part in [
                "- **In plain words:** ",
                "- **Call:**",
                "- **Inputs:**",
                "| Name | Type | Unit | Meaning | Limits |",
                "- **Result:** ",
                "- **Errors:**",
                "- **Example:**",
                "Printed result:",
                "- **Method:** ",
            ] {
                assert!(section.contains(part), "{name}: missing {part}");
            }
            assert!(
                section.contains(&format!("pub fn {name}<")),
                "{name}: no call"
            );
            count += 1;
        }
    }
    assert_eq!(count, 42);
}

#[test]
fn readme_has_release_notes_footer_and_no_progress_table() {
    // Given README.md, when searched, then notes with dates, footer and licence are present.
    let notes = README.split_once("\n## Release notes\n").unwrap().1;
    assert!(notes.contains("(2026-12-08)"));
    assert!(notes.contains("CHANGELOG.md"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("[MIT licence]"));
    assert!(README.contains("[Apache Licence 2.0]"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("Status:"));
}

#[test]
fn readme_has_no_text_about_work_on_the_repository() {
    // Given README.md, when searched, then no banned string occurs.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "banned text: {banned}");
    }
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given README.md, when each link is read, then it is a full address or a # link.
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link: {target}"
        );
    }
}
