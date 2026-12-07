// SPDX-License-Identifier: GPL-2.0-only
//! Bundled dockable dialogs for Part Create features to keep GuiFrameEngine modular.
use crate::{GuiCommandState, GuiShellAction, icons::GuiRibbonIcons};

#[path = "create_dialogs_open.rs"]
mod open;

#[derive(Default)]
pub(super) struct CreateFeatureDialogs {
    pub(super) revolve: crate::revolve_dialog::RevolveDialog,
    pub(super) sweep: crate::sweep_dialog::SweepDialog,
    pub(super) loft: crate::loft_dialog::LoftDialog,
    pub(super) coil: crate::coil_dialog::CoilDialog,
    pub(super) emboss: crate::emboss_dialog::EmbossDialog,
    pub(super) content_center_feature: crate::content_center_dialog::ContentCenterFeatureDialog,
    pub(super) derive: crate::derive_dialog::DeriveDialog,
    pub(super) rib: crate::rib_dialog::RibDialog,
    pub(super) decal: crate::decal_dialog::DecalDialog,
    pub(super) import: crate::import_dialog::ImportDialog,
    pub(super) unwrap: crate::unwrap_dialog::UnwrapDialog,
    pub(super) thread: crate::thread_dialog::ThreadDialog,
    pub(super) mark: crate::mark_dialog::MarkDialog,
    pub(super) finish: crate::finish_dialog::FinishDialog,
    pub(super) imate: crate::imate_dialog::IMateDialog,
    pub(super) export_objects: crate::export_objects_dialog::ExportObjectsDialog,
    pub(super) extract_ifeature: crate::extract_ifeature_dialog::ExtractIFeatureDialog,
    pub(super) insert_ifeature: crate::insert_ifeature_dialog::InsertIFeatureDialog,
    pub(super) stitch: crate::stitch_dialog::StitchDialog,
    pub(super) sculpt: crate::sculpt_dialog::SculptDialog,
    pub(super) surface_trim: crate::surface_trim_dialog::SurfaceTrimDialog,
    pub(super) surfacing_properties:
        crate::surfacing_pick_filter::tool_dialog::SurfacingPropertiesPanel,
    pub(super) grounded_point: crate::work_point::overlay::GroundedPointHud,
    pub(super) work_plane: crate::work_plane_dialog::WorkPlaneDialog,
    pub(super) extend_surface: crate::extend_surface_dialog::ExtendSurfaceDialog,
    pub(super) boundary_patch: crate::boundary_patch_dialog::BoundaryPatchDialog,
    pub(super) ruled_surface: crate::ruled_surface_dialog::RuledSurfaceDialog,
    pub(super) replace_face: crate::replace_face_dialog::ReplaceFaceDialog,
    pub(super) mirror: crate::mirror_dialog::MirrorDialog,
    pub(super) assembly_constraint: crate::assembly_constraint_dialog::AssemblyConstraintDialog,
    pub(super) assembly_joint: crate::assembly_joint_dialog::AssemblyJointDialog,
    pub(super) assembly_mirror: crate::assembly_mirror_dialog::AssemblyMirrorDialog,
    pub(super) assembly_pattern: crate::assembly_pattern_dialog::AssemblyPatternDialog,
    pub(super) fit_mesh_face: crate::fit_mesh_face_dialog::FitMeshFaceDialog,
    pub(super) simplify: crate::simplify_dialog::SimplifyDialog,
    pub(super) rectangular_pattern: crate::rectangular_pattern_dialog::PartRectangularPatternDialog,
    pub(super) circular_pattern: crate::circular_pattern_dialog::CircularPatternDialog,
    pub(super) sketch_driven_pattern:
        crate::sketch_driven_pattern_dialog::SketchDrivenPatternDialog,
    pub(super) copy_components: crate::copy_components_dialog::CopyComponentsDialog,
    pub(super) copy_object: crate::copy_object_dialog::CopyObjectDialog,
    pub(super) bend_part: crate::bend_part_dialog::BendPartDialog,
    pub(super) freeform_box: crate::freeform_box_dialog::FreeformBoxDialog,
    pub(super) repair_bodies: crate::repair_bodies_dialog::RepairBodiesDialog,
    pub(super) assembly_bom: crate::assembly_bom_dialog::AssemblyBomDialog,
    pub(super) assembly_in_place: crate::assembly_in_place_dialog::AssemblyInPlaceDialog,
    pub(super) occurrence_properties:
        crate::assembly_in_place_dialog::properties_dialog::OccurrencePropertiesDialog,
    pub(super) ipart: crate::ipart_dialog::IpartDialog,
    pub(super) freeform_sphere: crate::freeform_sphere_dialog::FreeformSphereDialog,
    pub(super) freeform_cylinder: crate::freeform_cylinder_dialog::FreeformCylinderDialog,
    pub(super) freeform_torus: crate::freeform_torus_dialog::FreeformTorusDialog,
    pub(super) freeform_quadball: crate::freeform_quadball_dialog::FreeformQuadballDialog,
    pub(super) freeform_plane: crate::freeform_plane_dialog::FreeformPlaneDialog,
    pub(super) freeform_face: crate::freeform_face_dialog::FreeformFaceDialog,
    pub(super) freeform_edit_form: crate::freeform_edit_form_dialog::FreeformEditFormDialog,
    pub(super) freeform_add_distance:
        crate::freeform_add_distance_dialog::FreeformAddDistanceDialog,
    pub(super) freeform_crease: crate::freeform_crease_dialog::FreeformCreaseDialog,
    pub(super) freeform_thicken: crate::freeform_thicken_dialog::FreeformThickenDialog,
    pub(super) freeform_bridge: crate::freeform_bridge_dialog::FreeformBridgeDialog,
    pub(super) freeform_convert: crate::freeform_convert_dialog::FreeformConvertDialog,
    pub(super) freeform_merge_edges: crate::freeform_merge_edges_dialog::FreeformMergeEdgesDialog,
    pub(super) freeform_insert_edge: crate::freeform_insert_edge_dialog::FreeformInsertEdgeDialog,
    pub(super) freeform_symmetry: crate::freeform_symmetry_dialog::FreeformSymmetryDialog,
    pub(super) freeform_flatten: crate::freeform_flatten_dialog::FreeformFlattenDialog,
    pub(super) freeform_subdivide: crate::freeform_subdivide_dialog::FreeformSubdivideDialog,
    pub(super) freeform_match_edge: crate::freeform_match_edge_dialog::FreeformMatchEdgeDialog,
    pub(super) freeform_weld_vertices:
        crate::freeform_weld_vertices_dialog::FreeformWeldVerticesDialog,
    pub(super) freeform_make_uniform:
        crate::freeform_make_uniform_dialog::FreeformMakeUniformDialog,
    pub(super) freeform_align: crate::freeform_align_dialog::FreeformAlignDialog,
    pub(super) freeform_mirror: crate::freeform_mirror_dialog::FreeformMirrorDialog,
    pub(super) shape_generator: crate::shape_generator::ShapeGeneratorDialogs,
    pub(super) helical_curve: crate::helical_curve_dialog::HelicalCurveDialog,
    pub(super) sketch_points_import: crate::sketch::points_import_dialog::SketchPointsImportDialog,
    pub(super) section_view: crate::application::section_view::SectionViewUi,
    pub(super) sketch_acad_import: crate::sketch::acad_import::dialog::SketchAcadImportDialog,
}

