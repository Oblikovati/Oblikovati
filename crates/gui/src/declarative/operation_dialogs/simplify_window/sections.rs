// SPDX-License-Identifier: GPL-2.0-only
//! The sections for the source, the envelopes, and the new part.

use super::{GuiDetailRule, GuiEnvelopeScope, GuiEnvelopeShape, GuiSimplifyDraft};
use super::{GuiSimplifyWindow, position};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::{input as text_row, toggle};
use imgui::Ui;

/// The command reads the assembly as the view shows it, thus each list has one row.
pub(super) fn input(ui: &Ui, window: &GuiSimplifyWindow, _: &mut GuiSimplifyDraft) {
    for (label, shown) in ["Model State", "View", "Position"]
        .into_iter()
        .zip(&window.input)
    {
        one_choice(ui, label, shown);
    }
}

pub(super) fn one_choice(ui: &Ui, label: &str, shown: &str) {
    let _ = ui.drop_list(label, shown).choose(&mut 0, &[shown]);
}

pub(super) fn envelopes(ui: &Ui, window: &GuiSimplifyWindow, draft: &mut GuiSimplifyDraft) {
    ui.plain_text("Replace");
    for scope in GuiEnvelopeScope::ALL {
        ui.same_line();
        if toggle(ui, scope.label(), draft.envelope == scope, true) {
            choose_scope(draft, scope);
        }
    }
    if draft.envelope != GuiEnvelopeScope::None {
        draw_envelope_shape(ui, window, draft);
    }
}

fn draw_envelope_shape(ui: &Ui, window: &GuiSimplifyWindow, draft: &mut GuiSimplifyDraft) {
    let all = GuiEnvelopeShape::ALL;
    let labels = all.map(GuiEnvelopeShape::label);
    let mut chosen = position(&all, &draft.shape);
    if ui
        .drop_list("Type##envelope", labels[chosen])
        .name("Type")
        .choose(&mut chosen, &labels)
    {
        draft.shape = all[chosen];
    }
    for (name, size) in &window.envelope_sizes {
        ui.plain_text(format!("{name}: {size}"));
        ui.tell_field(name, size);
    }
}

/// No envelopes with the crossed circle means no simplification of the features too.
fn choose_scope(draft: &mut GuiSimplifyDraft, scope: GuiEnvelopeScope) {
    draft.envelope = scope;
    if scope == GuiEnvelopeScope::None {
        draft.set_rules(GuiDetailRule::None);
    }
}

pub(super) fn output(ui: &Ui, _: &GuiSimplifyWindow, draft: &mut GuiSimplifyDraft) {
    one_choice(ui, "Type", "New Part File");
    one_choice(ui, "Template", "Standard.opd");
    let _ = text_row(ui, "Name", &mut draft.name, true);
    let _ = text_row(ui, "Location", &mut draft.location, true);
    one_choice(ui, "BOM Structure", "Default");
    one_choice(ui, "Style", "Maintain Each Solid Body");
}

pub(super) fn advanced(ui: &Ui, _: &GuiSimplifyWindow, draft: &mut GuiSimplifyDraft) {
    for label in ["Break link", "Suppress link", "Rename"] {
        unavailable(
            ui,
            label,
            false,
            "The new part always keeps its link (#4433)",
        );
    }
    ui.check_row("Fill internal voids", &mut draft.fill_voids);
    ui.check_row("Remove internal parts", &mut draft.remove_internal);
    let colors = "Use color override from source component";
    ui.check_row(colors, &mut draft.color_override);
    let independent = "Make independent bodies on failed Boolean";
    let reason = "The style keeps each body, thus no Boolean can fail";
    unavailable(ui, independent, false, reason);
}

pub(super) fn unavailable(ui: &Ui, label: &str, mut shown: bool, reason: &str) {
    let _disabled = ui.begin_disabled(true);
    let _ = ui.check_row(label, &mut shown);
    ui.muted_text(reason);
}
