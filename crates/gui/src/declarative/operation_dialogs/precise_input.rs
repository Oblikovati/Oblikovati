// SPDX-License-Identifier: GPL-2.0-only
//! Precise Input: exact coordinates for the next position of the active sketch tool (#4395, #4430).
use super::{
    precise_point::{Coordinates, GuiPrecisePoint, GuiSketchTriad, GuiTriadStep, number},
    toolbar_options::ToolbarOptions,
};
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiCommandState, GuiFrameRequest, GuiShellAction,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
    icons::{GuiRibbonIcons, IconGlyph},
};
use imgui::{StyleColor, StyleVar, Ui};
use std::cell::Cell;

const WINDOW: &str = "Precise Input";
const POSITION: [f32; 2] = [480., 200.];
const SIZE: [f32; 2] = [330., 190.];
const FIELD_WIDTH: f32 = 90.;
const REFERENCES: &str = "##precise-input-references";
/// The two reference modes: from the triad, or from the origin of the sketch.
const REFERENCE_ROWS: [(&str, bool); 2] = [("Relative", true), ("Absolute", false)];

/// Presentation-owned text and options; the sketch tool of the host keeps each entered position.
pub(crate) struct PreciseInputUi {
    dock: DockableState,
    /// The user asked for the window. It shows only while a tool can take a position.
    wanted: Cell<bool>,
    coordinates: Coordinates,
    from_triad: bool,
    values: [String; 2],
    /// The first field takes the keys in the next frame.
    focus: bool,
    is_shown: bool,
    options: ToolbarOptions,
}

impl Default for PreciseInputUi {
    fn default() -> Self {
        Self {
            dock: DockableState::default(),
            wanted: Cell::new(false),
            coordinates: Coordinates::default(),
            from_triad: true,
            values: Default::default(),
            focus: false,
            is_shown: false,
            options: ToolbarOptions::default(),
        }
    }
}

impl DockableWindow for PreciseInputUi {}

