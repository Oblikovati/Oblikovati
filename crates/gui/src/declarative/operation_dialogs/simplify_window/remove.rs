// SPDX-License-Identifier: GPL-2.0-only
//! The sections for the parts and the features that the new part loses.

use super::sections::unavailable;
use super::{GuiDetailFilter, GuiDetailRule, GuiEnvelopeScope, GuiSimplifyDraft};
use super::{GuiSimplifyWindow, SIMPLIFY_DETAILS};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::{input, toggle};
use imgui::Ui;

pub(super) fn components(ui: &Ui, window: &GuiSimplifyWindow, draft: &mut GuiSimplifyDraft) {
    ui.check_row("Exclude parts by size", &mut draft.by_size);
    if draft.by_size {
        let _ = input(ui, "Max. Diagonal", &mut draft.max_diagonal, true);
    }
    // An envelope around a component at the top takes that component as one item.
    let is_top = draft.envelope == GuiEnvelopeScope::Top;
    let (items, ask) = match is_top {
        true => ("Components", "Select Components"),
        false => ("Parts", "Select Parts"),
    };
    ui.plain_text("Exclude");
    ui.same_line();
    match window.excluded {
        0 => ui.plain_text(ask),
        excluded => ui.plain_text(format!("{excluded} / {} {items}", window.total)),
    }
    if toggle(ui, "Exclude Parts", draft.picks_parts, true) {
        draft.picks_parts = !draft.picks_parts;
    }
}

pub(super) fn features(ui: &Ui, _: &GuiSimplifyWindow, draft: &mut GuiSimplifyDraft) {
    for (filter, (kind, size)) in draft.details.iter_mut().zip(SIMPLIFY_DETAILS) {
        detail(ui, filter, kind, size);
    }
    let reason = "Not available: the view cannot show single features of a component (#4433)";
    unavailable(ui, "Preserve feature selection", false, reason);
    unavailable(ui, "Highlight", false, reason);
}

fn detail(ui: &Ui, filter: &mut GuiDetailFilter, kind: &str, size: &str) {
    let rules = [
        (GuiDetailRule::None, "None"),
        (GuiDetailRule::All, "All"),
        (GuiDetailRule::Range, "Range"),
    ];
    let count = if size.is_empty() { 2 } else { 3 };
    let labels = rules.map(|(_, label)| label);
    let mut chosen = super::position(&rules.map(|(rule, _)| rule), &filter.rule);
    let list = ui.drop_list(kind, labels[chosen]);
    if list.choose(&mut chosen, &labels[..count]) {
        filter.rule = rules[chosen].0;
    }
    if filter.rule == GuiDetailRule::Range {
        let _ = input(ui, size, &mut filter.max, true);
    }
}
