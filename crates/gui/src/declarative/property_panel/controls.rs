// SPDX-License-Identifier: GPL-2.0-only
//! Stateless ImGui control, diagnostic, and lifecycle action renderers for [`PropertyPanelSpec`].

use super::{
    CustomViewDrawer, PropertyPanelEvent,
    choices::draw_choice,
    inputs::{FieldStates, draw_quantity_input, draw_text_input},
};
use crate::accessible_controls::AccessibleControls;
use imgui::{CollapsingHeader, StyleColor, Ui};
use oblikovati_command_core::{
    CustomViewId, PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::{Diagnostic, Severity};

pub(super) fn draw_section(
    ui: &Ui,
    section: &mut PanelSection,
    fields: &FieldStates<'_>,
    active_selector: &mut Option<String>,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let opened = draw_section_header(ui, section);
    section.collapsed = !opened;
    if opened {
        draw_controls(ui, section, fields, active_selector, custom_drawer, events);
    }
}

fn draw_section_header(ui: &Ui, section: &PanelSection) -> bool {
    let header_label = format!("{}##section-{}", section.title, section.id);
    let opened = CollapsingHeader::new(&header_label)
        .default_open(!section.collapsed)
        .build(ui);
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_item_checked(ui, role, &section.title, true, Some(opened));
    if opened && ui.is_item_toggled_open() {
        ui.set_scroll_here_y_with_ratio(0.);
    }
    opened
}

impl super::PropertyPanelRenderer {
    /// The controls of one page of a window that has its own title and its own buttons.
    pub(crate) fn draw_page(
        ui: &Ui,
        page: &mut PanelSection,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        let spec = PropertyPanelSpec::new("", "");
        let fields = FieldStates::of(&spec);
        draw_controls(ui, page, &fields, &mut None, &mut None, events);
    }
}

pub(super) fn draw_controls(
    ui: &Ui,
    section: &mut PanelSection,
    fields: &FieldStates<'_>,
    active_selector: &mut Option<String>,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    for control in &mut section.controls {
        let top = ui.cursor_screen_pos()[1];
        draw_one_control(
            (ui, control, fields),
            active_selector,
            custom_drawer,
            events,
        );
        super::slider::draw_slider(ui, control, fields, events);
        fields.hints.hold(ui, control.id(), top);
    }
}

fn draw_one_control(
    (ui, control, fields): (&Ui, &mut PanelControlSpec, &FieldStates<'_>),
    active: &mut Option<String>,
    drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let disabled = fields.disabled.contains(control.id());
    // A quantity field disables itself, because its menu can be available before its value.
    let is_quantity = matches!(control, PanelControlSpec::QuantityInput { .. });
    let _state = ui.begin_disabled(disabled && !is_quantity);
    let _refused = fields.refusal_color(ui, control.id());
    let drawn = draw_text_input(ui, control, fields, events)
        || draw_quantity_input(ui, control, fields, events)
        || draw_choice(ui, control, fields.lists, events)
        || super::table::draw_table_control(ui, control, fields.disabled, events);
    if !drawn && !super::table::draw_accept_button(ui, control, fields.can_ok, events) {
        draw_control((ui, control, !disabled), active, drawer, events);
        super::pick_names::draw_pick_names(ui, control, &fields.hints);
    }
}

fn draw_control(
    (ui, control, enabled): (&Ui, &mut PanelControlSpec, bool),
    active_selector: &mut Option<String>,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    if let Some((field, count)) = SelectorField::from_control(control) {
        field.draw(ui, count, enabled, active_selector, events);
    } else {
        draw_simple_control(ui, control, custom_drawer, events);
    }
}

fn draw_simple_control(
    ui: &Ui,
    control: &mut PanelControlSpec,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    match control {
        PanelControlSpec::Toggle { id, label, checked } => {
            if draw_check_box(ui, id, label, checked) {
                let val = PanelValue::Toggle(*checked);
                events.push(PropertyPanelEvent::changed(id, val));
            }
        }
        PanelControlSpec::CustomView { label, view_id, .. } => {
            draw_custom_view(ui, label, view_id, custom_drawer);
        }
        other => super::table::draw_button_or_note(ui, other, events),
    }
}

fn draw_check_box(ui: &Ui, id: &str, label: &str, checked: &mut bool) -> bool {
    let changed = ui.check_row(format!("{label}##{id}"), checked);
    crate::accessibility::record_last_item_checked(
        ui,
        crate::GuiAccessibleRole::CheckBox,
        label,
        true,
        Some(*checked),
    );
    changed
}

/// The box that shows or hides the result in the view while the panel is open.
pub(super) fn draw_preview_switch(ui: &Ui, shown: &mut bool) {
    draw_check_box(ui, "panel-preview", "Preview", shown);
}

fn draw_custom_view(
    ui: &Ui,
    label: &str,
    view_id: &CustomViewId,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
) {
    if let Some(drawer) = custom_drawer.as_deref_mut() {
        drawer(ui, view_id);
    } else {
        ui.muted_text(format!("{label} [{}]", view_id.0));
    }
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, label, true);
}

/// A field that takes picks from the model.
struct SelectorField<'a> {
    id: &'a str,
    label: &'a str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
}