impl PreciseInputUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    /// The window closes with the tool, and comes back with the next one.
    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        if state.active_sketch.is_none() {
            self.wanted.set(false);
        }
        self.dock
            .set_open(self.wanted.get() && (!state.sketch_at_ready || state.sketch_move.is_some()));
    }

    pub(crate) fn open(&self) {
        self.wanted.set(true);
    }

    pub(crate) fn close(&self) {
        self.wanted.set(false);
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        request: &GuiFrameRequest,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let was_shown = std::mem::replace(&mut self.is_shown, self.dock.is_open());
        if !self.is_shown {
            return;
        }
        draw_triad(ui, request);
        self.draw_window(ui, was_shown, icons, actions);
    }

    fn draw_window(
        &mut self,
        ui: &Ui,
        was_shown: bool,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _alpha = ui.push_style_var(StyleVar::Alpha(self.options.alpha()));
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        if !was_shown {
            self.start(ui);
        }
        let mut open = true;
        Self::dockable_window(ui, WINDOW, &mut open)
            .build(|| self.draw_window_body(ui, icons, actions));
        if !open {
            self.wanted.set(false);
        }
    }

    fn draw_window_body(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.mode_controls(ui, icons);
        self.value_fields(ui, actions);
        self.triad_controls(ui, actions);
    }

    fn start(&mut self, ui: &Ui) {
        self.values = Default::default();
        self.focus = true;
        if !self.options.keeps_place {
            crate::widget_abi::place_next_window(ui, POSITION);
        }
    }

    fn mode_controls(&mut self, ui: &Ui, icons: &GuiRibbonIcons) {
        self.draw_reference_menu(ui, icons);
        ui.same_line();
        self.draw_coordinate_mode(ui);
    }

    fn draw_reference_menu(&mut self, ui: &Ui, icons: &GuiRibbonIcons) {
        let (shown, glyph) = if self.from_triad {
            ("Relative", IconGlyph::WorkCoordinateSystem)
        } else {
            ("Absolute", IconGlyph::WorkPoint)
        };
        if icons.compact_button(ui, &format!("{shown} reference"), glyph) {
            ui.open_popup(REFERENCES);
        }
        self.draw_reference_popup(ui);
    }

    fn draw_reference_popup(&mut self, ui: &Ui) {
        let Some(_menu) = ui.popup_menu(REFERENCES) else {
            return;
        };
        for (name, from_triad) in REFERENCE_ROWS {
            if ui
                .menu_row_config(name)
                .selected(from_triad == self.from_triad)
                .build()
            {
                self.from_triad = from_triad;
            }
        }
    }

    fn draw_coordinate_mode(&mut self, ui: &Ui) {
        let mut chosen = Coordinates::ALL
            .iter()
            .position(|row| row.0 == self.coordinates)
            .unwrap_or_default();
        let rows = Coordinates::ALL.map(|row| row.1);
        let list = ui.drop_list("##precise-coordinates", rows[chosen]);
        if list.name("Coordinate mode").choose(&mut chosen, &rows) {
            self.coordinates = Coordinates::ALL[chosen].0;
        }
    }

    /// Enter in a field gives the position. A value that is not a number stays, in red.
    fn value_fields(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if std::mem::take(&mut self.focus) {
            ui.set_keyboard_focus_here();
        }
        let mut submitted = false;
        for (label, value) in self.coordinates.labels().into_iter().zip(&mut self.values) {
            submitted |= draw_coordinate_field(ui, label, value);
        }
        let point = self.point();
        let disabled = ui.begin_disabled(point.is_none());
        let clicked = ui.push_button("Enter Point");
        drop(disabled);
        if let Some(point) = point.filter(|_| clicked || submitted) {
            actions.push(GuiShellAction::EnterPrecisePoint(point));
            self.values = Default::default();
        }
        self.focus = clicked || submitted;
    }

    fn point(&self) -> Option<GuiPrecisePoint> {
        let [first, second] = &self.values;
        let at = self.coordinates.place([number(first)?, number(second)?])?;
        Some(GuiPrecisePoint {
            at,
            from_triad: self.from_triad,
        })
    }

    fn triad_controls(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if ui.push_button("Reposition Triad") {
            actions.push(GuiShellAction::PreciseTriad(GuiTriadStep::Reposition));
        }
        ui.same_line();
        if ui.push_button("Reset to Origin") {
            actions.push(GuiShellAction::PreciseTriad(GuiTriadStep::Reset));
        }
        ui.same_line();
        if self.options.draw(ui) {
            self.wanted.set(false);
        }
    }

    #[cfg(test)]
    pub(super) fn is_open(&self) -> bool {
        self.dock.is_open()
    }

    #[cfg(test)]
    pub(super) fn set_values(&mut self, values: [&str; 2]) {
        self.is_shown = true;
        self.values = values.map(str::to_owned);
    }
}

/// A screen reader gets a small area beside the center, thus the center takes the clicks.
const TELL_OFFSET: f32 = 10.;

fn draw_coordinate_field(ui: &Ui, label: &str, value: &mut String) -> bool {
    let wrong = !value.trim().is_empty() && number(value).is_none();
    let color =
        wrong.then(|| ui.push_style_color(StyleColor::Text, crate::theme::error_accent(ui)));
    ui.set_next_item_width(FIELD_WIDTH);
    let field = ui.input_text(format!("##precise-{label}"), value);
    let submitted = field.enter_returns_true(true).build();
    crate::accessibility::record_input(ui, label, value, true);
    drop(color);
    ui.same_line();
    ui.plain_text(label);
    ui.same_line();
    submitted
}

/// The axes from which the typed values start.
fn draw_triad(ui: &Ui, request: &GuiFrameRequest) {
    let Some(GuiSketchTriad { center, ends }) = request.commands.sketch_triad else {
        return;
    };
    let scale = request.layout_scale();
    let place = |pixel: [i32; 2]| [0, 1].map(|axis| pixel[axis] as f32 / scale[axis]);
    let from = place(center);
    let list = ui.get_background_draw_list();
    let colors = [[0.9, 0.2, 0.2, 1.], [0.2, 0.8, 0.2, 1.]];
    for (end, color) in ends.into_iter().zip(colors) {
        list.add_line(from, place(end), color)
            .thickness(2.5)
            .build();
    }
    let [x, y] = from.map(|at| at + TELL_OFFSET);
    let bounds = [x, y, x + 1., y + 1.];
    let role = crate::GuiAccessibleRole::StaticText;
    crate::accessibility::record_widget(role, "Coordinate triad", bounds, true, false);
}
