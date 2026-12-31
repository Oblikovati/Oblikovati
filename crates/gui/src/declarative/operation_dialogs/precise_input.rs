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
use oblikovati_command_core::SketchApplicationOptions;
use std::cell::Cell;

const WINDOW: &str = "Precise Input";
const POSITION: [f32; 2] = [480., 200.];
/// The space between the window and the panel of the tool.
const GAP: f32 = 8.;
/// The lowest part of the display belongs to the status bar.
const STATUS_BAND: f32 = 48.;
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
    /// The mode of the pointer in the HUD Settings, when the window last took its start mode.
    hud_is_cartesian: bool,
    from_triad: bool,
    /// The step of the tool in the last frame.
    triad_step: Option<u64>,
    values: [String; 2],
    /// The text of the last position that the user entered.
    given: [String; 2],
    /// The typed position that the view shows, before the user accepts it.
    previewed: Option<GuiPrecisePoint>,
    /// The tool took this position as its last one.
    is_last: bool,
    /// The first field takes the keys in the next frame.
    focus: bool,
    is_shown: bool,
    options: ToolbarOptions,
    /// The height of the row with the modes, which stays free when Auto Fade hides the row.
    mode_height: f32,
    surroundings: Surroundings,
    /// The tool has its base point.
    has_base: bool,
}

/// What the place of the window depends on.
#[derive(Default)]
struct Surroundings {
    /// The left, top, right, and bottom of the panel of the tool.
    tool_panel: Option<[f32; 4]>,
    /// The size of the display when the window was last put inside it.
    fitted_to: Option<[f32; 2]>,
}

