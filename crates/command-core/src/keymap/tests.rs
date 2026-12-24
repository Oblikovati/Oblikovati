// SPDX-License-Identifier: GPL-2.0-only
use super::{Keymap, KeymapAction, KeymapContext, format_chord, parse_chord};
use crate::router::{KeyboardRouter, ShortcutChord};
use oblikovati_api::wire::KeymapExport;
use std::collections::BTreeMap;

fn sample_keymap() -> Keymap {
    Keymap::new(vec![
        KeymapAction::builtin("edit.undo", "Undo", "Ctrl+Z").unwrap(),
        KeymapAction::builtin("edit.redo", "Redo", "Ctrl+Y").unwrap(),
        KeymapAction::command("draw.line", "Line", "").unwrap(),
    ])
    .unwrap()
}

/// The action that has `chord`, as the list of the API shows it.
fn owner<'a>(map: &'a Keymap, chord: &str) -> Option<&'a str> {
    let mut actions = map.actions.iter();
    let found = actions.find(|action| map.effective(action) == chord)?;
    Some(found.id.as_str())
}

#[test]
fn chord_parser_canonicalizes_and_rejects_invalid_input() {
    assert_eq!(
        format_chord(&parse_chord("option+control+shift+z").unwrap()),
        "Ctrl+Alt+Shift+Z"
    );
    assert_eq!(format_chord(&parse_chord("").unwrap()), "");
    assert!(parse_chord("Meta+Z").is_err());
    assert!(parse_chord("Ctrl+").is_err());
}
#[test]
fn punctuation_tokens_resolve_and_conflict_with_native_key_names() {
    let mut map = sample_keymap();
    map.set_chord("draw.line", "Ctrl+,").unwrap();
    assert_eq!(owner(&map, "Ctrl+Comma"), Some("draw.line"));
    assert!(map.set_chord("edit.undo", "Ctrl+Comma").is_err());
    assert!(map.set_chord("draw.line", "-").is_err());
    assert!(map.set_chord("draw.line", "/").is_err());
    assert_eq!(map.catalog()[2].chord, "Ctrl+Comma");
}

#[test]
fn desktop_key_inventory_admits_only_receivable_chords() {
    let mut map = sample_keymap();
    for key in super::PhysicalKey::ALL {
        let token = key.chord_token();
        let res = map.set_chord("draw.line", &format!("Ctrl+Alt+{token}"));
        if crate::router::is_modifier_key(*key) {
            assert!(res.is_err(), "modifier-only key {token} must fail");
        } else {
            res.unwrap_or_else(|error| panic!("key {token}: {error}"));
        }
    }
    assert!(map.set_chord("draw.line", "Ctrl+NoSuchKey").is_err());
}

#[test]
fn aliases_are_unique_and_allow_single_letter_command_bar_aliases() {
    let mut map = sample_keymap();
    map.set_alias("draw.line", "L").unwrap();
    assert_eq!(map.command_of_alias("l"), Some("draw.line"));
    assert!(map.set_alias("edit.undo", "L").is_err());
    map.set_alias("draw.line", "Line").unwrap();
    assert_eq!(map.command_of_alias("LINE"), Some("draw.line"));
    assert!(map.set_alias("edit.undo", "line").is_err());
    map.set_alias("draw.line", "").unwrap();
    assert_eq!(map.command_of_alias("line"), None);
}
#[test]
fn resetting_all_shortcuts_preserves_aliases() {
    let mut map = sample_keymap();
    map.set_alias("draw.line", "Line").unwrap();
    map.set_chord("edit.undo", "Ctrl+U").unwrap();
    map.reset_all_chords();
    assert_eq!(map.command_of_alias("line"), Some("draw.line"));
    assert_eq!(owner(&map, "Ctrl+Z"), Some("edit.undo"));
}
#[test]
fn navigation_keys_are_protected_from_other_shortcuts() {
    let mut map = Keymap::desktop_defaults();
    for chord in ["F2", "F3", "F4"] {
        assert!(map.set_chord("View.Close", chord).is_err());
    }
    map.set_chord("view.pan", "Ctrl+P").unwrap();
    map.set_chord("View.Close", "F2").unwrap();
}

#[test]
fn import_is_atomic_and_supports_swapping_chords() {
    let mut map = sample_keymap();
    let swapped = KeymapExport {
        chords: Some(BTreeMap::from([
            ("edit.undo".into(), "Ctrl+Y".into()),
            ("edit.redo".into(), "Ctrl+Z".into()),
        ])),
        aliases: None,
    };
    map.import(&swapped).unwrap();
    assert_eq!(owner(&map, "Ctrl+Y"), Some("edit.undo"));
    let invalid = KeymapExport {
        chords: Some(BTreeMap::from([("missing".into(), "Ctrl+Q".into())])),
        aliases: None,
    };
    assert!(map.import(&invalid).is_err());
    assert_eq!(map.export().chords, swapped.chords);
    map.reset_all();
    assert_eq!(owner(&map, "Ctrl+Z"), Some("edit.undo"));
}

#[test]
fn catalog_rejects_duplicate_ids_and_default_conflicts() {
    let one = KeymapAction::builtin("edit.undo", "Undo", "Ctrl+Z").unwrap();
    assert!(Keymap::new(vec![one.clone(), one]).is_err());
    let other = KeymapAction::command("draw.line", "Line", "Ctrl+Z").unwrap();
    assert!(
        Keymap::new(vec![
            KeymapAction::builtin("edit.undo", "Undo", "Ctrl+Z").unwrap(),
            other
        ])
        .is_err()
    );
}

