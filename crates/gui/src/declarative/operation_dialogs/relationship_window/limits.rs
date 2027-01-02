// SPDX-License-Identifier: GPL-2.0-only
//! The name and the limits of a constraint, below the command buttons.

use super::GuiConstraintDraft;
use crate::accessibility::record_input;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const VALUE_COLUMN: f32 = 170.;

pub(super) fn draw(ui: &Ui, draft: &mut GuiConstraintDraft) {
    draw_name(ui, draft);
    ui.plain_text("Limits");
    let _disabled = ui.begin_disabled(!draft.kind.has_limits_for(draft.solution));
    let caption = draft.kind.value().map_or("Offset", |(caption, ..)| caption);
    ui.check_row(
        format!("Use {caption} As Resting Position"),
        &mut draft.resting,
    );
    let init = limit_init(draft);
    limit(ui, "Maximum", &init, &mut draft.maximum);
    limit(ui, "Minimum", &init, &mut draft.minimum);
}

fn draw_name(ui: &Ui, draft: &mut GuiConstraintDraft) {
    ui.separator();
    ui.plain_text("Name");
    ui.same_line_with_pos(VALUE_COLUMN);
    ui.set_next_item_width(-1.);
    ui.input_text("##relationship-name", &mut draft.name)
        .build();
    record_input(ui, "Name", &draft.name, true);
}

fn limit_init(draft: &GuiConstraintDraft) -> String {
    if !draft.value.trim().is_empty() {
        return draft.value.clone();
    }
    draft
        .kind
        .value()
        .map_or("", |(.., start)| start)
        .to_owned()
}

fn limit(ui: &Ui, caption: &str, start: &str, value: &mut Option<String>) {
    let mut is_on = value.is_some();
    if ui.check_row(caption, &mut is_on) {
        *value = is_on.then(|| start.to_owned());
    }
    ui.same_line_with_pos(VALUE_COLUMN);
    let enabled = value.is_some();
    let _disabled = ui.begin_disabled(!enabled);
    let mut text = value.clone().unwrap_or_default();
    let name = format!("{caption} Value");
    ui.set_next_item_width(-1.);
    let changed = ui.input_text(format!("##{name}"), &mut text).build();
    record_input(ui, &name, &text, enabled);
    if changed && enabled {
        *value = Some(text);
    }
}
