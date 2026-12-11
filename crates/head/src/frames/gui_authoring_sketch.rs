// SPDX-License-Identifier: GPL-2.0-only
//! Dispatch sketch and feature actions to their owner.
use super::{GuiShellAction, HeadWork, unsupported};

pub(super) fn apply(owner: &mut dyn HeadWork, action: &GuiShellAction) -> Result<bool, String> {
    match action {
        GuiShellAction::SelectBrowserSketch {
            document,
            sketch,
            toggle,
        } => owner.select_browser_sketch_from_gui(*document, *sketch, *toggle),
        GuiShellAction::SelectBrowserBlock {
            document,
            sketch,
            instance,
            toggle,
        } => owner.select_browser_block_from_gui(*document, *sketch, *instance, *toggle),
        GuiShellAction::SelectBrowserFeature { document, feature } => {
            owner.select_browser_feature_from_gui(*document, *feature)
        }
        GuiShellAction::EditFeature { document, edit } => {
            owner.edit_feature_from_gui(*document, edit)
        }
        GuiShellAction::SetSketchLineStyle {
            document,
            sketch,
            style,
        } => owner.set_sketch_line_style_from_gui(*document, *sketch, style),
        GuiShellAction::BrowserChoice { document, choice } => {
            owner.browser_choice_from_gui(*document, choice)
        }
        GuiShellAction::KeepDocumentPicture { document, picture } => {
            owner.keep_document_picture_from_gui(*document, picture.as_ref())
        }
        GuiShellAction::InspectFile(path) => owner.inspect_file_from_gui(path),
        GuiShellAction::UpdateBodyProperties { document, body } => {
            owner.update_body_properties_from_gui(*document, *body)
        }
        GuiShellAction::AssignPartAsset { document, kind, id } => {
            owner.assign_part_asset_from_gui(*document, *kind, id)
        }
        GuiShellAction::EditDocumentAppearance(edit) => {
            owner.edit_document_appearance_from_gui(edit)
        }
        GuiShellAction::EditDocumentMaterial(edit) => {
            owner.edit_document_material_from_gui(edit.as_ref())
        }
        GuiShellAction::OpenClearBodyAppearance { .. } => Ok(false),
        GuiShellAction::ClearSelectedFaceAppearance { document, keys } => {
            owner.clear_selected_face_appearances_from_gui(*document, keys)
        }
        GuiShellAction::ClearSelectedMixedAppearance {
            document,
            body_keys,
            face_keys,
        } => owner.clear_selected_mixed_appearance_from_gui(*document, body_keys, face_keys),
        GuiShellAction::ClearSelectedBodyAppearance { document, keys } => {
            owner.clear_selected_body_appearances_from_gui(*document, keys)
        }
        GuiShellAction::SetBodyAppearance {
            document,
            key,
            appearance,
        } => owner.set_body_appearance_from_gui(*document, key, appearance),
        GuiShellAction::SetSketchVisibility {
            document,
            sketch,
            visible,
        } => owner.set_sketch_visibility_from_gui(*document, *sketch, *visible),
        GuiShellAction::EditSketch { document, sketch } => {
            owner.edit_existing_sketch_from_gui(*document, *sketch)
        }
        // Only the frame's plane display reacts; the sketch starts when a plane is chosen.
        GuiShellAction::ChooseSketchPlane
        | GuiShellAction::ChooseSketchPlaneForExtrude
        | GuiShellAction::ShowHome => Ok(false),
        GuiShellAction::Recent(action) => owner.recent_from_gui(action),
        GuiShellAction::ActivateWindow(id) => owner.document_window_from_gui(*id, false),
        GuiShellAction::CloseDocumentWindow(id) => owner.document_window_from_gui(*id, true),
        GuiShellAction::NewDocumentWindow => owner.new_document_window_from_gui(),
        GuiShellAction::StartSketchOnSelectedFace { document, key } => {
            owner.start_sketch_on_selected_face_from_gui(*document, key)
        }
        GuiShellAction::StartSketchOn(plane) => owner.start_sketch_on_plane_from_gui(*plane),
        GuiShellAction::StartSketchOnWorkPlane(plane) => {
            owner.start_sketch_on_work_plane_from_gui(*plane)
        }
        GuiShellAction::FinishSketch => owner.edit_sketch_from_gui(false),
        GuiShellAction::OpenExtrude => Ok(false),
        GuiShellAction::Loft(action) => owner.loft_from_gui(*action),
        GuiShellAction::Revolve(action) => owner.revolve_from_gui(action.clone()),
        GuiShellAction::Coil(action) => owner.coil_from_gui(action.clone()),
        GuiShellAction::Emboss(action) => owner.emboss_from_gui(action.clone()),
        GuiShellAction::ContentCenterFeature(action) => {
            owner.content_center_feature_from_gui(action.clone())
        }
        GuiShellAction::Derive(action) => owner.derive_from_gui(action.clone()),
        GuiShellAction::Rib(action) => owner.rib_from_gui(action.clone()),
        GuiShellAction::Decal(action) => owner.decal_from_gui(action.clone()),
        GuiShellAction::Import(action) => owner.import_from_gui(action.clone()),
        GuiShellAction::Unwrap(action) => owner.unwrap_from_gui(action.clone()),
        GuiShellAction::Sweep(action) => owner.sweep_from_gui(action.clone()),
        GuiShellAction::OpenMoveBody | GuiShellAction::OpenMoveBodyEdit(_) => Ok(false),
        GuiShellAction::SetMoveBodyPickTarget(target) => {
            owner.set_move_body_pick_target_from_gui(*target)
        }
        GuiShellAction::PreviewMoveBody(request) => {
            owner.preview_move_body_from_gui(request.as_ref())
        }
        GuiShellAction::CreateMoveBody(request) => owner.commit_move_body_from_gui(request),
        GuiShellAction::OpenShellFeature => Ok(false),
        GuiShellAction::OpenShellEdit(_) => Ok(false),
        GuiShellAction::PreviewShellFeature(request) => {
            owner.preview_shell_from_gui(request.as_ref())
        }
        GuiShellAction::CreateShellFeature(request) => owner.commit_shell_from_gui(request),
        GuiShellAction::Hole(action) => owner.hole_from_gui(action.clone()),
        GuiShellAction::Slot(action) => owner.slot_from_gui(action.clone()),
        GuiShellAction::Combine(action) => owner.combine_from_gui(action.clone()),
        GuiShellAction::DirectEdit(action) => owner.direct_edit_from_gui(action.clone()),
        GuiShellAction::Draft(action) => owner.draft_from_gui(action.clone()),
        GuiShellAction::Thread(action) => owner.thread_from_gui(action.clone()),
        GuiShellAction::DeleteFace(action) => owner.delete_face_from_gui(action.clone()),
        GuiShellAction::ReplaceFace(action) => owner.replace_face_from_gui(action.clone()),
        GuiShellAction::ThickenOffset(action) => owner.thicken_offset_from_gui(action.clone()),
        GuiShellAction::Stitch(action) => owner.stitch_from_gui(action.clone()),
        GuiShellAction::Split(action) => owner.split_from_gui(action.clone()),
        GuiShellAction::SurfaceTrim(action) => owner.surface_trim_from_gui(action.clone()),
        GuiShellAction::Sculpt(action) => owner.sculpt_from_gui(action.clone()),
        GuiShellAction::Mark(action) => owner.mark_from_gui(action.clone()),
        GuiShellAction::Finish(action) => owner.finish_from_gui(action.clone()),
        GuiShellAction::IMate(action) => owner.imate_from_gui(action.clone()),
        GuiShellAction::ExportObjects(action) => owner.export_objects_from_gui(action.clone()),
        GuiShellAction::ExtractIFeature(action) => owner.extract_ifeature_from_gui(action.clone()),
        GuiShellAction::InsertIFeature(action) => owner.insert_ifeature_from_gui(action.clone()),
        GuiShellAction::RuledSurface(action) => owner.ruled_surface_from_gui(action.clone()),
        GuiShellAction::WorkAxis(action) => owner.work_axis_from_gui(*action),
        GuiShellAction::Ucs(action) => owner.ucs_from_gui(action.clone()),
        GuiShellAction::SketchCoordinateSystem(action) => {
            owner.sketch_coord_from_gui(action.clone())
        }
        GuiShellAction::SketchAcadImport(action) => {
            owner.sketch_acad_import_from_gui(action.clone())
        }
        GuiShellAction::WorkPoint(action) => owner.work_point_from_gui(action.clone()),
        GuiShellAction::WorkPlane(action) => owner.work_plane_from_gui(action.clone()),
        GuiShellAction::SpatialSketch(action) => owner.spatial_sketch_from_gui(action.clone()),
        GuiShellAction::ExtendSurface(action) => owner.extend_surface_from_gui(action.clone()),
        GuiShellAction::BoundaryPatch(action) => owner.boundary_patch_from_gui(action.clone()),
        GuiShellAction::Mirror(action) => owner.mirror_from_gui(action.clone()),
        GuiShellAction::AssemblyConstraint(action) => {
            owner.assembly_constraint_from_gui(action.clone())
        }
        GuiShellAction::AssemblyJoint(action) => owner.assembly_joint_from_gui((**action).clone()),
        GuiShellAction::AssemblyInPlace(action) => owner.assembly_in_place_from_gui(action.clone()),
        GuiShellAction::AssemblyMirror(action) => owner.assembly_mirror_from_gui(action.clone()),
        GuiShellAction::AssemblyPattern(action) => owner.assembly_pattern_from_gui(action.clone()),
        GuiShellAction::FitMeshFace(action) => owner.fit_mesh_face_from_gui(action.clone()),
        GuiShellAction::Simplify(action) => owner.simplify_from_gui(action.clone()),
        GuiShellAction::RectangularPattern(action) => {
            owner.rectangular_pattern_from_gui(action.clone())
        }
        GuiShellAction::CircularPattern(action) => owner.circular_pattern_from_gui(action.clone()),
        GuiShellAction::SketchDrivenPattern(action) => {
            owner.sketch_driven_pattern_from_gui(action.clone())
        }
        GuiShellAction::CopyObject(action) => owner.copy_object_from_gui(action.clone()),
        GuiShellAction::BendPart(action) => owner.bend_part_from_gui(action.clone()),
        GuiShellAction::FreeformBox(action) => owner.freeform_box_from_gui(action.clone()),
        GuiShellAction::FreeformSphere(action) => owner.freeform_sphere_from_gui(action.clone()),
        GuiShellAction::FreeformCylinder(action) => {
            owner.freeform_cylinder_from_gui(action.clone())
        }
        GuiShellAction::FreeformTorus(action) => owner.freeform_torus_from_gui(action.clone()),
        GuiShellAction::FreeformQuadball(action) => {
            owner.freeform_quadball_from_gui(action.clone())
        }
        GuiShellAction::FreeformPlane(action) => owner.freeform_plane_from_gui(action.clone()),
        GuiShellAction::FreeformFace(_) => Ok(false),
        GuiShellAction::FreeformThicken(action) => owner.freeform_thicken_from_gui(action.clone()),
        GuiShellAction::FreeformFlatten(action) => owner.freeform_flatten_from_gui(action.clone()),
        GuiShellAction::Freeform(action) => owner.freeform_from_gui(action.clone()),
        GuiShellAction::RepairBodies(action) => owner.repair_bodies_from_gui(action.clone()),
        GuiShellAction::Ipart(action) => owner.ipart_from_gui(action.clone()),
        GuiShellAction::ShapeGenerator(action) => owner.shape_generator_from_gui(action.clone()),
        GuiShellAction::FilletV2(action) => owner.fillet_v2_from_gui(action.clone()),
        GuiShellAction::ChamferV2(action) => owner.chamfer_v2_from_gui(action.clone()),
        GuiShellAction::ShellV2(action) => owner.shell_v2_from_gui(action.clone()),
        GuiShellAction::OpenFillet => Ok(false),
        GuiShellAction::OpenChamfer => Ok(false),
        GuiShellAction::OpenFilletEdit(_) => Ok(false),
        GuiShellAction::OpenChamferEdit(_) => Ok(false),
        GuiShellAction::PreviewFilletEdit(request) => owner.preview_fillet_edit(request),
        GuiShellAction::EditFilletRadius(request) => owner.commit_fillet_edit(request),
        GuiShellAction::PreviewChamferEdit(request) => owner.preview_chamfer_edit(request),
        GuiShellAction::EditChamferDistance(request) => owner.commit_chamfer_edit(request),
        GuiShellAction::LookAtSelection => Ok(false),
        GuiShellAction::PreviewFillet(request) => owner.preview_fillet_from_gui(request.as_ref()),
        GuiShellAction::CreateFillet(request) => owner.commit_fillet_from_gui(request),
        GuiShellAction::PreviewChamfer(request) => owner.preview_chamfer_from_gui(request.as_ref()),
        GuiShellAction::CreateChamfer(request) => owner.commit_chamfer_from_gui(request),
        GuiShellAction::OpenOffsetPlane => Ok(false),
        GuiShellAction::ValidateOffsetPlane { document, offset } => {
            owner.validate_offset_plane_from_gui(*document, offset)
        }
        GuiShellAction::CreateOffsetPlane {
            document,
            base,
            offset,
        } => owner.create_offset_plane_from_gui(*document, *base, offset),
        GuiShellAction::OpenExtrudeEdit(_) => Ok(false),
        GuiShellAction::PreviewExtrudeEdit(request) => owner.preview_extrusion_edit(request),
        GuiShellAction::EditExtrudeDistance(request) => owner.commit_extrusion_edit(request),
        GuiShellAction::PreviewExtrude(request) => {
            owner.extrusion_preview_from_gui(request.as_ref())
        }
        GuiShellAction::CommitExtrudeDraft(draft, body_name, keep_sketch) => {
            owner.commit_extrusion_draft(draft, body_name.as_deref(), *keep_sketch)
        }
        GuiShellAction::ValidateExtrudeDistance {
            document,
            distance,
            second_distance,
        } => owner.validate_extrusion_distance(*document, distance, second_distance.as_deref()),
        GuiShellAction::Extrude {
            document,
            sketch,
            profile,
            distance,
            direction,
            second_distance,
        } => owner.extrude_from_gui(
            *document,
            *sketch,
            *profile,
            distance,
            *direction,
            second_distance.as_deref(),
        ),
        GuiShellAction::ToggleSketchFormat(format) => owner.toggle_sketch_format_from_gui(
            crate::runtime::gui_dto_bridge::sketch_curve_format_from_gui(*format),
        ),
        GuiShellAction::SketchGeometryFormat(action) => {
            owner.apply_sketch_geometry_format_from_gui(action)
        }
        GuiShellAction::SketchPointsImport(action) => owner.sketch_points_import_from_gui(action),
        GuiShellAction::SetSketchEntityFormat(patch) => {
            owner.set_sketch_entity_format_from_gui(patch)
        }
        GuiShellAction::DeleteSketchSelection => owner.delete_sketch_selection_from_gui(),
        GuiShellAction::Dimension(action) => owner.dimension_tool_from_gui(action),
        GuiShellAction::PreviewSketchPattern(request) => owner.preview_sketch_pattern_from_gui(
            request
                .clone()
                .map(crate::runtime::gui_dto_bridge::rect_pattern_request_from_gui),
        ),
        GuiShellAction::SketchPatternPickMode(mode) => {
            owner.sketch_pattern_pick_mode_from_gui(mode.clone())
        }
        GuiShellAction::CreateSketchPattern(request) => owner.create_sketch_pattern_from_gui(
            crate::runtime::gui_dto_bridge::rect_pattern_request_from_gui(request.clone()),
        ),
        GuiShellAction::PreviewSketchPatternEdit { pattern, request } => owner
            .preview_sketch_pattern_edit_from_gui(
                *pattern,
                crate::runtime::gui_dto_bridge::rect_pattern_request_from_gui(request.clone()),
            ),
        GuiShellAction::EditSketchPattern { pattern, request } => owner
            .edit_sketch_pattern_from_gui(
                *pattern,
                crate::runtime::gui_dto_bridge::rect_pattern_request_from_gui(request.clone()),
            ),
        GuiShellAction::SketchMove(action) => owner.sketch_move_from_gui(*action),
        GuiShellAction::SketchCopy(action) => owner.sketch_copy_from_gui(*action),
        GuiShellAction::SketchRotate(action) => owner.sketch_rotate_from_gui(action.clone()),
        GuiShellAction::SketchScale(action) => owner.sketch_scale_from_gui(action.clone()),
        GuiShellAction::SketchStretch(action) => owner.sketch_stretch_from_gui(*action),
        GuiShellAction::SetPromptMode { id, mode } => owner.set_prompt_mode_from_gui(*id, *mode),
        GuiShellAction::SketchChamfer(action) => owner.sketch_chamfer_from_gui(action.clone()),
        GuiShellAction::SketchFillet(action) => owner.sketch_fillet_from_gui(action.clone()),
        GuiShellAction::SketchPolygon(action) => owner.sketch_polygon_from_gui(action.clone()),
        GuiShellAction::SketchEquationCurve(action) => {
            owner.sketch_equation_curve_from_gui(action.clone())
        }
        GuiShellAction::DismissSketchPlacementFailure => owner.dismiss_sketch_placement_failure(),
        GuiShellAction::SelectSketchHudField(index) => owner.select_sketch_hud_field(*index),
        GuiShellAction::SketchTrim(action) => owner.sketch_trim_from_gui(*action),
        GuiShellAction::SketchExtend(action) => owner.sketch_extend_from_gui(*action),
        GuiShellAction::SketchSplit(action) => owner.sketch_split_from_gui(*action),
        GuiShellAction::SketchOffset(action) => owner.sketch_offset_from_gui(*action),
        GuiShellAction::SketchProjectGeometry(action) => {
            owner.sketch_project_geometry_from_gui(*action)
        }
        GuiShellAction::SketchMirror(action) => owner.sketch_mirror_from_gui(*action),
        GuiShellAction::SketchCircularPattern(action) => owner.sketch_circ_pattern(action.clone()),
        GuiShellAction::SketchText(action) => owner.sketch_text_from_gui(action.clone()),
        GuiShellAction::SketchGeometryText(action) => {
            owner.sketch_geometry_text_from_gui(action.clone())
        }
        GuiShellAction::ConstrainSketch(choice) => owner.constrain_sketch_from_gui(*choice),
        GuiShellAction::PlaceSketchTool(tool) => owner.place_sketch_tool_from_gui(*tool),
        _ => unsupported(action),
    }
}
