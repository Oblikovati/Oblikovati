// SPDX-License-Identifier: GPL-2.0-only

//! The menu of the right mouse button in the open sketch, and the Sketch Options panel (#4308).

use super::DesktopRuntime;
use oblikovati_api::wire::{
    AllConstraintGlyphsVisibilityArgs, ConstraintGlyphVisibilityArgs,
    METHOD_DOCUMENT_SET_SKETCH_SETTINGS, METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
    METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY, SetSketchSettingsArgs,
};
use oblikovati_command_core::{PropertyPanelSpec, SketchApplicationOptions};
use oblikovati_gui::{
    GuiShellAction, GuiSketchContextMenu, GuiSketchContextRow, ShellPanelKind, read_sketch_options,
    sketch_options_sections,
};
use oblikovati_workspace::DocumentFiles;

/// The menu that is open, or that was open last.
#[derive(Default)]
pub(super) struct SketchMenuState {
    token: u64,
    open: bool,
    /// The relation under the cursor when the menu opened.
    relation: Option<u64>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the menu for the mark, the entity, or the free position under the cursor.
    pub(super) fn open_sketch_menu(&mut self, position: [i32; 2]) {
        if !self.marks_take_the_mouse() {
            return;
        }
        let mark = self.marks_at(position).first().copied();
        if mark.is_none() && self.pixel_is_over_ui(position) {
            return;
        }
        self.note_cursor(position);
        match mark {
            Some(mark) => self.select_mark_for_menu(mark.constraint),
            // A view that is parallel to the sketch has no position, but the menu can open.
            None => {
                if let Ok((point, radius)) = self.sketch_position(position) {
                    self.workspace.select_sketch_entity_for_menu(point, radius);
                }
            }
        }
        let menu = &mut self.frame.sketch_menu;
        menu.token += 1;
        menu.open = true;
        menu.relation = mark
            .filter(|mark| !mark.dimension)
            .map(|mark| mark.constraint);
    }

    fn select_mark_for_menu(&mut self, constraint: u64) {
        let selected = self.workspace.selected_sketch_constraints();
        if !selected.contains(&constraint) {
            self.workspace.select_sketch_constraint(constraint, false);
        }
    }

    /// Close the menu; false when it is not visible.
    pub(super) fn close_sketch_menu(&mut self) -> bool {
        std::mem::take(&mut self.frame.sketch_menu.open) && self.frame.popup_open
    }

    pub(super) fn sketch_context_menu(&self) -> Option<GuiSketchContextMenu> {
        let menu = &self.frame.sketch_menu;
        (menu.open && self.marks_take_the_mouse()).then(|| GuiSketchContextMenu {
            token: menu.token,
            rows: self.sketch_menu_rows(),
        })
    }

    fn sketch_menu_rows(&self) -> Vec<GuiSketchContextRow> {
        let options = self.workspace.sketch_options();
        let mut rows = Vec::new();
        if self.has_sketch_selection() {
            rows.push(row("Delete", GuiShellAction::DeleteSketchSelection));
        }
        if let Some(relation) = self.frame.sketch_menu.relation {
            rows.push(row("Hide", GuiShellAction::HideSketchConstraint(relation)));
        }
        let marks = GuiShellAction::SetSketchConstraintMarks;
        rows.push(row("Show All Constraints", marks(true)));
        rows.push(row("Hide All Constraints", marks(false)));
        let [_, freedom] = self.workspace.sketch_marks_shown();
        rows.push(GuiSketchContextRow {
            label: "Show Degrees of Freedom".into(),
            checked: freedom,
            action: GuiShellAction::Command("Sketch.ShowDegreesOfFreedom"),
        });
        rows.push(snap_row(options));
        let panel = ShellPanelKind::SketchOptions.command_id();
        rows.push(row("Sketch Options...", GuiShellAction::Command(panel)));
        rows.push(row("Finish Sketch", GuiShellAction::FinishSketch));
        rows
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
        self.workspace.clear_selection();
        self.status_message = "The constraint mark is hidden".into();
        Ok(())
    }

    fn set_all_constraint_marks(&mut self, visible: bool) -> Result<(), String> {
        let request = AllConstraintGlyphsVisibilityArgs {
            sketch_index: self.open_sketch_index()?,
            visible,
        };
        self.run_wire_change(METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY, &request)?;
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
        let document = self.active_sketch_settings();
        spec.sections = sketch_options_sections(self.workspace.sketch_options(), document.as_ref());
        self.shell.update_property_panel(spec);
    }

    pub(super) fn apply_sketch_options(
        &mut self,
        panel: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let panel = panel.ok_or("Sketch Options: expected an open panel, got none")?;
        let before = self.active_sketch_settings();
        let current = (self.workspace.sketch_options().clone(), before.clone());
        let (options, settings) = read_sketch_options(panel, current)?;
        if let Some(settings) = settings.filter(|settings| Some(settings) != before.as_ref()) {
            let document = self.workspace.active_document_id();
            let document = document.ok_or("Sketch Options: expected an active document")?;
            let request = SetSketchSettingsArgs {
                document: document.raw(),
                settings,
            };
            self.run_wire_change(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, &request)?;
        }
        self.run_action(&GuiShellAction::SetSketchOptions(options))?;
        Ok("Applied Sketch Options".into())
    }
}

fn row(label: &str, action: GuiShellAction) -> GuiSketchContextRow {
    GuiSketchContextRow {
        label: label.into(),
        checked: false,
        action,
    }
}

fn snap_row(options: &SketchApplicationOptions) -> GuiSketchContextRow {
    let mut changed = options.clone();
    changed.snap_to_grid = !options.snap_to_grid;
    GuiSketchContextRow {
        label: "Snap to Grid".into(),
        checked: options.snap_to_grid,
        action: GuiShellAction::SetSketchOptions(changed),
    }
}
