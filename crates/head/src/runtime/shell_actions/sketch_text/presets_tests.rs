// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_gui::GuiTextRun;

fn text(letters: &str) -> TextContent {
    let run = GuiTextRun {
        text: letters.into(),
        ..Default::default()
    };
    TextContent {
        runs: vec![run],
        ..Default::default()
    }
}

fn named(preset: &str, letters: &str) -> NamedContent {
    NamedContent {
        content: text(letters),
        preset: preset.into(),
        is_last_used: false,
    }
}

fn key(entity: u64) -> TextKey {
    (DocumentId::new(1).unwrap(), DocumentSketchId(1), entity)
}

#[test]
fn a_changed_text_keeps_its_preset_through_a_new_name() {
    let mut presets = TextPresets::default();
    presets.save("f", &text("ab"));
    presets.note_accepted(key(4), named("f", "c"));
    assert_eq!(presets.shown(&named("f", "c")).shown(), "*f");
    presets.rename("f", "g").unwrap();
    assert_eq!(presets.owner(key(4)), "g");
    presets.save("g", &text("c"));
    assert_eq!(presets.shown(&named("g", "c")).shown(), "g");
    let last = presets
        .choose(GuiTextPresets::LAST_USED, &text(""))
        .unwrap();
    assert!(last.is_last_used && last.preset == "g");
}

#[test]
fn a_new_text_starts_as_the_user_chose() {
    let mut presets = TextPresets::default();
    presets.save("g", &text("1/2"));
    assert!(presets.new_text().content.is_blank());
    presets.set_new_text(GuiTextPresets::CURRENT_PRESET, "g");
    assert_eq!(presets.new_text().content, text("1/2"));
    presets.note_accepted(key(4), named("g", "wide"));
    presets.set_new_text(GuiTextPresets::LAST_USED, "g");
    assert_eq!(presets.new_text().content, text("wide"));
    presets.set_new_text(GuiTextPresets::NO_PRESET, "g");
    assert!(presets.new_text().preset.is_empty());
}

#[test]
fn a_deleted_preset_leaves_the_texts_and_the_default() {
    let mut presets = TextPresets::default();
    presets.save("g", &text("1/2"));
    presets.set_new_text(GuiTextPresets::CURRENT_PRESET, "g");
    presets.note_accepted(key(4), named("g", "1/2"));
    presets.delete("g");
    assert_eq!(presets.owner(key(4)), "");
    let shown = presets.shown(&presets.new_text());
    assert_eq!(
        (shown.names.len(), shown.new_text),
        (0, GuiNewTextPreset::NoPreset)
    );
    assert!(presets.choose("g", &text("")).is_err());
}

#[test]
fn the_last_used_preset_is_the_first_one_and_a_used_name_is_refused() {
    let mut presets = TextPresets::default();
    for name in ["a", "b", "c"] {
        presets.save(name, &text(name));
    }
    presets.choose("a", &text("")).unwrap();
    presets.set_order(GuiTextPresets::NAME_ORDER);
    let shown = presets.shown(&NamedContent::default());
    assert_eq!(shown.names, ["a", "c", "b"]);
    assert_eq!(shown.order, GuiTextPresetOrder::Name);
    assert!(presets.rename("a", "b").unwrap_err().contains("\"b\""));
}

#[test]
fn the_options_file_keeps_the_presets() {
    let mut presets = TextPresets::default();
    presets.save("g", &text("1/2"));
    let stored = serde_yaml_ng::to_string(&presets.saved).unwrap();
    let read: SavedPresets = serde_yaml_ng::from_str(&stored).unwrap();
    assert_eq!(read, presets.saved);
}