impl<'a> SelectorField<'a> {
    fn from_control(control: &'a mut PanelControlSpec) -> Option<(Self, &'a mut usize)> {
        let PanelControlSpec::Selector {
            id,
            label,
            kind,
            min_count,
            max_count,
            selected_count,
        } = control
        else {
            return None;
        };
        Some((
            Self::new(id, label, (*kind, *min_count, *max_count)),
            selected_count,
        ))
    }

    fn new(
        id: &'a str,
        label: &'a str,
        (kind, min_count, max_count): (SelectorKind, usize, Option<usize>),
    ) -> Self {
        Self {
            id,
            label,
            kind,
            min_count,
            max_count,
        }
    }

    fn draw(
        &self,
        ui: &Ui,
        selected_count: &mut usize,
        enabled: bool,
        active_selector: &mut Option<String>,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        let is_active = active_selector.as_deref() == Some(self.id);
        if self.draw_button(ui, *selected_count, is_active, enabled) {
            self.activate(active_selector, events);
        }
        if *selected_count > 0 && draw_clear_button(ui, self.id, self.label) {
            *selected_count = 0;
            let empty = PanelValue::Selection(Vec::new());
            events.push(PropertyPanelEvent::changed(self.id, empty));
        }
    }

    fn activate(&self, active_selector: &mut Option<String>, events: &mut Vec<PropertyPanelEvent>) {
        *active_selector = Some(self.id.to_owned());
        events.push(PropertyPanelEvent::SelectorActivated {
            field_id: self.id.to_owned(),
            kind: self.kind,
        });
    }

    /// True when the user clicked the button.
    fn draw_button(&self, ui: &Ui, selected_count: usize, is_active: bool, enabled: bool) -> bool {
        let Self { id, label, .. } = *self;
        let range = match self.max_count {
            Some(max) => format!("{selected_count}/{max}"),
            None => format!("{selected_count} (min {})", self.min_count),
        };
        let caption = selector_button_caption(label, selected_count, &range);
        let _color = is_active.then(|| {
            let pressed = ui.style_color(StyleColor::ButtonActive);
            crate::widget_abi::push_style_color(ui, StyleColor::Button, pressed)
        });
        let clicked = ui.push_button(format!("{caption}##sel-{id}"));
        let role = crate::GuiAccessibleRole::Button;
        crate::declarative::accessible_values::record_last_value(ui, role, label, &range, enabled);
        clicked
    }
}

fn selector_button_caption(label: &str, selected_count: usize, range: &str) -> String {
    if label == "Profiles" && selected_count > 0 {
        let noun = if selected_count == 1 {
            "Profile"
        } else {
            "Profiles"
        };
        return format!("{label}: {selected_count} {noun}");
    }
    format!("{label}: {range}")
}

/// Remove all items of a selection field in one step.
fn draw_clear_button(ui: &Ui, id: &str, label: &str) -> bool {
    ui.same_line();
    ui.sign_button(format!("x##clear-{id}"), &format!("Clear {label}"), [0.; 2])
}

