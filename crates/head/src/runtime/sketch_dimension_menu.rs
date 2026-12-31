// SPDX-License-Identifier: GPL-2.0-only

//! The menus of the sketch dimensions: what the active Dimension tool measures, the switch
//! between a driving and a driven dimension, and the selection priority (#4439).

use super::{
    DesktopRuntime,
    marking_menu::OpenMenu,
    prompt_modals::constraint_dialog_kind_for_error,
    sketch_pick_cue::{NearEntities, is_point},
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{
    GuiConstraintDialogKind, GuiDimensionAction, GuiShellAction, GuiSketchSelectionPriority,
    GuiViewportMenuRow,
};
use oblikovati_workspace::DocumentFiles;

const SKETCH_DIMENSION: &str = "Sketch.Dimension";
/// The row that decides if the value editor opens for a new dimension.
const TOGGLE_EDIT: &str = "Sketch.ToggleEditDimension";
/// The command that opens the menu of the selection priority.
const PRIORITY_COMMAND: &str = "Sketch.SelectionPriority";
const PRIORITIES: [(&str, GuiSketchSelectionPriority); 3] = [
    ("Sketch Priority", GuiSketchSelectionPriority::Sketch),
    (
        "Annotation Priority",
        GuiSketchSelectionPriority::Annotation,
    ),
    (
        "Select Face and Edges",
        GuiSketchSelectionPriority::FaceAndEdges,
    ),
];

/// The rows of Dimension Display, with the names of the API.
const DISPLAYS: [(&str, &str); 5] = [
    ("Value", "value"),
    ("Name", "name"),
    ("Expression", "expression"),
    ("Tolerance", "tolerance"),
    ("Precise Value", "preciseValue"),
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn dimension_action(&mut self, action: &GuiDimensionAction) -> Result<(), String> {
        match action {
            GuiDimensionAction::SetMeasure(measure) => self.set_dimension_measure(measure),
            GuiDimensionAction::ToggleSelectedDriven => self.toggle_driven_dimensions(),
            GuiDimensionAction::OpenProperties => self.open_dimension_properties(),
            GuiDimensionAction::ApplyProperties(change) => self.change_dimension(change),
            GuiDimensionAction::SetDisplay(display) => self.set_dimension_display(display),
            _ => {
                self.apply_dimension_ui_action(action);
                Ok(())
            }
        }
    }

    fn apply_dimension_ui_action(&mut self, action: &GuiDimensionAction) {
        match action {
            GuiDimensionAction::Start => self.start_sketch_relation(SKETCH_DIMENSION),
            GuiDimensionAction::SetSelectionPriority(priority) => {
                self.frame.marks.priority = *priority;
            }
            GuiDimensionAction::CloseProperties => self.close_dimension_properties(),
            GuiDimensionAction::DismissRefusal => self.forget_dimension_refusal(),
            _ => {}
        }
    }

    /// The tool has no entity yet and the click is on a dimension line away from each curve: the
    /// window opens the value of that dimension, as for a click on its text.
    pub(super) fn click_is_for_dimension_line(&mut self, position: [i32; 2]) -> bool {
        if !self.dimension_tool_is_active() || !self.sketch_picks("").is_empty() {
            return false;
        }
        if self.dimensions_with_line_at(position).is_empty() {
            return false;
        }
        let place = self.sketch_position(position);
        place
            .is_ok_and(|(point, radius)| self.workspace.sketch_entity_near(point, radius).is_none())
    }

    /// The dimensions of the open sketch that have their line or their leader at `position`.
    pub(super) fn dimensions_with_line_at(&self, position: [i32; 2]) -> Vec<u64> {
        let lines = self.dimension_lines().into_iter();
        let near = lines.filter(|(_, line)| is_near(*line, position));
        let mut found: Vec<u64> = near.map(|(dimension, _)| dimension).collect();
        // A curved line has many parts, and two of them meet at one pixel.
        found.dedup();
        found
    }

    /// The dimension with a leader at `position`. A dimension with extension lines has no leader.
    pub(super) fn leader_at(&self, position: [i32; 2]) -> Option<u64> {
        let lines = self.leader_lines().into_iter();
        let mut near = lines.filter(|(_, line)| is_near(*line, position));
        near.next().map(|(dimension, _)| dimension)
    }

    pub(super) fn dimension_tool_is_active(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(SKETCH_DIMENSION)
    }

    /// Open the menu of the measures; false when the tool has nothing to choose now.
    pub(super) fn open_measure_menu(&mut self, position: [i32; 2]) -> bool {
        if self.workspace.dimension_measures().is_empty() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::Measure, None);
        true
    }

    pub(super) fn measure_rows(&self) -> Vec<GuiViewportMenuRow> {
        let measures = self.workspace.dimension_measures().into_iter();
        let row = |(measure, chosen): (&str, bool)| {
            checked_row(
                measure,
                chosen,
                GuiDimensionAction::SetMeasure(measure.into()),
            )
        };
        measures.map(row).chain(self.edit_dimension_row()).collect()
    }

    fn edit_dimension_row(&self) -> Option<GuiViewportMenuRow> {
        let settings = self.active_sketch_settings()?;
        let toggle = GuiShellAction::Command(TOGGLE_EDIT);
        Some(GuiViewportMenuRow {
            checked: settings.edit_dimensions_when_created,
            ..GuiViewportMenuRow::new("Edit Dimension", toggle)
        })
    }

    /// The menu row changes the document setting that Sketch Options also shows. The tool keeps its
    /// picks.
    pub(super) fn try_toggle_dimension_edit(&mut self, command: &str) -> Result<bool, String> {
        if command != TOGGLE_EDIT {
            return Ok(false);
        }
        let settings = self.active_sketch_settings();
        let mut settings = settings.ok_or("Edit Dimension: expected an active document")?;
        settings.edit_dimensions_when_created = !settings.edit_dimensions_when_created;
        self.store_sketch_settings(settings)?;
        self.show_sketch_tool_panel();
        Ok(true)
    }

    fn set_dimension_measure(&mut self, measure: &str) -> Result<(), String> {
        let value = PanelValue::Choice(measure.to_owned());
        let step = self.workspace.edit_active_tool_field("measure", value);
        if !step.error.is_empty() {
            return Err(step.error);
        }
        self.frame.scene_dirty = true;
        self.show_sketch_tool_panel();
        Ok(())
    }

    /// The row for the selected dimensions; `None` when no dimension is selected.
    pub(super) fn driven_row(&self) -> Option<GuiViewportMenuRow> {
        let selected = self.workspace.selected_sketch_dimensions();
        let driven = selected.iter().all(|(_, driven)| *driven);
        let action = GuiDimensionAction::ToggleSelectedDriven;
        (!selected.is_empty()).then(|| checked_row("Driven Dimension", driven, action))
    }

    /// The row for one selected dimension that opens the window with its values.
    pub(super) fn properties_row(&self) -> Option<GuiViewportMenuRow> {
        let is_one = self.workspace.selected_sketch_dimensions().len() == 1;
        let action = GuiDimensionAction::OpenProperties;
        is_one.then(|| checked_row("Dimension Properties", false, action))
    }

    /// What the texts of all dimensions show; the document has this setting.
    pub(super) fn display_group(&self) -> Option<GuiViewportMenuRow> {
        let current = self.dimension_display().ok()?;
        let rows = DISPLAYS.map(|(label, display)| {
            let action = GuiDimensionAction::SetDisplay(display);
            checked_row(label, display == current, action)
        });
        let rows = rows.to_vec();
        Some(GuiViewportMenuRow::group("Dimension Display", rows))
    }

    fn toggle_driven_dimensions(&mut self) -> Result<(), String> {
        let driven = self.workspace.toggle_driven_dimensions().map_err(|cause| {
            let reason = cause.to_string();
            let kind = constraint_dialog_kind_for_error(&reason);
            if kind == Some(GuiConstraintDialogKind::OverConstrained) {
                self.open_constraint_dialog(GuiConstraintDialogKind::DimensionStaysDriven);
            }
            reason
        })?;
        self.sync_display_from_workspace()?;
        let state = if driven { "driven" } else { "driving" };
        self.status_message = format!("The selected dimension is {state}");
        Ok(())
    }

    /// Open the menu of the selection priority at the cursor; false for each other command.
    pub(super) fn try_open_priority_menu(&mut self, command: &str) -> Result<bool, String> {
        if command != PRIORITY_COMMAND {
            return Ok(false);
        }
        if !self.marks_take_the_mouse() {
            return Err(format!(
                "{PRIORITY_COMMAND}: expected an open sketch without an active tool"
            ));
        }
        self.frame.viewport_menu.show(OpenMenu::Priority, None);
        Ok(true)
    }

    pub(super) fn priority_rows(&self) -> Vec<GuiViewportMenuRow> {
        let current = self.frame.marks.priority;
        let row = |(label, priority)| {
            let action = GuiDimensionAction::SetSelectionPriority(priority);
            checked_row(label, priority == current, action)
        };
        PRIORITIES.map(row).to_vec()
    }

    /// The entity that a click selects from the entities `near` it.
    pub(super) fn first_by_priority(&self, near: &NearEntities) -> Option<u64> {
        let curves_first = self.frame.marks.priority == GuiSketchSelectionPriority::FaceAndEdges;
        let mut curves = near.iter().filter(|(_, kind)| !is_point(kind));
        let curve = curves_first.then(|| curves.next()).flatten();
        curve.or(near.first()).map(|(entity, _)| *entity)
    }

    /// True when an entity at `position` gets the click in place of a dimension label there.
    pub(super) fn entity_has_priority(&mut self, position: [i32; 2]) -> bool {
        if self.frame.marks.priority == GuiSketchSelectionPriority::Annotation
            || !self.marks_take_the_mouse()
            || !self.marks_at(position).iter().any(|mark| mark.dimension)
        {
            return false;
        }
        let place = self.sketch_position(position);
        place
            .is_ok_and(|(point, radius)| self.workspace.sketch_entity_near(point, radius).is_some())
    }
}

/// The window opens the value editor for a click at most this far from a dimension line.
const LINE_RADIUS_PIXELS: f64 = 5.0;

pub(super) fn is_near(line: [[i32; 2]; 2], position: [i32; 2]) -> bool {
    let [from, to, at] = [line[0], line[1], position].map(|pixel| pixel.map(f64::from));
    let along = [to[0] - from[0], to[1] - from[1]];
    let beside = [at[0] - from[0], at[1] - from[1]];
    let squared = along[0].mul_add(along[0], along[1] * along[1]);
    let reach = beside[0].mul_add(along[0], beside[1] * along[1]);
    let part = if squared > 0.0 {
        (reach / squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let away = [beside[0] - part * along[0], beside[1] - part * along[1]];
    away[0].hypot(away[1]) <= LINE_RADIUS_PIXELS
}

fn checked_row(label: &str, checked: bool, action: GuiDimensionAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        checked,
        ..GuiViewportMenuRow::new(label, GuiShellAction::Dimension(action))
    }
}
