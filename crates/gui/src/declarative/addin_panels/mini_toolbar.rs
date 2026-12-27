// SPDX-License-Identifier: GPL-2.0-only
//! The small toolbars of the add-ins over the 3D view (#4423).

use super::{pen::PanelPen, text_drafts::TextDrafts, windows::draw_answer};
use crate::accessible_controls::AccessibleControls;
use crate::{DeclarativeGuiEvent, GuiAccessibleRole as Role};
use imgui::{Condition, Ui, WindowFlags};
use oblikovati_api::{
    types::{
        MINI_TOOLBAR_BUTTON, MINI_TOOLBAR_CHECKBOX, MINI_TOOLBAR_COMBO, MINI_TOOLBAR_SLIDER,
        MINI_TOOLBAR_TEXT_EDITOR, MINI_TOOLBAR_VALUE_EDITOR, PANEL_CHECK_BOX, PANEL_DROPDOWN,
        PANEL_SLIDER, PANEL_TEXT_BOX, PANEL_VALUE_EDITOR,
    },
    wire::{MiniToolbarControlSpec, MiniToolbarSpec, PanelControlSpec},
};
use oblikovati_command_core::AddInPanelEvent;

const FIELD_WIDTH: f32 = 180.;
const EDITOR_LINES: f32 = 4.;

/// The panel name of the text drafts; it cannot be the ID of a dockable window.
pub(super) fn draft_name(toolbar: &str) -> String {
    format!("toolbar/{toolbar}")
}

const TOOLBAR_FLAGS: WindowFlags = WindowFlags::from_bits_truncate(
    WindowFlags::NO_TITLE_BAR.bits()
        | WindowFlags::NO_DOCKING.bits()
        | WindowFlags::NO_MOVE.bits()
        | WindowFlags::NO_SAVED_SETTINGS.bits()
        | WindowFlags::NO_FOCUS_ON_APPEARING.bits()
        | WindowFlags::ALWAYS_AUTO_RESIZE.bits(),
);

/// Draw the toolbar with its corner at `place`.
pub(super) fn draw(
    ui: &Ui,
    spec: &MiniToolbarSpec,
    place: [f32; 2],
    drafts: &mut TextDrafts,
    out: &mut Vec<DeclarativeGuiEvent>,
) {
    let panel = draft_name(&spec.id);
    crate::widget_abi::window_position(ui, place, Condition::Always);
    let window = ui.window(format!("##addin-{panel}")).flags(TOOLBAR_FLAGS);
    window.build(|| draw_toolbar_window(ui, spec, &panel, drafts, out));
}

fn draw_toolbar_window(
    ui: &Ui,
    spec: &MiniToolbarSpec,
    panel: &str,
    drafts: &mut TextDrafts,
    out: &mut Vec<DeclarativeGuiEvent>,
) {
    crate::accessibility::record_current_window(ui, Role::Toolbar, &spec.id);
    let mut pen = PanelPen {
        ui,
        panel,
        width: FIELD_WIDTH,
        drafts,
        out,
    };
    draw_contents(&mut pen, spec);
}

fn draw_contents(pen: &mut PanelPen, spec: &MiniToolbarSpec) {
    if !spec.heads_up_text.is_empty() {
        pen.text(&spec.heads_up_text);
    }
    for (index, control) in spec.controls.iter().flatten().enumerate() {
        let _id = pen.ui.push_id_usize(index);
        draw_control(pen, spec, control);
    }
    draw_ends(pen, spec);
}

fn draw_control(pen: &mut PanelPen, spec: &MiniToolbarSpec, control: &MiniToolbarControlSpec) {
    let changed = match control.kind {
        MINI_TOOLBAR_BUTTON => button(pen, control),
        MINI_TOOLBAR_TEXT_EDITOR => text_editor(pen, control),
        _ => field(pen, control),
    };
    if !control.tooltip.is_empty() && pen.ui.is_item_hovered() {
        pen.ui.tip_text(&control.tooltip);
    }
    if let Some(value) = changed {
        pen.send(AddInPanelEvent::MiniToolbarChanged {
            toolbar: spec.id.clone(),
            control: control.id.clone(),
            value,
        });
    }
}

fn button(pen: &PanelPen, control: &MiniToolbarControlSpec) -> Option<String> {
    let name = match control.label.is_empty() {
        true => &control.id,
        false => &control.label,
    };
    let clicked = pen.ui.push_button(format!("{name}##button"));
    crate::accessibility::record_button(pen.ui, name, true);
    clicked.then(String::new)
}

fn text_editor(pen: &mut PanelPen, control: &MiniToolbarControlSpec) -> Option<String> {
    let control = panel_control(control);
    pen.caption(&control);
    let at = pen.at(&control);
    let size = [
        pen.width,
        EDITOR_LINES * pen.ui.text_line_height_with_spacing(),
    ];
    let text = pen.drafts.text(&at, &control.value);
    let editor = pen.ui.input_text_multiline("##field", text, size);
    let edited = editor.build();
    let shown = text.clone();
    pen.record_field(Role::TextInput, &control, &shown);
    edited.then_some(shown)
}

/// The other controls look and work as the controls of a panel; only their event is different.
fn field(pen: &mut PanelPen, control: &MiniToolbarControlSpec) -> Option<String> {
    let before = pen.out.len();
    pen.draw(&panel_control(control));
    let sent = pen.out.split_off(before);
    let mut values = sent.into_iter().filter_map(|event| match event {
        DeclarativeGuiEvent::AddInPanel(AddInPanelEvent::ValueChanged { value, .. }) => Some(value),
        _ => None,
    });
    values.next_back()
}

pub(super) fn panel_control(control: &MiniToolbarControlSpec) -> PanelControlSpec {
    let (kind, value) = control_kind_value(control);
    PanelControlSpec {
        id: control.id.clone(),
        kind,
        text: control.label.clone(),
        value,
        min: control.min,
        max: control.max,
        options: control.options.clone(),
        ..Default::default()
    }
}

fn control_kind_value(
    control: &MiniToolbarControlSpec,
) -> (oblikovati_api::types::PanelControlKind, String) {
    let options = control.options.as_deref().unwrap_or_default();
    let chosen = usize::try_from(control.selected)
        .ok()
        .and_then(|i| options.get(i));
    match control.kind {
        MINI_TOOLBAR_CHECKBOX => (PANEL_CHECK_BOX, control.checked.to_string()),
        MINI_TOOLBAR_SLIDER => (PANEL_SLIDER, control.number.to_string()),
        MINI_TOOLBAR_COMBO => (PANEL_DROPDOWN, chosen.cloned().unwrap_or_default()),
        MINI_TOOLBAR_VALUE_EDITOR => (PANEL_VALUE_EDITOR, control.value.clone()),
        _ => (PANEL_TEXT_BOX, control.value.clone()),
    }
}

fn draw_ends(pen: &mut PanelPen, spec: &MiniToolbarSpec) {
    let ends = [
        ("OK", "ok", spec.show_ok),
        ("Apply", "apply", spec.show_apply),
        ("Cancel", "cancel", spec.show_cancel),
    ];
    for (label, gesture, _) in ends.into_iter().filter(|end| end.2) {
        if draw_answer(pen, label, true) {
            let toolbar = spec.id.clone();
            pen.send(AddInPanelEvent::MiniToolbarCommitted { toolbar, gesture });
        }
    }
}
