//! Checks that every public header of `capi/include/` goes in the C archive, so that a new
//! header cannot be left out again. Given / When / Then, in Rust.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn repository_sources_available() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    root.join("capi/include").is_dir() && root.join(".github/workflows/c-release.yml").is_file()
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The `*.h` file names of `capi/include/`, sorted.
fn public_headers() -> BTreeSet<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include");
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("h"))
        })
        .collect()
}

/// The headers that are in the archive list but missing from the public headers.
fn missing_from(archive: &BTreeSet<String>, public: &BTreeSet<String>) -> Vec<String> {
    public.difference(archive).cloned().collect()
}

/// The staging command copies the complete public-header glob into the archive.
fn staging_copies_all_public_headers(workflow: &str, public: &BTreeSet<String>) -> bool {
    workflow.contains("cp capi/include/*.h \"$package/include/\"") && !public.is_empty()
}

#[test]
fn given_the_workflow_when_it_stages_the_archive_then_it_copies_every_public_header() {
    // Repository-only checks also run from the unpacked crate package.
    if !repository_sources_available() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    // Copies the glob, not a named list, so a new header is in the archive.
    let public = public_headers();
    assert!(staging_copies_all_public_headers(&wf, &public));
    assert!(public.contains("ricemath_teos10_bulk.h"));
    assert!(public.contains("ricemath_teos10_measured.h"));
    assert!(public.contains("ricemath_teos10_propagate.h"));
}

#[test]
fn given_the_workflow_when_it_tests_the_archive_then_it_compares_headers_with_capi_include() {
    // Repository-only checks also run from the unpacked crate package.
    if !repository_sources_available() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    assert!(wf.contains("diff repo-headers.txt archive-headers.txt"));
    assert!(wf.contains("(cd capi/include && ls *.h)"));
    assert!(wf.contains("sed -n 's|.*include/"));
}

#[test]
fn given_the_workflow_when_it_compiles_then_each_header_is_compiled_alone_and_all_together() {
    // Repository-only checks also run from the unpacked crate package.
    if !repository_sources_available() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    assert!(wf.contains("for h in capi/include/*.h; do"));
    assert!(wf.contains("-std=c99 -Wall -Wextra -Werror -pedantic"));
    assert!(wf.contains("-std=c++11"));
    assert!(wf.contains("target/all-headers.c"));
    assert!(wf.contains("target/all-headers.cpp"));
    assert!(wf.contains("\"$PACKAGE/lib/$STATIC\""));
}

#[test]
fn given_a_public_header_missing_from_the_archive_when_compared_then_it_is_reported() {
    // Repository-only checks also run from the unpacked crate package.
    if !repository_sources_available() {
        return;
    }
    let public = public_headers();
    let mut archive = public.clone();
    let first = public.iter().next().unwrap().clone();
    archive.remove(&first);
    assert_eq!(missing_from(&archive, &public), vec![first]);
}

#[test]
fn given_the_archive_holds_every_public_header_when_compared_then_nothing_is_missing() {
    // Repository-only checks also run from the unpacked crate package.
    if !repository_sources_available() {
        return;
    }
    let public = public_headers();
    assert_eq!(missing_from(&public, &public), Vec::<String>::new());
}

#[test]
fn given_the_c_api_page_when_read_then_it_names_every_public_header() {
    // Repository-only checks also run from the unpacked crate package.
    if !repository_sources_available() {
        return;
    }
    let page = read("docs/c-api.md");
    for header in public_headers() {
        assert!(
            page.contains(&header),
            "docs/c-api.md does not name {header}"
        );
    }
}
