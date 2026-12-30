// SPDX-License-Identifier: GPL-2.0-only
//! The letters keep their style while the user changes the text (#4434).

use super::GuiTextEmphasis::{Bold, Italic};
use super::*;

#[test]
fn a_change_in_the_middle_keeps_the_styles_around_it() {
    let text = GuiRichText::plain("Hull note A").with_emphasis(0..4, Italic, true);
    let changed = text.changed_to("Hull check note A");
    assert_eq!(changed.text(), "Hull check note A");
    assert!(changed.has_emphasis(0..4, Italic));
    assert!(!changed.has_emphasis(4..6, Italic));
    assert!(changed.changed_to("").runs.is_empty());
}

#[test]
fn a_style_is_on_when_all_the_selected_letters_have_it() {
    let text = GuiRichText::plain("Inspection").with_emphasis(0..4, Bold, true);
    assert!(text.has_emphasis(0..4, Bold) && !text.has_emphasis(0..5, Bold));
    let regular = text.with_emphasis(0..10, Bold, false);
    assert_eq!(regular, GuiRichText::plain("Inspection"));
}

#[test]
fn an_inserted_value_replaces_the_selected_letters() {
    let mut draft = TextDraft::start(&GuiRichText::plain("Sheet X of 3"));
    draft.selection = 6..7;
    draft.insert("<Sheet Number>", "");
    assert_eq!(draft.buffer, "Sheet <Sheet Number> of 3");
    assert_eq!(draft.selection, 20..20);
    let mut accent = TextDraft::start(&GuiRichText::plain("é"));
    accent.insert("2", "");
    assert_eq!(accent.shown.text(), "é2");
    assert_eq!(rich_text::letters_before("é2", 2), 1);
}

/// The notes of a drawing keep their runs as JSON, and a file from before has only three names.
#[test]
fn a_run_writes_only_the_new_styles_that_it_has() {
    let run = GuiTextRun {
        text: "Hull".into(),
        ..Default::default()
    };
    let saved = r#"{"text":"Hull","bold":false,"italic":false}"#;
    assert_eq!(serde_json::to_string(&run).unwrap(), saved);
    assert_eq!(serde_json::from_str::<GuiTextRun>(saved).unwrap(), run);
}
