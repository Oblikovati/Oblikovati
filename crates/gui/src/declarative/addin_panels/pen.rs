// SPDX-License-Identifier: GPL-2.0-only
//! Draw one list of add-in controls and send what a person does in them (#4411).

use super::{canvas, containers, inputs, lists, plot, readouts, text_drafts::TextDrafts};
use crate::{
    DeclarativeGuiEvent, GuiAccessibleRole as Role, accessible_controls::AccessibleControls,
};
use imgui::Ui;
use oblikovati_api::{
    types::{
        CALLOUT_ERROR, PANEL_ACCORDION, PANEL_BUTTON, PANEL_CALLOUT, PANEL_CANVAS2_D,
        PANEL_CHECK_BOX, PANEL_COMBO_BOX, PANEL_DROPDOWN, PANEL_GRID, PANEL_GROUP, PANEL_LOG_VIEW,
        PANEL_PLOT, PANEL_PROGRESS_BAR, PANEL_READOUT, PANEL_REFERENCE_LIST, PANEL_SEGMENTED,
        PANEL_SEPARATOR, PANEL_SLIDER, PANEL_TABLE, PANEL_TABS, PANEL_TEXT_BOX, PANEL_TREE,
        PANEL_VALUE_EDITOR,
    },
    wire::PanelControlSpec,
};
use oblikovati_command_core::{AddInControlId, AddInPanelEvent};

/// The place where the next control goes, and the way back of its events.
pub(super) struct PanelPen<'a> {
    pub ui: &'a Ui,
    /// The ID of the dockable window, task panel, or modal dialog.
    pub panel: &'a str,
    /// The space for a control in pixels; a cell of a grid makes it smaller.
    pub width: f32,
    pub drafts: &'a mut TextDrafts,
    pub out: &'a mut Vec<DeclarativeGuiEvent>,
}

impl PanelPen<'_> {
    pub(super) fn draw_all(&mut self, controls: &[PanelControlSpec]) {
        for (index, control) in controls.iter().enumerate() {
            if control.visible.as_deref() == Some(&false) {
                continue;
            }
            let _id = self.ui.push_id_usize(index);
            self.draw(control);
        }
    }

    pub(super) fn draw(&mut self, control: &PanelControlSpec) {
        let ui = self.ui;
        let _state = ui.begin_disabled(control.enabled.as_deref() == Some(&false));
        // One group makes the tooltip work on the caption and on the field.
        ui.group(|| self.draw_kind(control));
        if !control.tooltip.is_empty() && ui.is_item_hovered() {
            ui.tooltip(|| ui.plain_text(&control.tooltip));
        }
        self.draw_validation(control);
    }

    fn draw_kind(&mut self, control: &PanelControlSpec) {
        match control.kind {
            PANEL_GRID => containers::grid(self, control),
            PANEL_GROUP => containers::group(self, control),
            PANEL_TABS => containers::tabs(self, control),
            PANEL_ACCORDION => containers::accordion(self, control),
            PANEL_REFERENCE_LIST => lists::references(self, control),
            PANEL_TREE => lists::tree(self, control),
            PANEL_TABLE => lists::table(self, control),
            PANEL_PLOT => plot::draw(self, control),
            PANEL_CANVAS2_D => canvas::draw(self, control),
            _ => self.draw_field(control),
        }
    }

    fn draw_field(&mut self, control: &PanelControlSpec) {
        match control.kind {
            PANEL_TEXT_BOX => inputs::text_box(self, control),
            PANEL_VALUE_EDITOR => inputs::value_editor(self, control),
            PANEL_CHECK_BOX => inputs::check_box(self, control),
            PANEL_DROPDOWN => inputs::dropdown(self, control),
            PANEL_COMBO_BOX => inputs::combo_box(self, control),
            PANEL_SLIDER => inputs::slider(self, control),
            PANEL_SEGMENTED => inputs::segmented(self, control),
            PANEL_BUTTON => readouts::button(self, control),
            PANEL_SEPARATOR => self.ui.separator(),
            PANEL_CALLOUT => readouts::callout(self, control),
            PANEL_READOUT => readouts::readout(self, control),
            PANEL_LOG_VIEW => readouts::log_view(self, control),
            PANEL_PROGRESS_BAR => readouts::progress_bar(self, control),
            _ => readouts::label(self, control),
        }
    }

    fn draw_validation(&mut self, control: &PanelControlSpec) {
        if control.validation_text.is_empty() {
            return;
        }
        let severity = match control.callout_severity.0 {
            0 => CALLOUT_ERROR,
            _ => control.callout_severity,
        };
        self.colored_text(
            readouts::severity_color(self.ui, severity),
            &control.validation_text,
        );
    }

    /// A caption above its field: a long caption stays readable in a narrow window (#1490).
    pub(super) fn caption(&self, control: &PanelControlSpec) {
        let text = match control.unit.is_empty() {
            true => control.text.clone(),
            false => format!("{} [{}]", control.text, control.unit),
        };
        if !text.trim().is_empty() {
            self.text(&text);
        }
    }

    /// Text that stays in the width of the control.
    pub(super) fn text(&self, text: &str) {
        let _wrap = self.wrap();
        self.ui.text_wrapped(text);
        crate::accessibility::record_last_item(self.ui, Role::StaticText, text, true);
    }

    fn wrap(&self) -> imgui::TextWrapPosStackToken<'_> {
        let right = self.ui.cursor_pos()[0] + self.width.max(1.);
        self.ui.push_text_wrap_pos_with_pos(right)
    }

    pub(super) fn colored_text(&self, color: [f32; 4], text: &str) {
        let slot = imgui::StyleColor::Text;
        let _color = crate::widget_abi::push_style_color(self.ui, slot, color);
        self.text(text);
    }

    pub(super) fn at(&self, control: &PanelControlSpec) -> AddInControlId {
        AddInControlId {
            panel: self.panel.to_owned(),
            control: control.id.clone(),
        }
    }

    pub(super) fn send(&mut self, event: AddInPanelEvent) {
        self.out.push(DeclarativeGuiEvent::AddInPanel(event));
    }

    pub(super) fn send_value(&mut self, control: &PanelControlSpec, value: impl Into<String>) {
        let at = self.at(control);
        self.send(AddInPanelEvent::ValueChanged {
            at,
            value: value.into(),
        });
    }

    /// The add-in hears a button as the start of its command.
    pub(super) fn run(&mut self, command: &str) {
        self.out
            .push(DeclarativeGuiEvent::ExecuteCommand(command.to_owned()));
    }

    /// Tell a screen reader the caption of the field that was drawn last.
    pub(super) fn record_field(&mut self, role: Role, control: &PanelControlSpec) {
        let name = match control.text.is_empty() {
            true => &control.id,
            false => &control.text,
        };
        crate::accessibility::record_last_item(self.ui, role, name, true);
        if self.ui.is_item_active() || self.ui.is_item_focused() {
            self.drafts.focused = Some(self.at(control));
        }
    }
}
