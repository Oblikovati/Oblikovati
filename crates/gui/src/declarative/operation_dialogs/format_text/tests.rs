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
    assert_eq!(
        with_inserted("Sheet X of 3", 6..7, "<Sheet Number>"),
        "Sheet <Sheet Number> of 3"
    );
    assert_eq!(with_inserted("é", 1..1, "2"), "é2");
    assert_eq!(letters_before("é2", 2), 1);
}