impl Default for PreciseInputUi {
    fn default() -> Self {
        Self {
            dock: DockableState::default(),
            wanted: Cell::new(false),
            coordinates: Coordinates::default(),
            hud_is_cartesian: true,
            from_triad: true,
            triad_step: None,
            values: Default::default(),
            given: Default::default(),
            previewed: None,
            is_last: false,
            focus: false,
            is_shown: false,
            options: ToolbarOptions::default(),
            mode_height: 0.,
            surroundings: Surroundings::default(),
            has_base: false,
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

    /// Learn where the panel of the tool is. It can open after this window, thus the window then
    /// takes its place again.
    pub(crate) fn keep_beside(&mut self, ui: &Ui, panel: Option<[[f32; 2]; 2]>) {
        let panel = panel.map(|[[left, top], [right, bottom]]| [left, top, right, bottom]);
        let is_new = self.surroundings.tool_panel.is_none() && panel.is_some();
        self.surroundings.tool_panel = panel;
        if is_new && self.is_shown {
            self.take_place(ui);
        }
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        request: &GuiFrameRequest,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.follow_hud_settings(request.commands.sketch_options.as_ref());
        let was_shown = std::mem::replace(&mut self.is_shown, self.dock.is_open());
        if !self.is_shown {
            self.preview(None, actions);
            return;
        }
        self.follow_tool_step(request.commands.sketch_triad);
        draw_triad(ui, request);
        self.draw_window(ui, was_shown, icons, actions);
    }

    /// A new pointer mode in the HUD Settings is the start mode of this window. The user can then
    /// choose each mode here, and the choice stays.
    fn follow_hud_settings(&mut self, options: Option<&SketchApplicationOptions>) {
        let Some(options) = options.filter(|it| it.pointer_input) else {
            return;
        };
        let is_cartesian = options.pointer_input_cartesian;
        if std::mem::replace(&mut self.hud_is_cartesian, is_cartesian) != is_cartesian {
            self.coordinates = match is_cartesian {
                true => Coordinates::Both,
                false => Coordinates::DistanceAndAngle,
            };
            self.values = Default::default();
        }
    }

    /// The next position is a distance from the last one, thus a step of the tool ends Absolute
    /// (copy-14).
    fn follow_tool_step(&mut self, triad: Option<GuiSketchTriad>) {
        let step = triad.map(|triad| triad.step);
        let last = std::mem::replace(&mut self.triad_step, step);
        if last.is_some() && step.is_some() && last != step {
            self.from_triad = true;
        }
        self.has_base = triad.is_some_and(|triad| triad.has_base);
        self.show_last_position(triad.is_some_and(|triad| triad.is_last));
    }

    /// A tool that needs no more positions leaves the last one in the fields, and the next use of
    /// the tool starts with empty fields (rotate-22).
    fn show_last_position(&mut self, is_last: bool) {
        if std::mem::replace(&mut self.is_last, is_last) == is_last {
            return;
        }
        let given = std::mem::take(&mut self.given);
        self.values = if is_last { given } else { Default::default() };
        // A field with the keys would show its own text, and the keys now go to the tool.
        self.focus = !is_last;
    }

    fn draw_window(
        &mut self,
        ui: &Ui,
        was_shown: bool,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _alpha = ui.push_style_var(StyleVar::Alpha(self.options.alpha()));
        self.fit_new_display(ui);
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

    /// The user can put a part of this small window below the display, thus only a new size of the
    /// display brings it back (stretch-50, stretch-51).
    fn fit_new_display(&mut self, ui: &Ui) {
        let display = ui.io().display_size;
        if self.surroundings.fitted_to.replace(display) != Some(display) {
            Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        }
    }

    fn draw_window_body(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        // With Auto Fade only the values stay, at the same place (move-22, #4429).
        let is_reduced = self.options.follow_pointer(ui);
        if is_reduced {
            ui.dummy([0., self.mode_height]);
        } else {
            self.mode_controls(ui, icons, actions);
        }
        self.value_fields(ui, actions);
        if !is_reduced {
            self.triad_controls(ui, actions);
        }
    }

    /// The triad of a new use is at the place of the tool and not at the origin, thus the window
    /// does not start with the Absolute of an earlier use (copy-14).
    fn start(&mut self, ui: &Ui) {
        self.from_triad = true;
        self.values = Default::default();
        self.focus = true;
        self.options.show_all(ui);
        self.take_place(ui);
    }

    fn take_place(&self, ui: &Ui) {
        if !self.options.keeps_place {
            let place = place_beside(self.surroundings.tool_panel, ui.io().display_size);
            crate::widget_abi::place_next_window(ui, place);
        }
    }

    fn mode_controls(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.group(|| {
            self.draw_reference_menu(ui, icons, actions);
            ui.same_line();
            self.draw_coordinate_mode(ui);
            ui.same_line();
            // In the top row, a small drag of the window already frees the place of the button
            // (stretch-49).
            if self.options.draw(ui) {
                self.wanted.set(false);
            }
        });
        self.mode_height = ui.item_rect_size()[1];
    }

    fn draw_reference_menu(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (shown, glyph) = if self.from_triad {
            ("Relative", IconGlyph::WorkCoordinateSystem)
        } else {
            ("Absolute", IconGlyph::WorkPoint)
        };
        if icons.compact_button(ui, &format!("{shown} reference"), glyph) {
            ui.open_popup(REFERENCES);
        }
        self.draw_reference_popup(ui, actions);
    }

    fn draw_reference_popup(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = ui.popup_menu(REFERENCES) else {
            return;
        };
        for (name, from_triad) in REFERENCE_ROWS {
            if ui
                .menu_row_config(name)
                .selected(from_triad == self.from_triad)
                .build()
            {
                self.choose_reference(from_triad, actions);
            }
        }
    }

    /// Absolute positions start at the origin of the sketch, and the triad shows this place.
    fn choose_reference(&mut self, from_triad: bool, actions: &mut Vec<GuiShellAction>) {
        self.from_triad = from_triad;
        if !from_triad {
            actions.push(GuiShellAction::PreciseTriad(GuiTriadStep::Reset));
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
            self.given = std::mem::take(&mut self.values);
        }
        self.focus = clicked || submitted;
        self.preview(self.point(), actions);
    }

    /// The view shows what the tool makes at the typed position (stretch-33).
    fn preview(&mut self, point: Option<GuiPrecisePoint>, actions: &mut Vec<GuiShellAction>) {
        // A tool that has its last position shows its own value.
        let point = point.filter(|_| !self.is_last);
        if std::mem::replace(&mut self.previewed, point) != point {
            actions.push(GuiShellAction::PreviewPrecisePoint(point));
        }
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
            self.reset_values();
            actions.push(GuiShellAction::PreciseTriad(GuiTriadStep::Reset));
        }
    }

    /// The end point is then at the triad (stretch-22). Without a base point, no position is given
    /// yet, and the fields are empty (move-14, copy-17).
    fn reset_values(&mut self) {
        let start = if self.has_base { "0" } else { "" };
        self.values = [start; 2].map(str::to_owned);
        self.focus = true;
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

/// The usual place, or a free place at a panel that would cover the window. Below the panel the
/// window takes no more of the drawing; when it does not fit there, it goes to a side.
fn place_beside(panel: Option<[f32; 4]>, [width, height]: [f32; 2]) -> [f32; 2] {
    let Some([left, _, right, bottom]) = panel.filter(covers_window) else {
        return POSITION;
    };
    if bottom + GAP + SIZE[1] <= height - STATUS_BAND {
        return [left, bottom + GAP];
    }
    let after = right + GAP;
    if after + SIZE[0] <= width {
        return [after, POSITION[1]];
    }
    [(left - GAP - SIZE[0]).max(0.), POSITION[1]]
}

fn covers_window([left, top, right, bottom]: &[f32; 4]) -> bool {
    let [x, y] = POSITION;
    *left < x + SIZE[0] && *right > x && *top < y + SIZE[1] && *bottom > y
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
    let Some(GuiSketchTriad { center, ends, .. }) = request.commands.sketch_triad else {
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

#[cfg(test)]
#[path = "precise_input_tests.rs"]
mod tests;
