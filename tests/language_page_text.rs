//! Language pages put build details in Technical notes and keep the footer last.

use std::path::Path;

const PAGES: [&str; 12] = [
    "cobol/README.md",
    "docs/ada.md",
    "docs/c-api.md",
    "docs/excel-xll.md",
    "docs/excel.md",
    "docs/matlab.md",
    "docs/perl.md",
    "fortran/README.md",
    "go/README.md",
    "java/README.md",
    "python/README.md",
    "wasm/js/README.md",
];

fn pages() -> impl Iterator<Item = (&'static str, String)> {
    PAGES.into_iter().map(|name| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        (name, std::fs::read_to_string(path).unwrap())
    })
}

#[test]
fn user_text_has_no_build_work_terms() {
    // Given each page, when reading user prose, then build work terms are absent.
    for (name, text) in pages() {
        let mut fence = None;
        for line in text.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                let marker = &trimmed[..3];
                if fence == Some(marker) {
                    fence = None;
                } else if fence.is_none() {
                    fence = Some(marker);
                }
                continue;
            }
            if fence.is_some() {
                continue;
            }
            if line == "## Technical notes" {
                break;
            }
            let lower = line.to_lowercase();
            for term in [
                "the gate",
                "gate.sh",
                "gate green",
                "owner step",
                "owner check",
                "the owner",
                "owner decision",
                "later task",
                "later row",
                "(d54)",
                "(d55)",
            ] {
                assert!(!lower.contains(term), "{name}: {term} in {line}");
            }
        }
    }
}

#[test]
fn build_headings_belong_in_technical_notes() {
    // Given each page, when reading headings, then build sections are nested.
    for (name, text) in pages() {
        for line in text.lines().filter(|line| line.starts_with('#')) {
            assert!(
                !line.to_lowercase().contains("(owner steps)"),
                "{name}: {line}"
            );
            assert!(
                ![
                    "## Status",
                    "## Lint and tests",
                    "## Lint",
                    "## Tests",
                    "## Test"
                ]
                .contains(&line),
                "{name}: {line}"
            );
        }
    }
}

#[test]
fn technical_notes_and_footer_are_last() {
    // Given each page, when reading its end, then notes precede the final footer.
    for (name, text) in pages() {
        let last = text.lines().rfind(|line| line.starts_with("## "));
        assert_eq!(last, Some("## Technical notes"), "{name}");
        assert_eq!(text.matches("\n## Technical notes\n").count(), 1, "{name}");
        assert_eq!(
            text.matches("\n---\n**[justanyone.com]").count(),
            1,
            "{name}"
        );
        let notes = text.find("\n## Technical notes\n").unwrap();
        let footer = text.find("\n---\n**[justanyone.com]").unwrap();
        assert!(notes < footer, "{name}");
        let copyright = text[footer..].find("Copyright (c)").unwrap() + footer;
        let end = text[copyright..]
            .find("\n\n")
            .map_or(text.len(), |at| copyright + at);
        let mut rest = text[end..].trim();
        while let Some(comment) = rest.strip_prefix("<!--") {
            let (_, after) = comment.split_once("-->").unwrap();
            rest = after.trim();
        }
        assert!(rest.is_empty(), "{name}: text follows footer");
    }
}
