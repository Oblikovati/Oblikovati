// SPDX-License-Identifier: GPL-2.0-only
//! Commands of the View ribbon that show or hide a part of the window or of the model (#4395).

use super::{WireRequest, requests};
use crate::runtime::DesktopRuntime;
use crate::runtime::live_clipping::SLICE_GRAPHICS;
use oblikovati_api::wire::{
    ListSketchesResult, METHOD_ANALYSIS_MASS_PROPERTIES, METHOD_SKETCH_LIST, MassPropertiesArgs,
    MassPropertiesResult,
};
use oblikovati_foundation::{ApplicationPrompt, DocumentId};
use oblikovati_workspace::DocumentFiles;

/// The center of gravity of a document, with the revision of the model that it belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::runtime) struct CenterOfGravity {
    document: (DocumentId, u64),
    center_cm: [f64; 3],
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command that shows or hides something; `false` when `command` is another command.
    pub(in crate::runtime) fn try_visibility_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        match command {
            "Tools.CommandBar" | "View.CommandWindow" => self.toggle_command_window(),
            "View.Analysis" => self.toggle_analysis_visibility()?,
            "View.CenterOfGravity" => self.toggle_center_of_gravity()?,
            "View.CenterOfGravity.Confirm" => self.confirm_center_of_gravity_update()?,
            "View.ConstructionSurfaces" => {
                self.status_message = "Construction Surfaces visibility toggled".into();
            }
            "View.SketchVisibility" => self.toggle_all_sketches()?,
            SLICE_GRAPHICS => self.toggle_slice_graphics()?,
            _ => return self.try_model_view_command(command),
        }
        Ok(true)
    }

    fn try_model_view_command(&mut self, command: &str) -> Result<bool, String> {
        Ok(self.try_find_in_browser(command)?
            || self.try_mirror_command(command)?
            || self.try_curve_point_command(command)?
            || self.try_badge_command(command)?
            || self.try_locator_command(command)?
            || self.try_mass_command(command)?
            || self.try_query_command(command)?
            || self.try_dynamic_section_command(command)?
            || self.try_sculpt_command(command)?
            || self.try_object_look_command(command)?
            || self.try_display_panel_command(command)?
            || self.try_template_command(command)?
            || self.try_pick_command(command)?
            || self.try_view_tool_command(command)?
            || self.try_scene_list_command(command)?
            || self.try_session_command(command)?
            || self.try_object_clipboard_command(command)?
            || self.try_body_visibility_command(command)?)
    }

    fn try_session_command(&mut self, command: &str) -> Result<bool, String> {
        Ok(self.try_reinvoke_command(command)? || self.try_settings_command(command)?)
    }

    fn try_sculpt_command(&mut self, command: &str) -> Result<bool, String> {
        Ok(self.try_direct_body_command(command)?
            || self.try_curve_tool_command(command)?
            || self.try_cv_move_command(command)?
            || self.try_cv_transform_command(command)?
            || self.try_object_move_command(command)
            || self.try_object_pivot_command(command)
            || self.try_construction_vector_command(command)
            || self.try_construction_tool_command(command))
    }

    /// Commands for the layers, the sets and the unused objects of the part.
    fn try_scene_list_command(&mut self, command: &str) -> Result<bool, String> {
        Ok(self.try_scene_delete_command(command)?
            || self.try_clean_up_command(command)?
            || self.try_canvas_command(command)?
            || self.try_file_tool_command(command)?
            || self.try_studio_command(command)?
            || self.try_layer_command(command)?
            || self.try_selection_set_command(command)?)
    }

    fn try_curve_point_command(&mut self, command: &str) -> Result<bool, String> {
        Ok(self.try_blend_point_command(command)?
            || self.try_keypoint_command(command)?
            || self.try_cross_section_command(command)?)
    }

    fn toggle_command_window(&mut self) {
        let window = self.shell.command_window_mut();
        let open = !window.is_open();
        window.set_open(open);
        self.status_message = format!("Command Window is {}", shown_text(open));
    }

    fn toggle_center_of_gravity(&mut self) -> Result<(), String> {
        if self.frame.cog_visible {
            self.frame.cog_visible = false;
            self.status_message = "Center of Gravity is hidden".into();
        } else if !self.center_of_gravity_is_current() {
            return self.ask_center_of_gravity_update();
        } else {
            self.frame.cog_visible = true;
            self.status_message = "Center of Gravity is visible".into();
        }
        Ok(())
    }

    fn ask_center_of_gravity_update(&mut self) -> Result<(), String> {
        if self.should_suppress_prompt(ApplicationPrompt::UpdateCenterOfGravity) {
            return self.confirm_center_of_gravity_update();
        }
        self.frame.sheet_notice = Some(oblikovati_gui::GuiSheetNotice {
            title: "Center of Gravity",
            text: "The center of gravity is out of date. Update now?".into(),
            answer: "OK",
        });
        self.status_message = "Update Center of Gravity?".into();
        Ok(())
    }

    fn confirm_center_of_gravity_update(&mut self) -> Result<(), String> {
        self.frame.sheet_notice = None;
        let mass = self.model_mass(0.0)?;
        if mass.mass_g <= 0.0 {
            let found = mass.mass_g;
            return Err(format!(
                "Center of Gravity: expected a solid with mass, got {found} g"
            ));
        }
        let center_mm = [mass.centroid_x_mm, mass.centroid_y_mm, mass.centroid_z_mm];
        self.frame.center_of_gravity = self.document_stamp().map(|document| CenterOfGravity {
            document,
            center_cm: center_mm.map(|cell| cell / 10.0),
        });
        self.frame.cog_visible = true;
        self.status_message = "Center of Gravity updated and visible".into();
        Ok(())
    }

    /// The mass of the part or the assembly in front. A surface has a mass only as a wall with a
    /// thickness above zero.
    pub(in crate::runtime) fn model_mass(
        &mut self,
        shell_thickness_cm: f64,
    ) -> Result<MassPropertiesResult, String> {
        self.model_mass_within(shell_thickness_cm, "")
    }

    /// The mass with an `accuracy` of the API: low, medium, high, or nothing for the usual one.
    pub(in crate::runtime) fn model_mass_within(
        &mut self,
        shell_thickness_cm: f64,
        accuracy: &str,
    ) -> Result<MassPropertiesResult, String> {
        let args = MassPropertiesArgs {
            include_assembly: true,
            shell_thickness_cm,
            accuracy: accuracy.into(),
            ..Default::default()
        };
        let request = WireRequest::new(METHOD_ANALYSIS_MASS_PROPERTIES, &args)?;
        let reply = self.request_reply(&request)?;
        serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_ANALYSIS_MASS_PROPERTIES} reply: {cause}"))
    }

    /// A change of the model makes the center out of date.
    fn center_of_gravity_is_current(&self) -> bool {
        let found = self.frame.center_of_gravity.as_ref();
        found.map(|it| it.document) == self.document_stamp()
    }

    fn document_stamp(&self) -> Option<(DocumentId, u64)> {
        let active = self.workspace.active_document()?;
        Some((active.id(), active.generation()))
    }

    /// The updated center of the active document, in centimeters.
    pub(in crate::runtime) fn shown_center_of_gravity(&self) -> Option<[f64; 3]> {
        let active = self.workspace.active_document_id()?;
        let found = self.frame.center_of_gravity.as_ref();
        found
            .filter(|it| it.document.0 == active)
            .map(|it| it.center_cm)
    }

    /// Hide all sketches when one is visible, else show all of them, as one undo step.
    fn toggle_all_sketches(&mut self) -> Result<(), String> {
        let reply = self.request_reply(&WireRequest::new(
            METHOD_SKETCH_LIST,
            &serde_json::json!({}),
        )?)?;
        let reply: ListSketchesResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_SKETCH_LIST} reply: {cause}"))?;
        let sketches = reply.sketches.unwrap_or_default();
        if sketches.is_empty() {
            return Err("Sketch Visibility: expected a sketch in the document, got none".into());
        }
        let visible = !sketches.iter().any(|row| row.visible);
        let changed = sketches.iter().filter(|row| row.visible != visible);
        let requests: Result<Vec<_>, String> = changed
            .map(|row| requests::sketch_property(row.index, "visible", visible.to_string()))
            .collect();
        self.run_as_one_step("Sketch Visibility", &requests?)?;
        self.status_message = format!("Sketches are {}", shown_text(visible));
        Ok(())
    }
}

fn shown_text(shown: bool) -> &'static str {
    if shown { "visible" } else { "hidden" }
}
