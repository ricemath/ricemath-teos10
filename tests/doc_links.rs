//! README and guide links: a link may point to a file outside the crate package, so the package
//! leaves this file out. The gate runs it.
#![cfg(test)]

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
            let from_root =
                path.strip_prefix("https://github.com/ricemath/ricemath-teos10/blob/main/");
            let path = from_root.unwrap_or(path);
            if path.is_empty() || path.contains("://") {
                continue;
            }
            let start = if from_root.is_some() { root } else { base };
            assert!(
                start.join(path).exists(),
                "{} links to missing {path}",
                file.display()
            );
        }
    }
}
