// SPDX-License-Identifier: GPL-2.0-only

//! The menu of the right mouse button in the open sketch, and the Sketch Options panel (#4308).

use super::{
    DesktopRuntime,
    document_settings::unchanged_actions,
    marking_menu::OpenMenu,
    shell_actions::{
        sketch_doctor::SKETCH_DOCTOR,
        sketch_spline_menu::{SPLINE_INSERT, region_properties_row},
    },
    sketch_polygon::POLYGON,
    spline_notice::draws_spline,
};
use oblikovati_api::types::{SKETCH_ENVIRONMENT, SketchSettings};
use oblikovati_api::wire::{
    AllConstraintGlyphsVisibilityArgs, ConstraintGlyphVisibilityArgs,
    METHOD_DOCUMENT_SET_SKETCH_SETTINGS, METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
    METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY, SetSketchSettingsArgs,
};
use oblikovati_command_core::{PropertyPanelSpec, SketchApplicationOptions};
use oblikovati_gui::{
    DocumentSketchOptions, GuiLineChoice, GuiMarkingSector, GuiShellAction, GuiViewportMenuRow,
    ShellPanelKind, fill_sketch_options, read_sketch_options,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the menu for the mark, the entity, or the free position under the cursor.
    pub(super) fn open_sketch_menu(&mut self, position: [i32; 2]) {
        if self.open_active_tool_menu(position) || !self.marks_take_the_mouse() {
            return;
        }
        let entity_first = self.entity_has_priority(position);
        // Marks can share one place. The menu is for the one that the user already selected (#4430).
        let selected = self.workspace.selected_sketch_constraints();
        let mark = self
            .marks_at(position)
            .into_iter()
            .filter(|mark| !(entity_first && mark.dimension))
            .min_by_key(|mark| !selected.contains(&mark.constraint));
        if mark.is_none() && !entity_first && self.pixel_is_over_ui(position) {
            return;
        }
        self.select_sketch_menu_target(position, mark);
    }

    /// Open the menu of the command that has the mouse; false when none has a menu.
    fn open_active_tool_menu(&mut self, position: [i32; 2]) -> bool {
        self.open_measure_menu(position)
            || self.open_line_menu(position)
            || self.open_pattern_menu(position)
            || self.open_offset_menu(position)
            || self.open_close_loop_menu(position)
            || self.open_transform_menu(position)
            || self.open_trim_menu(position)
            || self.open_snap_menu(position)
            || self.open_spline_insert_menu(position)
            || self.open_projection_menu(position)
            || self.open_relation_menu(position)
            || self.open_sketch_frame_menu(position)
    }

    fn select_sketch_menu_target(
        &mut self,
        position: [i32; 2],
        mark: Option<oblikovati_gui::GuiSketchMark>,
    ) {
        self.note_cursor(position);
        match mark {
            Some(mark) => self.select_mark_for_menu(mark.constraint),
            // A view that is parallel to the sketch has no position, but the menu can open.
            None => {
                if let Ok(place) = self.sketch_position(position) {
                    self.select_place_for_menu(position, place);
                }
            }
        }
        let relation = self.relation_of_menu(mark);
        let menu = OpenMenu::Environment(SKETCH_ENVIRONMENT);
        self.frame.viewport_menu.show(menu, relation);
    }

    /// The items at a right click. On a free place a dimension takes it with its lines, as for a
    /// left click (#4430).
    fn select_place_for_menu(&mut self, position: [i32; 2], (point, radius): ([f64; 2], f64)) {
        let is_free = self.workspace.sketch_entity_near(point, radius).is_none();
        let line = self.dimensions_with_line_at(position).first().copied();
        if let Some(dimension) = line.filter(|_| is_free) {
            self.select_mark_for_menu(dimension);
            return self.note_sketch_pick(position, &[]);
        }
        self.workspace.select_sketch_entity_for_menu(point, radius);
        self.note_menu_pick(position, point, radius);
    }

    fn relation_of_menu(&self, mark: Option<oblikovati_gui::GuiSketchMark>) -> Option<u64> {
        match mark {
            Some(mark) => (!mark.dimension).then_some(mark.constraint),
            None => self.only_selected_relation(),
        }
    }

    /// On a free place the menu is for the relation that is already selected. The user can select a
    /// relation whose mark is hidden in the list of the candidates (#4430).
    fn only_selected_relation(&self) -> Option<u64> {
        let selected = self.workspace.selected_sketch_constraints();
        let [only] = selected[..] else {
            return None;
        };
        self.is_open_sketch_relation(only).then_some(only)
    }

    fn select_mark_for_menu(&mut self, constraint: u64) {
        let selected = self.workspace.selected_sketch_constraints();
        if !selected.contains(&constraint) {
            self.workspace.select_sketch_constraint(constraint, false);
        }
    }

    /// Close the menu; false when it is not visible.
    pub(super) fn close_viewport_menu(&mut self) -> bool {
        self.frame.viewport_menu.take_open().is_some() && self.frame.popup_open
    }

    /// Escape while the menu of Trim, Extend, Split, or Insert Point is open cancels both the menu
    /// and the tool.
    pub(super) fn cancel_menu_and_tool(&mut self) -> bool {
        if !self.frame.viewport_menu.ends_its_tool() {
            return false;
        }
        self.frame.viewport_menu.close();
        self.frame.sketch_pick = None;
        self.escape_active_interaction();
        true
    }

    pub(super) fn trim_tool_is_active(&self) -> bool {
        matches!(
            self.active_sketch_tool().as_deref(),
            Some("Sketch.Trim" | "Sketch.Extend" | "Sketch.Split")
        )
    }

    fn open_trim_menu(&mut self, position: [i32; 2]) -> bool {
        if !self.trim_tool_is_active() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::Trim, None);
        true
    }

    pub(super) fn spline_insert_is_active(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(SPLINE_INSERT)
    }

    fn open_spline_insert_menu(&mut self, position: [i32; 2]) -> bool {
        if !self.spline_insert_is_active() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::SplineInsert, None);
        true
    }

    /// The active command places geometry with snaps, and its menu controls them.
    pub(super) fn has_snap_menu(&self) -> bool {
        let tool = self.active_sketch_tool();
        tool.is_some_and(|tool| {
            draws_spline(&tool) || matches!(tool.as_str(), "Sketch.PlaceBlock" | POLYGON)
        })
    }

    fn open_snap_menu(&mut self, position: [i32; 2]) -> bool {
        if !self.has_snap_menu() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::SnapControls, None);
        true
    }

    pub(super) fn snap_control_rows(&self) -> Vec<GuiViewportMenuRow> {
        let autoproject = !self.frame.sketch_input.autoproject_disabled;
        let has_restart = self.polygon_is_active() && !self.sketch_picks("points").is_empty();
        let restart = GuiShellAction::Line(GuiLineChoice::Restart);
        let restart = has_restart.then(|| row("Restart", restart));
        let snaps = [
            row("Point Snaps", GuiShellAction::Command("Sketch.Options")),
            GuiViewportMenuRow {
                checked: autoproject,
                ..row(
                    "Autoproject",
                    GuiShellAction::Command("Sketch.ToggleAutoProject"),
                )
            },
            row("Cancel (ESC)", GuiShellAction::Command("Tool.Cancel")),
        ];
        restart.into_iter().chain(snaps).collect()
    }

    pub(super) fn trim_rows(&self) -> Vec<GuiViewportMenuRow> {
        let active = self.active_sketch_tool();
        let active = active.as_deref();
        let mut rows: Vec<_> = [
            ("Extend", "Sketch.Extend"),
            ("Trim", "Sketch.Trim"),
            ("Split", "Sketch.Split"),
        ]
        .into_iter()
        .map(|(label, cmd)| GuiViewportMenuRow {
            checked: active == Some(cmd),
            ..row(label, GuiShellAction::Command(cmd))
        })
        .collect();
        rows.push(row("Cancel", GuiShellAction::Command("Tool.Cancel")));
        rows
    }

    pub(super) fn sketch_menu_rows(&self) -> Vec<GuiViewportMenuRow> {
        let mut rows: Vec<_> = self.repeat_row().into_iter().collect();
        rows.extend(self.select_other_group());
        rows.extend(self.item_or_region_rows());
        rows.extend(self.driven_row());
        rows.extend(self.properties_row());
        rows.extend(self.display_group());
        self.append_sketch_visibility_rows(&mut rows);
        rows.push(snap_row(self.workspace.sketch_options()));
        let panel = ShellPanelKind::SketchOptions.command_id();
        rows.push(row("Sketch Options...", GuiShellAction::Command(panel)));
        let panel = ShellPanelKind::ConstraintSettings.command_id();
        rows.push(row(
            "Constraint Settings...",
            GuiShellAction::Command(panel),
        ));
        rows.push(row("Finish 2D Sketch", GuiShellAction::FinishSketch));
        rows
    }

    /// The menu of a spline has the row of Region Properties in its own group.
    fn item_or_region_rows(&self) -> Vec<GuiViewportMenuRow> {
        let item = self.sketch_item_rows();
        let measure = item.is_empty().then(region_properties_row);
        item.into_iter().chain(measure).collect()
    }

    fn append_sketch_visibility_rows(&self, rows: &mut Vec<GuiViewportMenuRow>) {
        if let Some(relation) = self.frame.viewport_menu.relation {
            rows.push(row("Hide", GuiShellAction::HideSketchConstraint(relation)));
        }
        let marks = GuiShellAction::SetSketchConstraintMarks;
        rows.push(row("Show All Constraints", marks(true)));
        rows.push(row("Hide All Constraints", marks(false)));
        let [_, freedom] = self.workspace.sketch_marks_shown();
        let labels = ["Show All Degrees of Freedom", "Hide All Degrees of Freedom"];
        let dof = GuiShellAction::Command("Sketch.ShowDegreesOfFreedom");
        rows.push(row(labels[usize::from(freedom)], dof));
        rows.extend(self.only_sketch_rows());
        rows.push(row("Sketch Doctor", GuiShellAction::Command(SKETCH_DOCTOR)));
    }

    /// The actions of the menu on relation marks; `None` for each other action.
    pub(super) fn relation_mark_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        match action {
            GuiShellAction::HideSketchConstraint(id) => Some(self.hide_sketch_constraint(*id)),
            GuiShellAction::SetSketchConstraintMarks(visible) => {
                Some(self.set_all_constraint_marks(*visible))
            }
            GuiShellAction::MakeRefusedDimensionDriven => Some(self.make_dimension_driven()),
            GuiShellAction::Dimension(action) => Some(self.dimension_action(action)),
            GuiShellAction::Line(choice) => Some(self.line_choice(*choice)),
            GuiShellAction::SketchPattern(choice) => Some(self.pattern_menu_choice(*choice)),
            GuiShellAction::Offset(choice) => Some(self.offset_menu_choice(*choice)),
            _ => None,
        }
    }

    fn open_sketch_index(&self) -> Result<i64, String> {
        self.active_sketch_index()
            .ok_or_else(|| "constraint marks: expected an open sketch, got none".to_owned())
    }

    fn hide_sketch_constraint(&mut self, constraint_id: u64) -> Result<(), String> {
        let request = ConstraintGlyphVisibilityArgs {
            sketch_index: self.open_sketch_index()?,
            constraint_id,
            visible: false,
        };
        self.run_wire_change(METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY, &request)?;
        self.frame.created_marks.hide(constraint_id);
        self.deselect_hidden_mark(constraint_id);
        self.status_message = "The constraint mark is hidden".into();
        Ok(())
    }

    /// The user cannot see a hidden relation, thus it is not selected; the geometry stays selected
    /// or blue (ellipse-25).
    fn deselect_hidden_mark(&mut self, constraint: u64) {
        let beside = self.geometry_beside_mark();
        let selected = self.workspace.selected_sketch_constraints();
        if selected.contains(&constraint) {
            self.workspace.select_sketch_constraint(constraint, true);
        }
        self.keep_beside_mark(beside);
    }

    pub(super) fn set_all_constraint_marks(&mut self, visible: bool) -> Result<(), String> {
        let request = AllConstraintGlyphsVisibilityArgs {
            sketch_index: self.open_sketch_index()?,
            visible,
        };
        self.run_wire_change(METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY, &request)?;
        if !visible {
            self.frame.created_marks.hide_all();
        }
        // The user looks at the marks now, thus no curve keeps the color of the selection.
        self.workspace.clear_selection();
        let state = if visible { "visible" } else { "hidden" };
        self.status_message = format!("Constraint marks are {state}");
        Ok(())
    }

    fn make_dimension_driven(&mut self) -> Result<(), String> {
        self.frame.constraint_dialog = None;
        let made = self.workspace.make_refused_dimension_driven();
        let label = made.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = format!("{label}: the dimension is driven");
        Ok(())
    }

    /// The Sketch Options panel with the current values.
    pub(super) fn fill_sketch_options_panel(&mut self) {
        let kind = ShellPanelKind::SketchOptions;
        let mut spec = PropertyPanelSpec::new(kind.command_id(), kind.title());
        let document = self.document_sketch_options();
        fill_sketch_options(
            &mut spec,
            self.workspace.sketch_options(),
            document.as_ref(),
        );
        spec.actions = unchanged_actions();
        self.shell.update_property_panel(spec);
    }

    /// The panel can open or refresh before a frame shows the last change, thus it reads the
    /// document and not the frame.
    fn document_sketch_options(&mut self) -> Option<DocumentSketchOptions> {
        let settings = self.read_active_sketch_settings();
        let settings = settings.unwrap_or_else(|reason| {
            self.status_message = reason;
            None
        })?;
        Some((settings, self.active_document_units().unwrap_or_default()))
    }

    pub(super) fn apply_sketch_options(
        &mut self,
        panel: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let panel = panel.ok_or("Sketch Options: expected an open panel, got none")?;
        let document = self.document_sketch_options();
        let before = document.as_ref().map(|(settings, _)| settings.clone());
        let current = (self.workspace.sketch_options().clone(), document);
        let (options, settings) = read_sketch_options(panel, current)?;
        if let Some(settings) = settings.filter(|settings| Some(settings) != before.as_ref()) {
            self.store_sketch_settings(settings)?;
        }
        self.run_action(&GuiShellAction::SetSketchOptions(options))?;
        Ok("Applied Sketch Options".into())
    }

    /// Keep the settings in the active document.
    pub(super) fn store_sketch_settings(&mut self, settings: SketchSettings) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Sketch settings: expected an active document")?;
        let request = SetSketchSettingsArgs {
            document: document.raw(),
            settings,
        };
        self.run_wire_change(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, &request)
    }
}

/// OK and Cancel of a command whose clicks change the sketch at once; the two only end it.
pub(super) fn cancel_sectors(cancel: &str) -> Vec<GuiMarkingSector> {
    [(0, "OK"), (4, cancel)]
        .map(|(quadrant, label)| GuiMarkingSector {
            quadrant,
            row: row(label, GuiShellAction::Command("Tool.Cancel")),
        })
        .into()
}

fn row(label: &str, action: GuiShellAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow::new(label, action)
}

fn snap_row(options: &SketchApplicationOptions) -> GuiViewportMenuRow {
    let mut changed = options.clone();
    changed.snap_to_grid = !options.snap_to_grid;
    GuiViewportMenuRow {
        checked: options.snap_to_grid,
        ..row("Snap to Grid", GuiShellAction::SetSketchOptions(changed))
    }
}
