// SPDX-License-Identifier: GPL-2.0-only
use crate::fake_atomic_files as fake_files;
use fake_files::{FakeAtomicFiles, FakeDisk};
use oblikovati_api::wire::KeymapExport;
use oblikovati_model::keymap::{KeymapPreferenceAccess, KeymapPreferences};
use oblikovati_persistence::keymap_preferences::KeymapPreferenceFile;
use std::{cell::RefCell, collections::BTreeMap, path::Path, rc::Rc};

#[test]
fn saved_delta_reopens_and_failed_write_keeps_loaded_state() {
    let disk = Rc::new(RefCell::new(FakeDisk::default()));
    let load = || {
        KeymapPreferenceFile::load(Path::new("keymap.yaml"), FakeAtomicFiles(disk.clone())).unwrap()
    };
    let mut store = load();
    let delta = KeymapExport {
        chords: Some(BTreeMap::from([("edit.undo".into(), "Ctrl+U".into())])),
        aliases: None,
    };
    store.set_keymap(&delta).unwrap();
    assert_eq!(load().keymap(), delta);
    disk.borrow_mut().fail_at = Some("stage");
    assert!(store.set_keymap(&KeymapExport::default()).is_err());
    assert_eq!(store.keymap(), delta);
    assert_eq!(load().keymap(), delta);
}

#[test]
fn default_aliases_round_trip_with_bindings_and_preserve_failed_writes() {
    let disk = Rc::new(RefCell::new(FakeDisk::default()));
    let load = || {
        KeymapPreferenceFile::load(Path::new("keymap.yaml"), FakeAtomicFiles(disk.clone())).unwrap()
    };
    let mut store = load();
    assert!(!store.default_aliases());
    let mut preferences = KeymapPreferences {
        delta: KeymapExport::default(),
        default_aliases: true,
    };
    store.set_preferences(&preferences).unwrap();
    let mut store = load();
    assert!(store.default_aliases());
    preferences.delta.aliases = Some(BTreeMap::from([("sketch-line".into(), "LN".into())]));
    store.set_keymap(&preferences.delta).unwrap();
    assert!(load().default_aliases());
    assert_eq!(load().keymap(), preferences.delta);

    disk.borrow_mut().fail_at = Some("stage");
    preferences.default_aliases = false;
    assert!(store.set_preferences(&preferences).is_err());
    assert!(store.default_aliases());
    assert!(load().default_aliases());
}

#[test]
fn curated_shortcuts_custom_rebinds_and_reset_to_defaults_round_trip() {
    use oblikovati_model::keymap::{Keymap, parse_chord};
    let disk = Rc::new(RefCell::new(FakeDisk::default()));
    let load = || {
        KeymapPreferenceFile::load(Path::new("keymap.yaml"), FakeAtomicFiles(disk.clone())).unwrap()
    };

    let mut map = Keymap::desktop_defaults();
    map.set_chord("Modify.Hole", "Ctrl+Shift+H").unwrap();
    map.set_alias("edit.undo", "OOOPS").unwrap();
    map.enable_default_aliases(true);

    let mut store = load();
    store.set_preferences(&map.preferences()).unwrap();

    let reloaded_store = load();
    let mut restored = Keymap::desktop_defaults();
    restored.restore_saved(&reloaded_store.keymap()).unwrap();
    restored.enable_default_aliases(reloaded_store.default_aliases());

    assert_eq!(
        restored.resolve_chord(&parse_chord("Ctrl+Shift+H").unwrap()),
        Some("Modify.Hole")
    );
    assert_eq!(
        restored.resolve_chord(&parse_chord("Shift+H").unwrap()),
        None
    );
    assert_eq!(restored.resolve_command_word("ooops"), Some("edit.undo"));
    assert!(restored.default_aliases());

    restored.reset_all();
    let mut store = load();
    store.set_preferences(&restored.preferences()).unwrap();

    let after_reset = load();
    let mut fresh = Keymap::desktop_defaults();
    fresh.restore_saved(&after_reset.keymap()).unwrap();
    assert_eq!(
        fresh.resolve_chord(&parse_chord("Shift+H").unwrap()),
        Some("Modify.Hole")
    );
    assert_eq!(fresh.resolve_alias("ooops"), None);
}