#[test]
fn saved_unknown_bindings_survive_known_edits_without_becoming_actions() {
    let mut map = sample_keymap();
    let saved = KeymapExport {
        chords: Some(BTreeMap::from([("future.tool".into(), "Ctrl+Q".into())])),
        aliases: Some(BTreeMap::from([("future.tool".into(), "Future".into())])),
    };
    map.restore_saved(&saved).unwrap();
    assert_eq!(owner(&map, "Ctrl+Q"), None);
    assert_eq!(map.command_of_alias("Future"), None);
    assert!(map.set_alias("draw.line", "future").is_err());
    map.set_chord("edit.undo", "Ctrl+U").unwrap();
    let exported = map.export();
    assert_eq!(
        exported.chords.unwrap().get("future.tool").unwrap(),
        "Ctrl+Q"
    );
    assert_eq!(exported.aliases, saved.aliases);
}

#[test]
fn chord_sequence_matcher_buffers_prefixes_matches_and_expires() {
    use super::{ChordMatchOutcome, ChordSequenceMatcher};
    use std::time::{Duration, Instant};

    let mut matcher = ChordSequenceMatcher::new(Duration::from_millis(500));
    let t0 = Instant::now();
    assert_eq!(
        matcher.push_key('c', KeymapContext::Sketch2D, t0),
        ChordMatchOutcome::Prefix("C".into())
    );
    assert_eq!(matcher.prefix(), "C");
    assert_eq!(
        matcher.push_key(
            'o',
            KeymapContext::Sketch2D,
            t0 + Duration::from_millis(100)
        ),
        ChordMatchOutcome::Matched {
            sequence: "CO".into(),
            action_id: "Sketch.Copy".into(),
        }
    );
    assert_eq!(matcher.prefix(), "");

    // Timeout clears stale prefix cleanly
    assert_eq!(
        matcher.push_key('t', KeymapContext::Sketch2D, t0),
        ChordMatchOutcome::Prefix("T".into())
    );
    assert!(matcher.expire_if_needed(t0 + Duration::from_millis(600)));
    assert_eq!(matcher.prefix(), "");
}

#[test]
fn each_action_is_an_operation_of_the_router() {
    let router = KeyboardRouter::with_canonical_defaults();
    let map = Keymap::of_router(&router).unwrap();
    let operations = router.search_operations("");
    assert_eq!(map.catalog().len(), operations.len());
    for (row, operation) in map.catalog().iter().zip(operations) {
        assert_eq!(row.action_id, Keymap::action_of(&operation.operation_id));
        assert_eq!(
            row.default_chord,
            operation.default_chord.unwrap().to_string()
        );
    }
}

#[test]
fn the_router_obeys_the_keymap_and_two_actions_can_exchange_their_chords() {
    let mut router = KeyboardRouter::with_canonical_defaults();
    let mut map = Keymap::of_router(&router).unwrap();
    let swapped = KeymapExport {
        chords: Some(BTreeMap::from([
            ("edit.undo".into(), "Ctrl+Y".into()),
            ("edit.redo".into(), "Ctrl+Z".into()),
            ("file.save".into(), String::new()),
        ])),
        aliases: None,
    };
    map.import(&swapped).unwrap();
    map.apply_to(&mut router).unwrap();
    let chord = |router: &KeyboardRouter, id: &str| router.effective_chord(id);
    assert_eq!(
        chord(&router, "Edit.Undo"),
        ShortcutChord::parse("Ctrl+Y").ok()
    );
    assert_eq!(
        chord(&router, "Edit.Redo"),
        ShortcutChord::parse("Ctrl+Z").ok()
    );
    assert_eq!(chord(&router, "File.Save"), None);
    map.reset_all();
    map.apply_to(&mut router).unwrap();
    assert_eq!(
        chord(&router, "File.Save"),
        ShortcutChord::parse("Ctrl+S").ok()
    );
}

#[test]
fn a_saved_chord_takes_it_from_the_action_that_has_it_by_default() {
    let mut map = sample_keymap();
    let saved = KeymapExport {
        chords: Some(BTreeMap::from([("draw.line".into(), "Ctrl+Z".into())])),
        aliases: None,
    };
    map.enable_default_aliases(false);
    map.restore_saved(&saved).unwrap();
    assert_eq!(owner(&map, "Ctrl+Z"), Some("draw.line"));
    assert_eq!(map.catalog()[0].chord, "");
    assert!(!map.default_aliases());
}

#[test]
fn a_chord_is_free_only_in_a_context_of_another_document() {
    let action = |id: &str, context| {
        let action = KeymapAction::command(id, id, "Ctrl+K").unwrap();
        action.with_context(context)
    };
    let sketch = action("sketch", KeymapContext::Sketch2D);
    let drawing = action("drawing", KeymapContext::Drawing);
    assert!(Keymap::new(vec![sketch.clone(), drawing]).is_ok());
    // A 2D and a 3D sketch are never open together, thus F8 can show the glyphs of each.
    let spatial = action("spatial", KeymapContext::Sketch3D);
    assert!(Keymap::new(vec![sketch.clone(), spatial]).is_ok());
    let refused = Keymap::new(vec![sketch, action("part", KeymapContext::Part)]);
    assert!(refused.unwrap_err().contains("\"sketch\""));
}
