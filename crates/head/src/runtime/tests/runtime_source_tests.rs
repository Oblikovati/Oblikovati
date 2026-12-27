// SPDX-License-Identifier: GPL-2.0-only
//! What the source files of the runtime must not contain (#4308).

use std::path::Path;

#[test]
fn desktop_runtime_module_has_zero_martensite_or_legacy_desktop_owner_references() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/runtime");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        assert!(
            !source.contains("oblikovati_martensite"),
            "{} must not import oblikovati_martensite",
            path.display()
        );
        assert!(
            !source.contains("DesktopOwner"),
            "{} must not reference legacy DesktopOwner",
            path.display()
        );
    }
}