/// The name for `focus_field` that gives the keyboard to the last button. On a question page this is
/// the answer that changes nothing (stretch-46).
pub const LAST_ANSWER: &str = "panel-cancel";

pub(super) fn draw_lifecycle_actions(
    ui: &Ui,
    spec: &PropertyPanelSpec,
    (diagnostics, focus): (&[Diagnostic], Option<&str>),
    events: &mut Vec<PropertyPanelEvent>,
) {
    let valid = !diagnostics.iter().any(|d| d.severity == Severity::Error);
    let can_ok = spec.actions.can_ok && valid;
    events.retain(|event| can_ok || *event != PropertyPanelEvent::Confirm);
    let can = (can_ok, spec.actions.can_apply && valid);
    draw_lifecycle_buttons(ui, spec, can, focus == Some(LAST_ANSWER), events);
}

fn draw_lifecycle_buttons(
    ui: &Ui,
    spec: &PropertyPanelSpec,
    (can_ok, can_apply): (bool, bool),
    focuses_last: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    draw_panel_help_button(ui, spec);
    let ok = format!("{}##panel-ok", spec.actions.ok_label);
    draw_action_button(ui, &ok, can_ok, PropertyPanelEvent::Ok, events);
    ui.same_line();
    let apply_ev = PropertyPanelEvent::Apply;
    draw_action_button(ui, "Apply##panel-apply", can_apply, apply_ev, events);
    ui.same_line();
    draw_cancel_button(ui, spec, focuses_last, events);
    draw_driven_close_button(ui, spec, can_ok, events);
}

fn draw_cancel_button(
    ui: &Ui,
    spec: &PropertyPanelSpec,
    has_focus: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    if has_focus {
        ui.set_keyboard_focus_here();
    }
    let label = format!("{}##panel-cancel", spec.actions.cancel_label);
    let event = PropertyPanelEvent::Cancel;
    draw_action_button(ui, &label, spec.actions.can_cancel, event, events);
}

fn draw_panel_help_button(ui: &Ui, spec: &PropertyPanelSpec) {
    if matches!(
        spec.command_id.as_str(),
        "Sketch3D.ProjectToSurface" | "Sketch3D.IntersectionCurve" | "Sketch3D.SilhouetteCurve"
    ) {
        let _ = ui.push_button("Help##panel-help");
        ui.same_line();
    }
}

fn draw_driven_close_button(
    ui: &Ui,
    spec: &PropertyPanelSpec,
    can_ok: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    if is_driven_spatial_dimension(spec) {
        ui.same_line();
        draw_action_button(
            ui,
            "Close Editor##panel-x-driven",
            can_ok,
            PropertyPanelEvent::Ok,
            events,
        );
    }
}

fn is_driven_spatial_dimension(spec: &PropertyPanelSpec) -> bool {
    spec.command_id == "Sketch3D.Dimension"
        && spec.sections.iter().flat_map(|s| &s.controls).any(
            |c| matches!(c, PanelControlSpec::Toggle { id, checked: true, .. } if id == "driven"),
        )
}

pub(super) fn draw_action_button(
    ui: &Ui,
    label: &str,
    enabled: bool,
    event: PropertyPanelEvent,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let _dis = ui.begin_disabled(!enabled);
    let clicked = ui.push_button(label);
    // An open list, such as the one of the ribbon panels, takes the first press for itself.
    let pressed = crate::popup_press::pressed(ui);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::Button, label, enabled);
    explain_apply(ui, &event);
    if clicked || pressed {
        events.push(event);
    }
}

/// The other buttons have a usual name. Apply differs from OK, thus it tells its name.
fn explain_apply(ui: &Ui, event: &PropertyPanelEvent) {
    let explains = *event == PropertyPanelEvent::Apply;
    if explains && crate::widget_abi::disabled_item_mouse_hovered(ui) {
        ui.tip_text("Apply");
    }
}

pub(super) fn push_unique_diagnostic(spec: &mut PropertyPanelSpec, diagnostic: Diagnostic) {
    let duplicate = spec
        .diagnostics
        .iter()
        .any(|d| d.severity == diagnostic.severity && d.message == diagnostic.message);
    if !duplicate {
        spec.diagnostics.push(diagnostic);
    }
}
