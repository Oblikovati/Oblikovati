// SPDX-License-Identifier: GPL-2.0-only
//! What Escape closes: a menu, a tool, a panel, or the selection, one at a time.

use super::DesktopRuntime;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A tool can stay after Escape, because only a page of its panel closed.
    fn show_panel_after_escape(&mut self) {
        match self.active_tool_panel_spec() {
            Some(spec) => self.shell.update_property_panel(spec),
            None => self.shell.close_property_panel(),
        }
    }

    pub(super) fn escape_active_interaction(&mut self) {
        self.end_pick_without_command();
        if self.escape_question()
            || self.escape_assembly_window()
            || self.escape_model_pick()
            || self.escape_panel_or_sheet()
            || self.cancel_dimension_stage()
        {
            return;
        }
        self.clear_navigation_mode();
        self.frame.end_pointer_tools();
        self.escape_command_line_with_cues();
    }

    fn escape_command_line_with_cues(&mut self) {
        self.frame.replace_projection_target = None;
        self.frame.primitive = None;
        let was_point_tool = self.active_sketch_tool().as_deref() == Some("Sketch.Point");
        self.end_pick_of_other_command();
        let res = self.workspace.escape_command_line();
        self.restart_table_panel();
        self.show_panel_after_escape();
        self.status_message = match self.feature_pick_prompt() {
            Some(prompt) => prompt.into(),
            None if res.prompt.is_empty() => "Ready".into(),
            None => res.prompt,
        };
        if was_point_tool {
            self.note_placed_point_pick_cue();
        }
    }

    fn clear_navigation_mode(&mut self) {
        self.shell
            .request_action(oblikovati_gui::GuiShellAction::ViewCommand(
                oblikovati_gui::GuiViewCommand::Navigate(None),
            ));
    }

    /// End what waits for an answer before all other work.
    fn escape_question(&mut self) -> bool {
        self.close_sheet_notice()
            || self.escape_sketch_image()
            || self.shows_sketch_import()
            || self.answer_transform_page(false)
            || self.dismiss_constraint_dialog()
            || self.escape_viewport_menu()
            || self.shell.close_temporary_ribbon_group()
            || self.cancel_drawing_prompt()
            || self.cancel_text()
            || self.escape_path_text()
            || self.cancel_viewport_pick()
            || self.shell.cancel_plane_choice()
            || self.cancel_base_plane()
            || self.cancel_primitive_plane()
    }

    /// The result of the last command must not stay after the menu in the sketch closes (#4430).
    /// Cancel in the menu of a tool also ends the tool, thus the work goes on after that menu.
    fn escape_viewport_menu(&mut self) -> bool {
        let ends_tool = self.frame.viewport_menu.ends_its_tool();
        let closed = self.close_viewport_menu();
        if ends_tool {
            // Cancel is for the tool, thus the cue of the last click must not take it.
            self.frame.sketch_pick = None;
            return false;
        }
        if closed && self.active_sketch().is_some() && self.frame.model_measure.is_none() {
            self.status_message = self.resting_status();
        }
        closed
    }

    fn escape_assembly_window(&mut self) -> bool {
        self.escape_relationship()
            || self.close_motion_window()
            || self.close_pattern_window()
            || self.close_copy_window()
            || self.close_simplify()
            || self.close_analysis()
            || self.escape_free_move()
            || self.escape_placement()
    }

    /// End a command that takes items from the view.
    fn escape_model_pick(&mut self) -> bool {
        self.close_select_other()
            || self.cancel_label_drag()
            || self.end_measure()
            || self.end_locator_tool()
            || self.end_dynamic_section()
            || self.end_query_edit()
            || self.end_direct_body_tool()
            || self.escape_surface_tool()
            || self.end_spatial_relation()
            || self.end_spatial_edit()
            || self.close_spatial_pick_list()
            || self.clear_spatial_panel_pick_cue(Sketch3DPanelKind::Arc)
            || self.end_spatial_marks()
    }

    /// End the tool that moves or makes points, curves and pivots in the view.
    fn escape_surface_tool(&mut self) -> bool {
        self.end_curve_tool()
            || self.end_cv_move()
            || self.end_cv_transform()
            || self.end_object_move()
            || self.end_object_pivot()
            || self.end_construction_vector()
            || self.end_construction_tool()
            || self.end_stroke_tool()
    }

    /// The selection goes last, thus it stays while a panel or a command is open.
    fn escape_panel_or_sheet(&mut self) -> bool {
        self.close_style_editor()
            || self.close_table_editor()
            || self.end_sheet_drag()
            || self.dismiss_active_domain_panel()
            || self.shell.dismiss_application_options()
            || self.end_sheet_command()
            || self.dismiss_insert_cue()
            || self.closes_chamfer_list()
            || self.escape_triad()
            || self.clear_typed_size()
            || self.escape_curve_format()
            || self.clear_selection_without_tool()
    }

    /// The items that were selected before a tool started must not keep Cancel from the tool.
    fn clear_selection_without_tool(&mut self) -> bool {
        let is_idle = self.workspace.repl().active_tool().is_none();
        let had_beside = is_idle && self.clear_geometry_beside_mark();
        let cleared = is_idle && (self.clear_sketch_selection() || self.clear_model_selection())
            || had_beside;
        if cleared {
            // The status bar must not count items that are not selected now.
            self.status_message = self.resting_status();
        }
        cleared
    }

    fn dismiss_active_domain_panel(&mut self) -> bool {
        if self.try_cancel_doc_or_part_panel() {
            return true;
        }
        if self.shell.active_shell_panel().is_some()
            || self.shell.peek_cancelled_shell_panel().is_some()
        {
            let _ = self.cancel_shell_panel();
            return true;
        }
        if self.frame.sketch_move.is_some() {
            self.finish_sketch_move_session();
            return true;
        }
        self.cancel_head_contextual_panel() || self.cancel_sketch3d_panel()
    }

    pub(super) fn cancel_head_contextual_panel(&mut self) -> bool {
        if !self.is_head_owned_contextual_panel() {
            return false;
        }
        self.cancel_mirror_panel();
        self.cancel_badge_panel();
        self.cancel_locator_panel();
        self.frame.view_tools.stop();
        self.frame.pick_tools.stop();
        self.shell.close_property_panel();
        self.status_message = "Ready".into();
        true
    }

    /// Escape in a field of Equation Curve only leaves the field, and the next one closes the tool.
    pub(super) fn is_in_equation_field(&self) -> bool {
        let panel = self.active_sketch3d_panel();
        self.frame.want_text_input && panel == Some(Sketch3DPanelKind::EquationCurve)
    }

    /// Create Silhouette Curve stays open on keyboard Escape; only Cancel closes it (#4431).
    pub(super) fn keeps_panel_open_on_escape(&self) -> bool {
        self.active_sketch3d_panel() == Some(Sketch3DPanelKind::SilhouetteCurve)
    }

    fn try_cancel_doc_or_part_panel(&mut self) -> bool {
        if self.drawing_canvas.active_panel().is_some() {
            let _ = self.cancel_drawing_panel();
            return true;
        }
        if self.assembly_viewport.active_panel().is_some() {
            let _ = self.cancel_assembly_panel();
            return true;
        }
        if self.part_panel.is_active() {
            let _ = self.cancel_part_panel();
            return true;
        }
        false
    }
}
