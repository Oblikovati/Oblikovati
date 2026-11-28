// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion methods on the desktop work boundary.
macro_rules! desktop_extrusion_work {
    () => {
        fn preview_fillet_edit(
            &mut self,
            request: &oblikovati_gui::GuiFilletEditRequest,
        ) -> Result<bool, String> {
            self.preview_edited_fillet(request)
        }
        fn commit_fillet_edit(
            &mut self,
            request: &oblikovati_gui::GuiFilletEditRequest,
        ) -> Result<bool, String> {
            self.commit_edited_fillet(request)
        }
        fn preview_chamfer_edit(
            &mut self,
            request: &oblikovati_gui::GuiFilletEditRequest,
        ) -> Result<bool, String> {
            self.preview_edited_chamfer(request)
        }
        fn commit_chamfer_edit(
            &mut self,
            request: &oblikovati_gui::GuiFilletEditRequest,
        ) -> Result<bool, String> {
            self.commit_edited_fillet(request)
        }
        fn preview_move_body_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiMoveBodyRequest>,
        ) -> Result<bool, String> {
            let Some(request) = request else {
                return self.clear_move_body_preview();
            };
            self.preview_move_body(request)
        }
        fn set_move_body_pick_target_from_gui(
            &mut self,
            target: oblikovati_gui::GuiMoveBodyPickTarget,
        ) -> Result<bool, String> {
            self.set_move_body_pick_target(target)
        }
        fn commit_move_body_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiMoveBodyRequest,
        ) -> Result<bool, String> {
            self.commit_move_body(request)
        }
        fn loft_from_gui(&mut self, action: oblikovati_gui::GuiLoftAction) -> Result<bool, String> {
            self.loft_command(action)
        }
        fn revolve_from_gui(
            &mut self,
            action: oblikovati_gui::GuiRevolveAction,
        ) -> Result<bool, String> {
            self.revolve_command(action)
        }
        fn coil_from_gui(&mut self, action: oblikovati_gui::GuiCoilAction) -> Result<bool, String> {
            self.coil_command(action)
        }
        fn emboss_from_gui(
            &mut self,
            action: oblikovati_gui::GuiEmbossAction,
        ) -> Result<bool, String> {
            self.emboss_command(action)
        }
        fn content_center_feature_from_gui(
            &mut self,
            action: oblikovati_gui::GuiContentCenterAction,
        ) -> Result<bool, String> {
            match action {
                oblikovati_gui::GuiContentCenterAction::Open
                | oblikovati_gui::GuiContentCenterAction::Clear => Ok(false),
            }
        }
        fn derive_from_gui(
            &mut self,
            action: oblikovati_gui::GuiDeriveAction,
        ) -> Result<bool, String> {
            self.derive_command(action)
        }
        fn rib_from_gui(&mut self, action: oblikovati_gui::GuiRibAction) -> Result<bool, String> {
            self.rib_command(action)
        }
        fn decal_from_gui(
            &mut self,
            action: oblikovati_gui::GuiDecalAction,
        ) -> Result<bool, String> {
            self.decal_command(action)
        }
        fn import_from_gui(
            &mut self,
            action: oblikovati_gui::GuiImportAction,
        ) -> Result<bool, String> {
            self.import_command(action)
        }
        fn unwrap_from_gui(
            &mut self,
            action: oblikovati_gui::GuiUnwrapAction,
        ) -> Result<bool, String> {
            self.unwrap_command(action)
        }
        fn sweep_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSweepAction,
        ) -> Result<bool, String> {
            self.sweep_command(action)
        }
        fn preview_shell_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiShellFeatureRequest>,
        ) -> Result<bool, String> {
            let Some(request) = request else {
                return Ok(self.clear_extrusion_preview());
            };
            self.preview_selected_shell(request)
        }
        fn commit_shell_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiShellFeatureRequest,
        ) -> Result<bool, String> {
            self.commit_selected_shell(request)
        }
        fn hole_from_gui(&mut self, action: oblikovati_gui::GuiHoleAction) -> Result<bool, String> {
            self.hole_command(action)
        }
        fn slot_from_gui(&mut self, action: oblikovati_gui::GuiSlotAction) -> Result<bool, String> {
            self.slot_command(action)
        }
        fn combine_from_gui(
            &mut self,
            action: oblikovati_gui::GuiCombineAction,
        ) -> Result<bool, String> {
            self.combine_command(action)
        }
        fn draft_from_gui(
            &mut self,
            action: oblikovati_gui::GuiDraftAction,
        ) -> Result<bool, String> {
            self.draft_command(action)
        }
        fn thread_from_gui(
            &mut self,
            action: oblikovati_gui::GuiThreadAction,
        ) -> Result<bool, String> {
            self.thread_command(action)
        }
        fn delete_face_from_gui(
            &mut self,
            action: oblikovati_gui::GuiDeleteFaceAction,
        ) -> Result<bool, String> {
            self.delete_face_command(action)
        }
        fn replace_face_from_gui(
            &mut self,
            action: oblikovati_gui::GuiReplaceFaceAction,
        ) -> Result<bool, String> {
            self.replace_face_command(action)
        }
        fn thicken_offset_from_gui(
            &mut self,
            action: oblikovati_gui::GuiThickenOffsetAction,
        ) -> Result<bool, String> {
            self.thicken_offset_command(action)
        }
        fn stitch_from_gui(
            &mut self,
            action: oblikovati_gui::GuiStitchAction,
        ) -> Result<bool, String> {
            self.stitch_command(action)
        }
        fn direct_edit_from_gui(
            &mut self,
            action: oblikovati_gui::GuiDirectEditAction,
        ) -> Result<bool, String> {
            self.direct_edit_command(action)
        }
        fn split_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSplitAction,
        ) -> Result<bool, String> {
            self.split_command(action)
        }
        fn surface_trim_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSurfaceTrimAction,
        ) -> Result<bool, String> {
            self.surface_trim_command(action)
        }
        fn mark_from_gui(&mut self, action: oblikovati_gui::GuiMarkAction) -> Result<bool, String> {
            self.mark_command(action)
        }
        fn finish_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFinishAction,
        ) -> Result<bool, String> {
            self.finish_command(action)
        }
        fn imate_from_gui(
            &mut self,
            action: oblikovati_gui::GuiIMateAction,
        ) -> Result<bool, String> {
            self.imate_command(action)
        }
        fn export_objects_from_gui(
            &mut self,
            action: oblikovati_gui::GuiExportObjectsAction,
        ) -> Result<bool, String> {
            self.export_objects_command(action)
        }
        fn extract_ifeature_from_gui(
            &mut self,
            action: oblikovati_gui::GuiExtractIFeatureAction,
        ) -> Result<bool, String> {
            self.extract_ifeature_command(action)
        }
        fn ruled_surface_from_gui(
            &mut self,
            action: oblikovati_gui::GuiRuledSurfaceAction,
        ) -> Result<bool, String> {
            self.ruled_surface_command(action)
        }
        fn ucs_from_gui(&mut self, action: oblikovati_gui::GuiUcsAction) -> Result<bool, String> {
            self.ucs_command(action)
        }
        fn work_plane_from_gui(
            &mut self,
            action: oblikovati_gui::GuiWorkPlaneAction,
        ) -> Result<bool, String> {
            self.work_plane_command(action)
        }
        fn extend_surface_from_gui(
            &mut self,
            action: oblikovati_gui::GuiExtendSurfaceAction,
        ) -> Result<bool, String> {
            self.extend_surface_command(action)
        }
        fn boundary_patch_from_gui(
            &mut self,
            action: oblikovati_gui::GuiBoundaryPatchAction,
        ) -> Result<bool, String> {
            self.boundary_patch_command(action)
        }
        fn mirror_from_gui(
            &mut self,
            action: oblikovati_gui::GuiMirrorAction,
        ) -> Result<bool, String> {
            self.mirror_command(action)
        }
        fn fit_mesh_face_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFitMeshFaceAction,
        ) -> Result<bool, String> {
            self.fit_mesh_face_command(action)
        }
        fn simplify_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSimplifyAction,
        ) -> Result<bool, String> {
            self.simplify_command(action)
        }
        fn rectangular_pattern_from_gui(
            &mut self,
            action: oblikovati_gui::GuiRectangularPatternAction,
        ) -> Result<bool, String> {
            self.rectangular_pattern_command(action)
        }
        fn circular_pattern_from_gui(
            &mut self,
            action: oblikovati_gui::GuiCircularPatternAction,
        ) -> Result<bool, String> {
            self.circular_pattern_command(action)
        }
        fn sketch_driven_pattern_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchDrivenPatternAction,
        ) -> Result<bool, String> {
            self.sketch_driven_pattern_command(action)
        }
        fn copy_object_from_gui(
            &mut self,
            action: oblikovati_gui::GuiCopyObjectAction,
        ) -> Result<bool, String> {
            self.copy_object_command(action)
        }
        fn bend_part_from_gui(
            &mut self,
            action: oblikovati_gui::GuiBendPartAction,
        ) -> Result<bool, String> {
            self.bend_part_command(action)
        }
        fn freeform_box_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFreeformBoxAction,
        ) -> Result<bool, String> {
            self.freeform_box_command(action)
        }
        fn freeform_sphere_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFreeformSphereAction,
        ) -> Result<bool, String> {
            self.freeform_sphere_command(action)
        }
        fn freeform_cylinder_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFreeformCylinderAction,
        ) -> Result<bool, String> {
            self.freeform_cylinder_command(action)
        }
        fn freeform_torus_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFreeformTorusAction,
        ) -> Result<bool, String> {
            self.freeform_torus_command(action)
        }
        fn freeform_quadball_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFreeformQuadballAction,
        ) -> Result<bool, String> {
            self.freeform_quadball_command(action)
        }
        fn freeform_plane_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFreeformPlaneAction,
        ) -> Result<bool, String> {
            self.freeform_plane_command(action)
        }
        fn freeform_thicken_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFreeformThickenAction,
        ) -> Result<bool, String> {
            self.freeform_thicken_command(action)
        }
        fn freeform_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFreeformAction,
        ) -> Result<bool, String> {
            self.freeform_command(action)
        }
        fn repair_bodies_from_gui(
            &mut self,
            action: oblikovati_gui::GuiRepairBodiesAction,
        ) -> Result<bool, String> {
            self.repair_bodies_command(action)
        }
        fn ipart_from_gui(
            &mut self,
            action: oblikovati_gui::GuiIpartAction,
        ) -> Result<bool, String> {
            self.ipart_command(action)
        }
        fn fillet_v2_from_gui(
            &mut self,
            action: oblikovati_gui::GuiFilletV2Action,
        ) -> Result<bool, String> {
            self.fillet_v2_command(action)
        }
        fn chamfer_v2_from_gui(
            &mut self,
            action: oblikovati_gui::GuiChamferV2Action,
        ) -> Result<bool, String> {
            self.chamfer_v2_command(action)
        }
        fn shell_v2_from_gui(
            &mut self,
            action: oblikovati_gui::GuiShellV2Action,
        ) -> Result<bool, String> {
            self.shell_v2_command(action)
        }
        fn preview_fillet_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiFilletRequest>,
        ) -> Result<bool, String> {
            let Some(request) = request else {
                return Ok(self.clear_extrusion_preview());
            };
            self.require_blend_selection(request)?;
            self.preview_selected_fillet(request.document, &request.radius)
        }
        fn commit_fillet_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiFilletRequest,
        ) -> Result<bool, String> {
            self.require_blend_selection(request)?;
            self.commit_selected_fillet(request.document, &request.radius)
        }
        fn preview_chamfer_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiFilletRequest>,
        ) -> Result<bool, String> {
            let Some(request) = request else {
                return Ok(self.clear_extrusion_preview());
            };
            self.require_blend_selection(request)?;
            self.preview_selected_chamfer(request.document, &request.radius)
        }
        fn commit_chamfer_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiFilletRequest,
        ) -> Result<bool, String> {
            self.require_blend_selection(request)?;
            self.commit_selected_chamfer(request.document, &request.radius)
        }
        fn create_offset_plane_from_gui(
            &mut self,
            document: u64,
            base: oblikovati_gui::GuiOffsetPlaneBase,
            offset: &str,
        ) -> Result<bool, String> {
            self.create_offset_plane_from_selection(document, base, offset)
        }
        fn validate_offset_plane_from_gui(
            &mut self,
            document: u64,
            offset: &str,
        ) -> Result<bool, String> {
            self.publish_offset_plane_validation(document, offset)
        }
        fn extrude_from_gui(
            &mut self,
            document: u64,
            sketch: oblikovati_model::document_sketch::DocumentSketchId,
            profile: i64,
            distance: &str,
            direction: oblikovati_gui::GuiExtrudeDirection,
            second_distance: Option<&str>,
        ) -> Result<bool, String> {
            self.create_extrusion_from_gui(
                document,
                sketch,
                profile,
                distance,
                direction,
                second_distance,
            )
        }
        fn commit_extrusion_draft(
            &mut self,
            draft: &oblikovati_gui::GuiExtrudePreview,
            body_name: Option<&str>,
            keep_sketch: bool,
        ) -> Result<bool, String> {
            self.commit_extrusion_draft(draft, body_name, keep_sketch)
        }
        fn extrusion_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiExtrudePreview>,
        ) -> Result<bool, String> {
            let Some(preview) = request else {
                return Ok(self.clear_extrusion_preview());
            };
            if let Some(generation) = preview.generation {
                let current = self
                    .files
                    .workspace()
                    .session(preview.document)
                    .map_err(|cause| cause.to_string())?
                    .generation();
                if current != generation {
                    return Ok(false);
                }
            }
            self.set_extrusion_preview(preview)
        }
        fn validate_extrusion_distance(
            &mut self,
            document: u64,
            distance: &str,
            second_distance: Option<&str>,
        ) -> Result<bool, String> {
            self.validate_extrusion_distance_from_gui(document, distance, second_distance)
        }
        fn preview_extrusion_edit(
            &mut self,
            request: &oblikovati_gui::GuiExtrudeEditRequest,
        ) -> Result<bool, String> {
            if !self.feature_edit_is_current(request)? {
                return Ok(false);
            }
            self.preview_edited_extrusion(
                request.document,
                request.feature.0,
                &request.distance,
                request.second_distance.as_deref(),
                request.taper.as_deref(),
            )
        }
        fn commit_extrusion_edit(
            &mut self,
            request: &oblikovati_gui::GuiExtrudeEditRequest,
        ) -> Result<bool, String> {
            self.commit_edited_extrusion(request)
        }
    };
}
