// SPDX-License-Identifier: GPL-2.0-only
//! UI controls, validation modal, and boundary context menu for 2D Sketch Rectangular Pattern.
use super::types::GuiSketchPatternPickMode;
use super::validation::{parse_count, spacing_is_valid};
use super::{InvalidField, PatternToolStage, RectangularPatternDialog};
use crate::declarative::view_models::sketch::GuiSketchPatternBoundaryInclusion as SketchPatternBoundaryInclusion;
use crate::{GuiCommandState, GuiInspectAction, GuiShellAction};
use imgui::{Key, StyleColor, Ui};

const RED_TEXT: [f32; 4] = [0.95, 0.22, 0.22, 1.0];
const RANGE_WARNING_TEXT: &str = "The expression evaluates out of the expected range";
pub(crate) const RANGE_WARNING_TITLE: &str = "Rectangular Pattern Warning";

pub(crate) fn ribbon_button(
    ui: &Ui,
    state: &GuiCommandState,
    dialog: &mut RectangularPatternDialog,
    icons: &crate::icons::GuiRibbonIcons,
) -> bool {
    let disabled = ui.begin_disabled(
        !state.sketch_pattern_available || !state.sketch_at_ready || state.transaction_open,
    );
    let clicked = icons.button(
        ui,
        "Rectangular",
        crate::icons::IconGlyph::RectangularPattern,
        icons.appearance.cell(0).1,
    );
    if clicked {
        dialog.open(state);
    }
    drop(disabled);
    clicked
}