impl CreateFeatureDialogs {
    pub(super) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.sweep.register_dockable(registry)?;
        self.revolve.register_dockable(registry)?;
        self.coil.register_dockable(registry)?;
        self.emboss.register_dockable(registry)?;
        self.content_center_feature.register_dockable(registry)?;
        self.derive.register_dockable(registry)?;
        self.rib.register_dockable(registry)?;
        self.decal.register_dockable(registry)?;
        self.import.register_dockable(registry)?;
        self.unwrap.register_dockable(registry)?;
        self.thread.register_dockable(registry)?;
        self.mark.register_dockable(registry)?;
        self.finish.register_dockable(registry)?;
        self.imate.register_dockable(registry)?;
        self.export_objects.register_dockable(registry)?;
        self.extract_ifeature.register_dockable(registry)?;
        self.insert_ifeature.register_dockable(registry)?;
        self.stitch.register_dockable(registry)?;
        self.sculpt.register_dockable(registry)?;
        self.surface_trim.register_dockable(registry)?;
        self.surfacing_properties.register_dockable(registry)?;
        self.grounded_point.register_dockable(registry)?;
        self.extend_surface.register_dockable(registry)?;
        self.boundary_patch.register_dockable(registry)?;
        self.ruled_surface.register_dockable(registry)?;
        self.replace_face.register_dockable(registry)?;
        self.mirror.register_dockable(registry)?;
        self.assembly_constraint.register_dockable(registry)?;
        self.assembly_joint.register_dockable(registry)?;
        self.assembly_mirror.register_dockable(registry)?;
        self.assembly_pattern.register_dockable(registry)?;
        self.fit_mesh_face.register_dockable(registry)?;
        self.simplify.register_dockable(registry)?;
        self.rectangular_pattern.register_dockable(registry)?;
        self.circular_pattern.register_dockable(registry)?;
        self.sketch_driven_pattern.register_dockable(registry)?;
        self.copy_components.register_dockable(registry)?;
        self.copy_object.register_dockable(registry)?;
        self.bend_part.register_dockable(registry)?;
        self.freeform_box.register_dockable(registry)?;
        self.repair_bodies.register_dockable(registry)?;
        self.assembly_bom.register_dockable(registry)?;
        self.assembly_in_place.register_dockable(registry)?;
        self.occurrence_properties.register_dockable(registry)?;
        self.ipart.register_dockable(registry)?;
        self.freeform_sphere.register_dockable(registry)?;
        self.freeform_cylinder.register_dockable(registry)?;
        self.freeform_torus.register_dockable(registry)?;
        self.freeform_quadball.register_dockable(registry)?;
        self.freeform_plane.register_dockable(registry)?;
        self.freeform_face.register_dockable(registry)?;
        self.freeform_edit_form.register_dockable(registry)?;
        self.freeform_add_distance.register_dockable(registry)?;
        self.freeform_crease.register_dockable(registry)?;
        self.freeform_thicken.register_dockable(registry)?;
        self.freeform_bridge.register_dockable(registry)?;
        self.freeform_convert.register_dockable(registry)?;
        self.freeform_merge_edges.register_dockable(registry)?;
        self.freeform_insert_edge.register_dockable(registry)?;
        self.freeform_symmetry.register_dockable(registry)?;
        self.freeform_flatten.register_dockable(registry)?;
        self.freeform_subdivide.register_dockable(registry)?;
        self.freeform_match_edge.register_dockable(registry)?;
        self.freeform_weld_vertices.register_dockable(registry)?;
        self.freeform_make_uniform.register_dockable(registry)?;
        self.freeform_align.register_dockable(registry)?;
        self.freeform_mirror.register_dockable(registry)?;
        self.shape_generator.register_dockables(registry)?;
        self.helical_curve.register_dockable(registry)?;
        self.loft.register_dockable(registry)
    }

    pub(super) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.revolve.synchronize(state, actions);
        self.coil.synchronize(state, actions);
        self.emboss.synchronize(state, actions);
        self.content_center_feature.synchronize(state, actions);
        self.derive.synchronize(state, actions);
        self.rib.synchronize(state, actions);
        self.decal.synchronize(state, actions);
        self.import.synchronize(state, actions);
        self.unwrap.synchronize(state, actions);
        self.thread.synchronize(state, actions);
        self.mark.synchronize(state, actions);
        self.finish.synchronize(state, actions);
        self.imate.synchronize(state, actions);
        self.export_objects.synchronize(state, actions);
        self.extract_ifeature.synchronize(state, actions);
        self.insert_ifeature.synchronize(state, actions);
        self.extend_surface.synchronize(state, actions);
        self.boundary_patch.synchronize(state, actions);
        self.ruled_surface.synchronize(state, actions);
        self.replace_face.synchronize(state, actions);
        self.stitch.synchronize(state, actions);
        self.sculpt.synchronize(state, actions);
        self.surface_trim.synchronize(state, actions);
        self.surfacing_properties.synchronize(state);
        self.mirror.synchronize(state, actions);
        self.fit_mesh_face.synchronize(state, actions);
        self.simplify.synchronize(state, actions);
        self.rectangular_pattern.synchronize(state, actions);
        self.circular_pattern.synchronize(state, actions);
        self.sketch_driven_pattern.synchronize(state, actions);
        self.copy_components.synchronize(state);
        self.copy_object.synchronize(state, actions);
        self.bend_part.synchronize(state, actions);
        self.repair_bodies.synchronize(state, actions);
        self.ipart.synchronize(state);
        self.sweep.synchronize(state, actions);
        self.loft.synchronize(state, actions);
        self.freeform_symmetry.synchronize(state, actions);
        self.freeform_mirror.synchronize(state, actions);
        self.shape_generator.synchronize(state, actions);
        self.grounded_point.synchronize(state);
        self.freeform_edit_form.synchronize(state);
        self.helical_curve.synchronize(state, actions);
    }

    pub(super) fn status_prompt<'a>(&self, state: &'a GuiCommandState) -> Option<&'a str> {
        self.work_plane
            .status_prompt()
            .or_else(|| self.unwrap.status_prompt())
            .or_else(|| self.freeform_face.status_prompt())
            .or_else(|| self.freeform_edit_form.status_prompt())
            .or_else(|| self.freeform_crease.status_prompt())
            .or_else(|| self.freeform_bridge.status_prompt())
            .or_else(|| self.freeform_merge_edges.status_prompt())
            .or_else(|| self.freeform_symmetry.status_prompt())
            .or_else(|| self.freeform_flatten.status_prompt(state))
            .or_else(|| self.freeform_subdivide.status_prompt())
            .or_else(|| self.freeform_match_edge.status_prompt(state))
            .or_else(|| self.freeform_weld_vertices.status_prompt())
            .or_else(|| self.freeform_make_uniform.status_prompt())
            .or_else(|| self.freeform_align.status_prompt())
            .or_else(|| self.freeform_mirror.status_prompt())
            .or_else(|| self.assembly_constraint.status_prompt(state))
            .or_else(|| self.assembly_joint.status_prompt(state))
            .or_else(|| self.assembly_mirror.status_prompt())
            .or_else(|| self.assembly_pattern.status_prompt())
            .or_else(|| crate::surfacing_pick_filter::tool_dialog::status_prompt(state))
            .or_else(|| state.ucs.status_prompt())
            .or_else(|| state.sketch_coordinate_system.status_prompt())
            .or_else(|| state.section_view.status_prompt())
            .or_else(|| {
                state
                    .repair_environment
                    .as_ref()
                    .and_then(|env| env.status_prompt.as_deref())
            })
    }

    pub(super) fn take_sketch_plane_request(&mut self) -> bool {
        self.revolve.take_sketch_plane_request()
            || self.coil.take_sketch_plane_request()
            || self.emboss.take_sketch_plane_request()
    }

    pub(super) fn is_opening(&self) -> bool {
        self.derive.is_opening()
            || self.import.is_opening()
            || self.extract_ifeature.is_opening()
            || self.insert_ifeature.is_opening()
            || self.helical_curve.is_opening()
            || self.sketch_acad_import.is_opening()
            || self.sketch_points_import.is_opening()
    }

    pub(super) fn close_all(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.revolve.close(actions);
        self.coil.close(actions);
        self.emboss.close(actions);
        self.content_center_feature.close(actions);
        self.derive.close(actions);
        self.rib.close(actions);
        self.decal.close(actions);
        self.import.close(actions);
        self.unwrap.close(actions);
        self.sweep.close(actions);
        self.loft.close(actions);
        self.thread.close(actions);
        self.mark.close(actions);
        self.finish.close(actions);
        self.imate.close(actions);
        self.export_objects.close(actions);
        self.extract_ifeature.close(actions);
        self.insert_ifeature.close(actions);
        self.extend_surface.close(actions);
        self.boundary_patch.close(actions);
        self.ruled_surface.close(actions);
        self.replace_face.close(actions);
        self.stitch.close(actions);
        self.sculpt.close(actions);
        self.surface_trim.close(actions);
        self.surfacing_properties.close(actions);
        self.mirror.close(actions);
        self.assembly_mirror.close(actions);
        self.assembly_pattern.close(actions);
        self.fit_mesh_face.close(actions);
        self.simplify.close(actions);
        self.rectangular_pattern.close(actions);
        self.circular_pattern.close(actions);
        self.sketch_driven_pattern.close(actions);
        self.copy_components.close(actions);
        self.copy_object.close(actions);
        self.bend_part.close(actions);
        self.freeform_box.close(actions);
        self.repair_bodies.close(actions);
        self.assembly_bom.close();
        self.assembly_in_place.close();
        self.occurrence_properties.close();
        self.ipart.close();
        self.freeform_sphere.close(actions);
        self.freeform_cylinder.close(actions);
        self.freeform_torus.close(actions);
        self.freeform_quadball.close(actions);
        self.freeform_plane.close(actions);
        self.freeform_face.close(actions);
        self.freeform_edit_form.close(actions);
        self.freeform_add_distance.close(actions);
        self.freeform_crease.close(actions);
        self.freeform_thicken.close(actions);
        self.freeform_bridge.close(actions);
        self.freeform_convert.close(actions);
        self.freeform_merge_edges.close(actions);
        self.freeform_insert_edge.close(actions);
        self.freeform_symmetry.close(actions);
        self.freeform_flatten.close(actions);
        self.freeform_subdivide.close(actions);
        self.freeform_match_edge.close(actions);
        self.freeform_weld_vertices.close(actions);
        self.freeform_make_uniform.close(actions);
        self.freeform_align.close(actions);
        self.freeform_mirror.close(actions);
        self.shape_generator.close(actions);
        self.helical_curve.close(actions);
        self.sketch_acad_import.close();
        self.sketch_points_import.close();
    }
    pub(super) fn draw(
        &mut self,
        ui: &imgui::Ui,
        commands: &GuiCommandState,
        (area, icons, parameters, picked_axis): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
            &mut crate::parameters::GuiParameterEditor,
            Option<oblikovati_model::feature::work_axis::WorkAxisReference>,
        ),
        selected: &mut Vec<GuiShellAction>,
    ) {
        self.revolve
            .panel(ui, commands, (area, icons, parameters), selected);
        self.sweep.panel(ui, commands, (area, icons), selected);
        self.loft.panel(ui, commands, area, selected);
        self.coil
            .panel(ui, commands, (area, icons, picked_axis), selected);
        self.emboss.panel(ui, commands, (area, icons), selected);
        self.content_center_feature
            .panel(ui, commands, area, selected);
        self.derive.panel(ui, commands, (area, icons), selected);
        self.rib.panel(ui, commands, (area, icons), selected);
        self.decal.panel(ui, commands, (area, icons), selected);
        self.import.panel(ui, commands, (area, icons), selected);
        self.unwrap.panel(ui, commands, (area, icons), selected);
        self.thread.panel(ui, commands, (area, icons), selected);
        self.mark.panel(ui, commands, (area, icons), selected);
        self.finish.panel(ui, commands, (area, icons), selected);
        self.imate.panel(ui, commands, (area, icons), selected);
        let ctx = (area, icons);
        self.export_objects.panel(ui, commands, ctx, selected);
        self.extract_ifeature.panel(ui, commands, ctx, selected);
        self.insert_ifeature.panel(ui, commands, ctx, selected);
        self.stitch.panel(ui, commands, ctx, selected);
        self.sculpt.panel(ui, commands, area, selected);
        self.grounded_point.panel(ui, commands, area, selected);
        self.extend_surface.panel(ui, commands, ctx, selected);
        self.boundary_patch.panel(ui, commands, ctx, selected);
        self.ruled_surface
            .panel(ui, commands, (area, icons, picked_axis), selected);
        self.replace_face.panel(ui, commands, ctx, selected);
        self.mirror.panel(ui, commands, ctx, selected);
        self.assembly_constraint.panel(ui, commands, area, selected);
        self.assembly_joint.panel(ui, commands, area, selected);
        self.assembly_mirror.panel(ui, commands, area, selected);
        self.assembly_pattern.panel(ui, commands, area, selected);
        self.fit_mesh_face.panel(ui, commands, ctx, selected);
        self.simplify.panel(ui, commands, ctx, selected);
        self.rectangular_pattern.panel(ui, commands, ctx, selected);
        self.circular_pattern.panel(ui, commands, ctx, selected);
        self.sketch_driven_pattern
            .panel(ui, commands, ctx, selected);
        self.copy_components.panel(ui, commands, selected);
        self.copy_object.panel(ui, commands, ctx, selected);
        self.bend_part.panel(ui, commands, ctx, selected);
        self.freeform_box.panel(ui, commands, ctx, selected);
        self.repair_bodies.panel(ui, commands, area, selected);
        self.assembly_bom.panel(ui, commands, area, selected);
        self.assembly_in_place.panel(ui, commands, area, selected);
        self.occurrence_properties
            .panel(ui, commands, area, selected);
        self.ipart.panel(ui, commands, area, selected);
        self.freeform_sphere.panel(ui, commands, ctx, selected);
        self.freeform_cylinder.panel(ui, commands, ctx, selected);
        self.freeform_torus.panel(ui, commands, ctx, selected);
        self.freeform_quadball.panel(ui, commands, ctx, selected);
        self.freeform_plane.panel(ui, commands, ctx, selected);
        self.freeform_face.panel(ui, commands, ctx, selected);
        self.freeform_edit_form.panel(ui, commands, ctx, selected);
        self.freeform_add_distance
            .panel(ui, commands, ctx, selected);
        self.freeform_crease.panel(ui, commands, ctx, selected);
        self.freeform_thicken.panel(ui, commands, ctx, selected);
        self.freeform_bridge.panel(ui, commands, ctx, selected);
        self.freeform_convert.panel(ui, commands, ctx, selected);
        self.freeform_merge_edges.panel(ui, commands, ctx, selected);
        self.freeform_insert_edge.panel(ui, commands, ctx, selected);
        self.freeform_symmetry.panel(ui, commands, ctx, selected);
        self.freeform_flatten.panel(ui, commands, ctx, selected);
        self.freeform_subdivide.panel(ui, commands, ctx, selected);
        self.freeform_match_edge.panel(ui, commands, ctx, selected);
        self.freeform_weld_vertices
            .panel(ui, commands, ctx, selected);
        self.freeform_make_uniform
            .panel(ui, commands, ctx, selected);
        self.freeform_align.panel(ui, commands, ctx, selected);
        self.freeform_mirror.panel(ui, commands, ctx, selected);
        self.shape_generator.panel(ui, commands, ctx.0, selected);
        self.helical_curve.panel(ui, commands, ctx.0, selected);
        self.sketch_points_import.draw(ui, commands, selected);
        self.section_view.draw(ui, commands, selected);
        self.sketch_acad_import.draw(ui, commands, selected);
    }

    pub(super) fn draw_viewport_overlays(
        &mut self,
        ui: &imgui::Ui,
        request: &crate::GuiFrameRequest,
        view: &mut crate::application::workspace_layout::browser_view::BrowserView,
    ) {
        if let Some(row) = self.assembly_mirror.take_origin_highlight() {
            view.highlight_origin_row(row);
        }
        let mut extra = self.assembly_pattern.highlighted_origin_rows();
        extra.extend(
            crate::browser_assembly_relationships::highlighted_origin_rows(&request.commands),
        );
        if let Some(plane) = request
            .commands
            .spatial_line
            .as_ref()
            .and_then(|s| s.parallel_highlighted_plane)
        {
            let row = match plane {
                crate::GuiOriginPlaneKind::Yz => 0,
                crate::GuiOriginPlaneKind::Xz => 1,
                crate::GuiOriginPlaneKind::Xy => 2,
            };
            view.open_branch(
                crate::application::workspace_layout::browser_view::BrowserBranch::Origin,
            );
            extra.push(row);
        }
        view.extra_origin_highlights = extra;
        if self.assembly_pattern.is_open() {
            crate::assembly_pattern_dialog::draw_viewport_overlay(ui, request);
        }
    }
}
