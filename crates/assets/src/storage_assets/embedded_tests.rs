// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn every_shipped_catalog_file_is_embedded_and_remains_small() {
    let directory =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/material-catalog");
    let mut files: Vec<String> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    let mut embedded: Vec<String> = SOURCES.iter().map(|source| source.name.into()).collect();
    embedded.sort();
    assert_eq!(files, embedded);
    for source in SOURCES {
        assert!(source.text.lines().count() < 500, "{}", source.name);
        assert!(
            source
                .text
                .starts_with("# SPDX-License-Identifier: GPL-2.0-only"),
            "{}",
            source.name
        );
    }
}