impl RectangularPatternDialog {
    pub(super) fn draw_contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_status_prompt(ui);
        self.draw_geometry_row(ui);
        ui.separator();
        self.draw_direction_column(ui, 0);
        ui.separator();
        self.draw_direction_column(ui, 1);
        ui.separator();
        self.draw_expandable_options(ui);
        ui.separator();
        self.update_preview(state, actions);
        self.draw_footer_buttons(ui, state, actions);
        self.draw_range_warning_modal(ui);
        self.draw_boundary_context_menu(ui, actions);
        if ui.is_key_pressed_no_repeat(Key::F8) {
            self.close(actions);
            actions.push(GuiShellAction::Inspect(
                GuiInspectAction::SetConstraintsShown(true),
            ));
        }
    }

    fn draw_status_prompt(&self, ui: &Ui) {
        let prompt = match self.stage {
            PatternToolStage::Geometry => {
                if self.edit.is_some() {
                    "Edit the saved pattern"
                } else {
                    "Select seed geometry in the sketch"
                }
            }
            PatternToolStage::Direction1 => "Select Direction 1 reference",
            PatternToolStage::Direction2 => "Select Direction 2 reference",
            PatternToolStage::Boundary => "Select an area to fill with the pattern",
            PatternToolStage::OccurrenceBasePoint => "Select occurrence base point on seed",
            PatternToolStage::Suppress => "Select occurrences to suppress or restore",
        };
        ui.text(prompt);
    }

    fn draw_geometry_row(&mut self, ui: &Ui) {
        let label = if self.seed.is_empty() {
            "Geometry".to_owned()
        } else {
            format!("Geometry ({})", self.seed.len())
        };
        if ui.button(&label) {
            self.stage = PatternToolStage::Geometry;
        }
    }

    fn draw_direction_column(&mut self, ui: &Ui, axis: usize) {
        let num = axis + 1;
        let enabled = self.dir_enabled[axis];
        let dir_label = if enabled {
            format!("Direction {num} (Set)")
        } else {
            format!("Direction {num}")
        };
        if ui.button(&dir_label) {
            self.stage = if axis == 0 {
                PatternToolStage::Direction1
            } else {
                PatternToolStage::Direction2
            };
        }
        ui.same_line();
        let _dis = ui.begin_disabled(!enabled);
        ui.checkbox(format!("Reverse Direction {num}"), &mut self.reverse[axis]);
        ui.same_line();
        ui.checkbox(format!("Symmetric##dir-{num}"), &mut self.symmetric[axis]);

        ui.text(format!("Direction {num} count"));
        let count_valid = !enabled || parse_count(&self.count_text[axis]).is_some();
        let _count_color = (!count_valid).then(|| ui.push_style_color(StyleColor::Text, RED_TEXT));
        if self.focus_field == Some(InvalidField::Count(axis)) {
            ui.set_keyboard_focus_here();
            self.focus_field = None;
        }
        ui.input_text(format!("##pattern-count-{num}"), &mut self.count_text[axis])
            .auto_select_all(true)
            .build();
        drop(_count_color);

        ui.text(format!("Direction {num} spacing"));
        let spacing_valid = !enabled || spacing_is_valid(&self.spacing[axis]);
        let _spacing_color =
            (!spacing_valid).then(|| ui.push_style_color(StyleColor::Text, RED_TEXT));
        if self.focus_field == Some(InvalidField::Spacing(axis)) {
            ui.set_keyboard_focus_here();
            self.focus_field = None;
        }
        ui.input_text(format!("##pattern-spacing-{num}"), &mut self.spacing[axis])
            .auto_select_all(true)
            .build();
        drop(_spacing_color);
        drop(_dis);
    }

    fn draw_expandable_options(&mut self, ui: &Ui) {
        let toggle_label = if self.options_expanded {
            "Options <<##pattern-options"
        } else {
            "Options >>##pattern-options"
        };
        if ui.button(toggle_label) {
            self.options_expanded = !self.options_expanded;
        }
        if !self.options_expanded {
            return;
        }
        ui.checkbox("Associative", &mut self.associative);
        ui.same_line();
        ui.checkbox("Fitted", &mut self.fitted);

        let suppress_label = if self.stage == PatternToolStage::Suppress {
            "Suppress (Active)##pattern-suppress"
        } else {
            "Suppress"
        };
        if ui.button(suppress_label) {
            self.stage = if self.stage == PatternToolStage::Suppress {
                PatternToolStage::Geometry
            } else {
                PatternToolStage::Suppress
            };
        }
        ui.same_line();
        let boundary_label = if self.boundary.regions.is_empty() {
            "Boundary".to_owned()
        } else {
            format!("Boundary ({})", self.boundary.regions.len())
        };
        if ui.button(&boundary_label) {
            self.stage = PatternToolStage::Boundary;
        }

        let has_boundary = !self.boundary.regions.is_empty();
        let _bdis = ui.begin_disabled(!has_boundary);
        if ui.radio_button_bool(
            "Include Geometry",
            self.boundary.inclusion == SketchPatternBoundaryInclusion::Geometry,
        ) {
            self.boundary.inclusion = SketchPatternBoundaryInclusion::Geometry;
        }
        ui.same_line();
        if ui.radio_button_bool(
            "Include Centroids",
            self.boundary.inclusion == SketchPatternBoundaryInclusion::Centroids,
        ) {
            self.boundary.inclusion = SketchPatternBoundaryInclusion::Centroids;
        }
        if ui.radio_button_bool(
            "Include using occurrence base points",
            self.boundary.inclusion == SketchPatternBoundaryInclusion::OccurrenceBasePoints,
        ) {
            self.boundary.inclusion = SketchPatternBoundaryInclusion::OccurrenceBasePoints;
            if self.boundary.base_point.is_none() {
                self.stage = PatternToolStage::OccurrenceBasePoint;
            }
        }
        if self.boundary.inclusion == SketchPatternBoundaryInclusion::OccurrenceBasePoints {
            let bp_label = if self.boundary.base_point.is_some() {
                "Occurrence Base Point (Set)"
            } else {
                "Occurrence Base Point"
            };
            if ui.button(bp_label) {
                self.stage = PatternToolStage::OccurrenceBasePoint;
            }
        }
        drop(_bdis);
    }

    fn draw_footer_buttons(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ok_ready = self.can_click_ok();
        let disabled = ui.begin_disabled(!ok_ready || self.pending.is_some());
        if ui.button("OK") {
            if let Some(invalid) = self.first_invalid_field() {
                self.range_warning_open = true;
                self.last_invalid_field = Some(invalid);
            } else if let Some(request) = self.request(state) {
                self.pending = Some(state.sketch_pattern_created);
                actions.push(match &self.edit {
                    Some(row) => GuiShellAction::EditSketchPattern {
                        pattern: row.pattern.id,
                        request,
                    },
                    None => GuiShellAction::CreateSketchPattern(request),
                });
            }
        }
        drop(disabled);
        ui.same_line();
        if ui.button("Cancel")
            || (ui.is_window_focused()
                && !self.range_warning_open
                && ui.is_key_pressed_no_repeat(Key::Escape))
        {
            self.close(actions);
        }
    }

    fn draw_range_warning_modal(&mut self, ui: &Ui) {
        if !self.range_warning_open {
            return;
        }
        let mut open = true;
        ui.window(RANGE_WARNING_TITLE)
            .opened(&mut open)
            .always_auto_resize(true)
            .build(|| {
                ui.text(RANGE_WARNING_TEXT);
                if ui.button("OK##pattern-warning-ok")
                    || ui.is_key_pressed_no_repeat(Key::Enter)
                    || ui.is_key_pressed_no_repeat(Key::Escape)
                {
                    self.range_warning_open = false;
                    self.focus_field = self.last_invalid_field;
                }
            });
        if !open {
            self.range_warning_open = false;
            self.focus_field = self.last_invalid_field;
        }
    }

    fn draw_boundary_context_menu(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let Some(pos) = self.boundary_context_pos else {
            return;
        };
        let mut close_menu = false;
        ui.window("##pattern-boundary-ctx")
            .title_bar(false)
            .always_auto_resize(true)
            .position(pos, imgui::Condition::Appearing)
            .build(|| {
                if ui.menu_item("Cancel") {
                    self.close(actions);
                    close_menu = true;
                }
                if ui
                    .menu_item_config("OK")
                    .enabled(self.can_click_ok())
                    .build()
                {
                    close_menu = true;
                }
                if ui.menu_item("Home View") {
                    actions.push(GuiShellAction::Home);
                    close_menu = true;
                }
                if ui.menu_item("Continue") {
                    close_menu = true;
                }
                if ui.menu_item("Previous View") || ui.menu_item("How To") {
                    close_menu = true;
                }
            });
        if close_menu {
            self.boundary_context_pos = None;
        }
    }

    pub(super) fn pick_mode(&self) -> Option<GuiSketchPatternPickMode> {
        self.document?;
        Some(match self.stage {
            PatternToolStage::Geometry => GuiSketchPatternPickMode::Geometry,
            PatternToolStage::Direction1 => GuiSketchPatternPickMode::Direction1,
            PatternToolStage::Direction2 => GuiSketchPatternPickMode::Direction2,
            PatternToolStage::Boundary => GuiSketchPatternPickMode::Boundary,
            PatternToolStage::OccurrenceBasePoint => {
                GuiSketchPatternPickMode::OccurrenceBasePoint {
                    seed: self.seed.clone(),
                }
            }
            PatternToolStage::Suppress => GuiSketchPatternPickMode::Suppress {
                seed: self.seed.clone(),
                offsets: self.current_suppress_offsets(),
            },
        })
    }
}
