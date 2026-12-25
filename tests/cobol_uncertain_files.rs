//! The COBOL copybook has a `-U` entry for each `_propagate` export, a note field and a note
//! text paragraph; the user page shows the plain call before any word about uncertainty.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).expect("file is readable")
}

#[test]
fn copybook_has_an_entry_for_each_propagate_export() {
    let header = read("capi/include/ricemath_teos10_propagate.h");
    let copy = read("cobol/copybooks/RMTEOS10U.cpy");
    let mut count = 0;
    for line in header
        .lines()
        .filter(|l| l.starts_with("int32_t rm_teos10_"))
    {
        let name = line["int32_t ".len()..].split('(').next().expect("name");
        if name.ends_with("_f32") {
            continue;
        }
        count += 1;
        assert!(copy.contains(&format!("VALUE \"{name}\".")), "{name}");
    }
    assert!(count > 80, "{count}");
    assert!(copy.contains("RM-U-OUT-NOTE") && copy.contains("RM-U-NOTE-TEXT"));
    assert!(read("cobol/copybooks/RMTEOS10UP.cpy").contains("rm_teos10_note_text"));
}

#[test]
fn user_page_puts_the_plain_call_first() {
    let page = read("cobol/README.md");
    let at = page.find("## Uncertain numbers").expect("section");
    let before = page[..at].to_lowercase();
    assert!(!before.contains("uncertain") && !before.contains("std_dev"));
    assert!(page[at..].contains("Plain calls do not change."));
    assert!(page[at..].contains("How to read the note"));
}
