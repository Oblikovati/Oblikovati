// SPDX-License-Identifier: GPL-2.0-only

use crate::{NativeDocumentFiles, user_config_directory};
use std::path::Path;

#[test]
fn platform_roots_match_go_and_explicit_root_takes_precedence() {
    let home = Path::new("home");
    let roaming = Path::new("roaming");
    assert_eq!(
        user_config_directory(None, Some(home), Some(roaming), false).unwrap(),
        home.join(".oblikovati")
    );
    assert_eq!(
        user_config_directory(None, Some(home), Some(roaming), true).unwrap(),
        roaming.join("oblikovati")
    );
    let explicit = Path::new("isolated-config");
    for windows in [false, true] {
        assert_eq!(
            user_config_directory(Some(explicit), None, None, windows).unwrap(),
            explicit
        );
        assert!(user_config_directory(None, None, None, windows).is_err());
        assert!(
            user_config_directory(None, Some(Path::new("")), Some(Path::new("")), windows).is_err()
        );
    }
}

#[test]
fn user_config_file_joins_filename_and_rejects_empty_name() {
    let unix = NativeDocumentFiles::user_config_file(
        None,
        Some(Path::new("/h")),
        None,
        false,
        "options.yaml",
    )
    .unwrap();
    assert_eq!(unix, Path::new("/h/.oblikovati/options.yaml"));
    let err = NativeDocumentFiles::user_config_file(None, Some(Path::new("/h")), None, false, "")
        .unwrap_err();
    assert!(err.contains("expected a nonempty file name"), "{err}");
}

#[test]
fn write_atomic_creating_parents_creates_nested_dir_and_replaces_atomically() {
    let temp = tempfile::tempdir().unwrap();
    let target = temp
        .path()
        .join("nested")
        .join("config")
        .join("options.yaml");
    NativeDocumentFiles::write_atomic_creating_parents(&target, b"prompts: {}\n").unwrap();
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "prompts: {}\n");
    NativeDocumentFiles::write_atomic_creating_parents(
        &target,
        b"prompts:\n  save_changes: once_per_operation\n",
    )
    .unwrap();
    assert!(
        std::fs::read_to_string(&target)
            .unwrap()
            .contains("once_per_operation")
    );
}
