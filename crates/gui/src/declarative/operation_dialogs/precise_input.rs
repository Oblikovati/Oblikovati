// SPDX-License-Identifier: GPL-2.0-only
//! Precise Input: exact coordinates for the next position of the active sketch tool (#4395, #4430).
use super::precise_point::{Coordinates, GuiPrecisePoint, GuiSketchTriad, GuiTriadStep, number};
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
const OPTIONS: &str = "##precise-input-options";
const FADED: f32 = 0.45;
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
    keeps_place: bool,
    fades: bool,
    is_pointed: bool,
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
            keeps_place: false,
            fades: false,
            is_pointed: false,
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
            .set_open(self.wanted.get() && !state.sketch_at_ready);
    }

    pub(crate) fn open(&self) {
        self.wanted.set(true);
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
        if !was_shown {
            self.values = Default::default();
            self.focus = true;
        }
        draw_triad(ui, request);
        let moves = !was_shown && !self.keeps_place;
        let alpha = if self.fades && !self.is_pointed {
            FADED
        } else {
            1.
        };
        let _alpha = ui.push_style_var(StyleVar::Alpha(alpha));
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        if moves {
            crate::widget_abi::place_next_window(ui, POSITION);
        }
        let mut open = true;
        Self::dockable_window(ui, WINDOW, &mut open).build(|| {
            self.is_pointed = ui.is_window_hovered();
            self.mode_controls(ui, icons);
            self.value_fields(ui, actions);
            self.triad_controls(ui, actions);
        });
        if !open {
            self.wanted.set(false);
        }
    }

    fn mode_controls(&mut self, ui: &Ui, icons: &GuiRibbonIcons) {
        let shown = REFERENCE_ROWS.iter().find(|row| row.1 == self.from_triad);
        let shown = shown.map_or("Relative", |row| row.0);
        let glyph = match self.from_triad {
            true => IconGlyph::WorkCoordinateSystem,
            false => IconGlyph::WorkPoint,
        };
        if icons.compact_button(ui, &format!("{shown} reference"), glyph) {
            ui.open_popup(REFERENCES);
        }
        if let Some(_menu) = ui.popup_menu(REFERENCES) {
            for (name, from_triad) in REFERENCE_ROWS {
                let row = ui.menu_row_config(name);
                if row.selected(from_triad == self.from_triad).build() {
                    self.from_triad = from_triad;
                }
            }
        }
        ui.same_line();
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
        let mut submitted = false;
        if std::mem::take(&mut self.focus) {
            ui.set_keyboard_focus_here();
        }
        for (label, value) in self.coordinates.labels().into_iter().zip(&mut self.values) {
            let wrong = !value.trim().is_empty() && number(value).is_none();
            let color = wrong
                .then(|| ui.push_style_color(StyleColor::Text, crate::theme::error_accent(ui)));
            ui.set_next_item_width(FIELD_WIDTH);
            let field = ui.input_text(format!("##precise-{label}"), &mut *value);
            submitted |= field.enter_returns_true(true).build();
            crate::accessibility::record_input(ui, label, value, true);
            drop(color);
            ui.same_line();
            ui.plain_text(label);
            ui.same_line();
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
        if ui.push_button("Options") {
            ui.open_popup(OPTIONS);
        }
        if let Some(_menu) = ui.popup_menu(OPTIONS) {
            ui.menu_row_config("Pin Mini-Toolbar Position")
                .build_with_ref(&mut self.keeps_place);
            ui.menu_row_config("Auto Fade")
                .build_with_ref(&mut self.fades);
            if ui.menu_row("Close") {
                self.wanted.set(false);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn set_values(&mut self, values: [&str; 2]) {
        self.is_shown = true;
        self.values = values.map(str::to_owned);
    }
}

/// A screen reader gets a small area beside the center, thus the center takes the clicks.
const TELL_OFFSET: f32 = 10.;

/// The axes from which the typed values start.
fn draw_triad(ui: &Ui, request: &GuiFrameRequest) {
    let Some(GuiSketchTriad { center, ends }) = request.commands.sketch_triad else {
        return;
    };
    let scale = request.layout_scale();
    let place = |pixel: [i32; 2]| [0, 1].map(|axis| pixel[axis] as f32 / scale[axis]);
    let list = ui.get_background_draw_list();
    let from = place(center);
    for (end, color) in ends
        .into_iter()
        .zip([[0.9, 0.2, 0.2, 1.], [0.2, 0.8, 0.2, 1.]])
    {
        list.add_line(from, place(end), color)
            .thickness(2.5)
            .build();
    }
    let [x, y] = from.map(|at| at + TELL_OFFSET);
    let role = crate::GuiAccessibleRole::StaticText;
    crate::accessibility::record_widget(
        role,
        "Coordinate triad",
        [x, y, x + 1., y + 1.],
        true,
        false,
    );
}
