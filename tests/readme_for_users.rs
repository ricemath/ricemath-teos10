//! README.md is the crate page: it is for users of the library.

const README: &str = include_str!("../README.md");

/// The line number of the heading line that equals `heading`.
fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_the_crate_name_and_a_description() {
    // Given README.md, when read, then the crate name comes first and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-teos10"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|line| line.starts_with("This crate calculates "))
    );
}

#[test]
fn readme_sections_are_in_order() {
    // Given README.md, when headings are found, then install, example and citations are in order.
    let install = line_of("## Install");
    let example = line_of("## Example");
    let citations = line_of("## Citations and licence");
    assert!(install.is_some() && install < example && example < citations);
    assert!(README.contains("cargo add ricemath-teos10"));
    if let Some(others) = line_of("## Other languages") {
        assert!(example < Some(others));
    }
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
fn readme_gives_each_language_a_status_and_a_document() {
    // Given the language folders, when README.md is read, then each has a header, status and link.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let others = README.split_once("\n## Other languages\n");
    let section = others.and_then(|(_, rest)| rest.split_once("\n## "));
    let parts: Vec<_> = section
        .map_or("", |(text, _)| text)
        .split("\n### ")
        .skip(1)
        .collect();
    let languages = [
        ("Python", "python", "python"),
        ("C", "capi", "c-api"),
        ("WebAssembly and JavaScript", "wasm", "wasm"),
        ("Go", "go", "go"),
        ("Perl", "perl", "perl"),
        ("Excel (Office add-in)", "excel", "excel"),
        ("Excel (XLL add-in)", "excel-xll", "excel-xll"),
        ("MATLAB and Octave", "matlab", "matlab"),
    ];
    assert_eq!(parts.len(), languages.len());
    for (part, (title, folder, document)) in parts.iter().zip(languages) {
        // The published package holds this test but not the language folders.
        if root.join("capi").is_dir() {
            assert!(root.join(folder).is_dir(), "no folder: {folder}");
        }
        assert_eq!(part.lines().next(), Some(title));
        assert!(
            part.contains("\nStatus: complete, not yet published.\n")
                || part.contains("\nStatus: partial.\n"),
            "no status: {title}"
        );
        let link = format!("[docs/{document}.md](docs/{document}.md)");
        assert!(part.contains(&link), "no link: {title}");
    }
}
