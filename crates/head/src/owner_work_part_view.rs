// SPDX-License-Identifier: GPL-2.0-only
//! Desktop actions for part view representations.
macro_rules! desktop_part_view_work {
    () => {
        fn part_view_choice_from_gui(
            &mut self,
            document: u64,
            choice: &oblikovati_gui::GuiBrowserChoice,
            window: &mut dyn crate::HeadWindow,
        ) -> Result<bool, String> {
            use oblikovati_automation::PartViewDisplayAccess as _;
            self.require_browser_document(document)?;
            let mut display = crate::part_view_display::WindowPartViewDisplay(window);
            let original = if matches!(
                choice,
                oblikovati_gui::GuiBrowserChoice::SavePartViewCamera(_)
                    | oblikovati_gui::GuiBrowserChoice::RestorePartViewCamera(_)
            ) {
                Some(display.camera()?)
            } else {
                None
            };
            let client = oblikovati_api::client::Client::new(
                self.document_host().with_part_view_display(&mut display),
            );
            match choice {
                oblikovati_gui::GuiBrowserChoice::CopyPartView(id) => {
                    client
                        .part_design_views()
                        .copy(&oblikovati_api::wire::CopyPartDesignViewArgs {
                            source_id: *id,
                            name: String::new(),
                        })
                        .map_err(|cause| cause.to_string())?;
                }
                oblikovati_gui::GuiBrowserChoice::ActivatePartView(id) => {
                    client
                        .part_design_views()
                        .activate(&oblikovati_api::wire::PartDesignViewRef { id: *id })
                        .map_err(|cause| cause.to_string())?;
                }
                oblikovati_gui::GuiBrowserChoice::SavePartViewCamera(id) => {
                    client
                        .part_design_views()
                        .capture_camera(&oblikovati_api::wire::CapturePartDesignViewCameraArgs {
                            id: *id,
                            camera: original.ok_or("camera save: expected the current camera")?,
                        })
                        .map_err(|cause| cause.to_string())?;
                }
                oblikovati_gui::GuiBrowserChoice::RestorePartViewCamera(id) => {
                    let camera = client
                        .part_design_views()
                        .camera(&oblikovati_api::wire::PartDesignViewRef { id: *id })
                        .map_err(|cause| cause.to_string())?;
                    drop(client);
                    if let Err(cause) = display.apply(&camera) {
                        if let Some(original) = original {
                            display.apply(&original).map_err(|restore| {
                                format!("{cause}; camera restore failed: {restore}")
                            })?;
                        }
                        return Err(cause);
                    }
                }
                _ => {
                    return Err(format!(
                        "part view choice {choice:?}: expected a view camera or activation action"
                    ));
                }
            }
            Ok(true)
        }
        fn jump_history_with_window(
            &mut self,
            document: u64,
            position: i64,
            window: &mut dyn crate::HeadWindow,
        ) -> Result<bool, String> {
            self.jump_history_action_with_window(document, position, window)
        }
        fn view_visibility_from_gui(
            &mut self,
            action: oblikovati_gui::GuiViewVisibilityAction,
        ) -> Result<bool, String> {
            self.view_visibility_command(action)
        }
        fn cancel_spatial_pointer(
            &mut self,
            window: &mut dyn crate::HeadWindow,
        ) -> Result<bool, String> {
            self.drop_spatial_pointer(window)
        }
        fn process_live_window_inputs(
            &mut self,
            inputs: &[oblikovati_viewport::ViewportEvent],
            window: &mut dyn crate::HeadWindow,
        ) -> Result<bool, String> {
            if !self.spatial_direct_drag_eligible() {
                let cue_changed = self.update_model_pick_cue(inputs, window);
                let ucs_changed = self.process_ucs_inputs(inputs);
                let wp_cancelled = self.handle_work_point_escape(inputs);
                let copy_changed = self.process_copy_components_inputs(inputs, window)?;
                let free_move_changed = self.process_assembly_free_move_inputs(inputs);
                let spatial_line_changed = self.process_spatial_line_inputs(inputs, window)?;
                let placement = self.process_live_placement_inputs(inputs, window)?;
                return Ok(self.drop_spatial_pointer(window)?
                    || placement
                    || cue_changed
                    || ucs_changed
                    || wp_cancelled
                    || copy_changed
                    || free_move_changed
                    || spatial_line_changed);
            }
            let mut changed = false;
            for input in inputs {
                let (pointer_changed, consumed) =
                    self.process_spatial_pointer(Some(*input), window)?;
                changed |= pointer_changed;
                if !consumed {
                    changed |= self.update_model_pick_cue(&[*input], window);
                    changed |= self.process_ucs_inputs(&[*input]);
                    changed |= self.handle_work_point_escape(&[*input]);
                    changed |= self.process_copy_components_inputs(&[*input], window)?;
                    changed |= self.process_assembly_free_move_inputs(&[*input]);
                    changed |= self.process_spatial_line_inputs(&[*input], window)?;
                    changed |= self.process_live_placement_inputs(&[*input], window)?;
                }
            }
            if inputs.is_empty() {
                changed |= self.process_spatial_line_inputs(inputs, window)?;
                changed |= self.process_live_placement_inputs(inputs, window)?;
            }
            Ok(self.process_spatial_pointer(None, window)?.0 || changed)
        }
        fn poll_window(
            &mut self,
            budget: usize,
            window: &mut dyn crate::HeadWindow,
        ) -> Result<HeadWorkStatus, String> {
            if budget == 0 {
                return Err("desktop drain budget 0: expected a positive bounded batch".into());
            }
            crate::camera_automation::stage_document_cameras(window, self);
            let mut display = crate::part_view_display::WindowPartViewDisplay(window);
            let serviced = self.drain_calls(budget, Some(&mut display))?;
            let mut status = self.finish_owner_poll(serviced)?;
            status.changed |= self.process_spatial_pointer(None, window)?.0;
            Ok(status)
        }
    };
}
