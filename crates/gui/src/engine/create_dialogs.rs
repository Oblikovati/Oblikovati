// SPDX-License-Identifier: GPL-2.0-only
//! Bundled dockable dialogs for Part Create features to keep GuiFrameEngine modular.
use crate::{GuiCommandState, GuiShellAction, icons::GuiRibbonIcons};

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
    pub(super) surface_trim: crate::surface_trim_dialog::SurfaceTrimDialog,
    pub(super) grounded_point: crate::work_point::overlay::GroundedPointHud,
    pub(super) work_plane: crate::work_plane_dialog::WorkPlaneDialog,
    pub(super) extend_surface: crate::extend_surface_dialog::ExtendSurfaceDialog,
    pub(super) boundary_patch: crate::boundary_patch_dialog::BoundaryPatchDialog,
    pub(super) ruled_surface: crate::ruled_surface_dialog::RuledSurfaceDialog,
    pub(super) replace_face: crate::replace_face_dialog::ReplaceFaceDialog,
    pub(super) mirror: crate::mirror_dialog::MirrorDialog,
    pub(super) fit_mesh_face: crate::fit_mesh_face_dialog::FitMeshFaceDialog,
    pub(super) simplify: crate::simplify_dialog::SimplifyDialog,
    pub(super) rectangular_pattern: crate::rectangular_pattern_dialog::PartRectangularPatternDialog,
    pub(super) circular_pattern: crate::circular_pattern_dialog::CircularPatternDialog,
    pub(super) sketch_driven_pattern:
        crate::sketch_driven_pattern_dialog::SketchDrivenPatternDialog,
    pub(super) copy_object: crate::copy_object_dialog::CopyObjectDialog,
    pub(super) bend_part: crate::bend_part_dialog::BendPartDialog,
    pub(super) freeform_box: crate::freeform_box_dialog::FreeformBoxDialog,
    pub(super) repair_bodies: crate::repair_bodies_dialog::RepairBodiesDialog,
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
        self.surface_trim.register_dockable(registry)?;
        self.grounded_point.register_dockable(registry)?;
        self.extend_surface.register_dockable(registry)?;
        self.boundary_patch.register_dockable(registry)?;
        self.ruled_surface.register_dockable(registry)?;
        self.replace_face.register_dockable(registry)?;
        self.mirror.register_dockable(registry)?;
        self.fit_mesh_face.register_dockable(registry)?;
        self.simplify.register_dockable(registry)?;
        self.rectangular_pattern.register_dockable(registry)?;
        self.circular_pattern.register_dockable(registry)?;
        self.sketch_driven_pattern.register_dockable(registry)?;
        self.copy_object.register_dockable(registry)?;
        self.bend_part.register_dockable(registry)?;
        self.freeform_box.register_dockable(registry)?;
        self.repair_bodies.register_dockable(registry)?;
        self.ipart.register_dockable(registry)?;
        self.freeform_sphere.register_dockable(registry)?;
        self.freeform_cylinder.register_dockable(registry)?;
        self.freeform_torus.register_dockable(registry)?;
        self.freeform_quadball.register_dockable(registry)?;
        self.freeform_plane.register_dockable(registry)?;
        self.freeform_face.register_dockable(registry)?;
        self.freeform_edit_form.register_dockable(registry)?;
        self.freeform_add_distance.register_dockable(registry)?;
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
        self.surface_trim.synchronize(state, actions);
        self.mirror.synchronize(state, actions);
        self.fit_mesh_face.synchronize(state, actions);
        self.simplify.synchronize(state, actions);
        self.rectangular_pattern.synchronize(state, actions);
        self.circular_pattern.synchronize(state, actions);
        self.sketch_driven_pattern.synchronize(state, actions);
        self.copy_object.synchronize(state, actions);
        self.bend_part.synchronize(state, actions);
        self.repair_bodies.synchronize(state, actions);
        self.ipart.synchronize(state);
        self.sweep.synchronize(state, actions);
        self.loft.synchronize(state, actions);
        self.grounded_point.synchronize(state);
    }

    pub(super) fn status_prompt<'a>(&self, state: &'a GuiCommandState) -> Option<&'a str> {
        self.work_plane
            .status_prompt()
            .or_else(|| self.unwrap.status_prompt())
            .or_else(|| self.freeform_face.status_prompt())
            .or_else(|| state.ucs.status_prompt())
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
    }

    pub(super) fn open_surface_or_pattern(
        &mut self,
        state: &GuiCommandState,
        action: GuiShellAction,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match action {
            GuiShellAction::Mark(crate::GuiMarkAction::Open) => {
                self.mark.open(state, None, actions)
            }
            GuiShellAction::Mark(crate::GuiMarkAction::OpenEdit(feature)) => {
                self.mark.open(state, Some(feature), actions)
            }
            GuiShellAction::Finish(crate::GuiFinishAction::Open) => {
                self.finish.open(state, None, actions)
            }
            GuiShellAction::Finish(crate::GuiFinishAction::OpenEdit(feature)) => {
                self.finish.open(state, Some(feature), actions)
            }
            GuiShellAction::ExtendSurface(crate::GuiExtendSurfaceAction::Open) => {
                self.extend_surface.open(state, None, actions)
            }
            GuiShellAction::ExtendSurface(crate::GuiExtendSurfaceAction::OpenEdit(feature)) => {
                self.extend_surface.open(state, Some(feature), actions)
            }
            GuiShellAction::BoundaryPatch(crate::GuiBoundaryPatchAction::Open) => {
                self.boundary_patch.open(state, None, actions)
            }
            GuiShellAction::BoundaryPatch(crate::GuiBoundaryPatchAction::OpenEdit(feature)) => {
                self.boundary_patch.open(state, Some(feature), actions)
            }
            GuiShellAction::RuledSurface(crate::GuiRuledSurfaceAction::Open) => {
                self.ruled_surface.open(state, None, actions)
            }
            GuiShellAction::RuledSurface(crate::GuiRuledSurfaceAction::OpenEdit(feature)) => {
                self.ruled_surface.open(state, Some(feature), actions)
            }
            GuiShellAction::ReplaceFace(crate::GuiReplaceFaceAction::Open) => {
                self.replace_face.open(state, None, actions)
            }
            GuiShellAction::ReplaceFace(crate::GuiReplaceFaceAction::OpenEdit(feature)) => {
                self.replace_face.open(state, Some(feature), actions)
            }
            GuiShellAction::Mirror(crate::GuiMirrorAction::Open) => {
                self.mirror.open(state, None, actions)
            }
            GuiShellAction::Mirror(crate::GuiMirrorAction::OpenEdit(feature)) => {
                self.mirror.open(state, Some(feature), actions)
            }
            GuiShellAction::FitMeshFace(action) => {
                self.fit_mesh_face
                    .handle_open_action(state, action, actions);
            }
            GuiShellAction::Simplify(crate::GuiSimplifyAction::Open) => {
                self.simplify.open(state, None, actions);
            }
            GuiShellAction::Simplify(crate::GuiSimplifyAction::OpenEdit(feature)) => {
                self.simplify.open(state, Some(feature), actions);
            }
            GuiShellAction::RectangularPattern(crate::GuiRectangularPatternAction::Open) => {
                self.rectangular_pattern.open(state, None, actions)
            }
            GuiShellAction::RectangularPattern(crate::GuiRectangularPatternAction::OpenEdit(
                feature,
            )) => self.rectangular_pattern.open(state, Some(feature), actions),
            GuiShellAction::CircularPattern(crate::GuiCircularPatternAction::Open) => {
                self.circular_pattern.open(state, None, actions)
            }
            GuiShellAction::CircularPattern(crate::GuiCircularPatternAction::OpenEdit(feature)) => {
                self.circular_pattern.open(state, Some(feature), actions)
            }
            GuiShellAction::SketchDrivenPattern(crate::GuiSketchDrivenPatternAction::Open) => {
                self.sketch_driven_pattern.open(state, None, actions)
            }
            GuiShellAction::SketchDrivenPattern(crate::GuiSketchDrivenPatternAction::OpenEdit(
                feature,
            )) => self
                .sketch_driven_pattern
                .open(state, Some(feature), actions),
            GuiShellAction::CopyObject(crate::GuiCopyObjectAction::Open) => {
                self.copy_object.open(state, None, actions);
            }
            GuiShellAction::CopyObject(crate::GuiCopyObjectAction::OpenRedefine(feature)) => {
                self.copy_object.open(state, Some(feature), actions);
            }
            GuiShellAction::BendPart(crate::GuiBendPartAction::Open) => {
                self.bend_part.open(state, None, actions);
            }
            GuiShellAction::BendPart(crate::GuiBendPartAction::OpenEdit(feature)) => {
                self.bend_part.open(state, Some(feature), actions);
            }
            GuiShellAction::Ipart(crate::GuiIpartAction::Open) => {
                self.ipart.open(state);
            }
            GuiShellAction::Revolve(crate::GuiRevolveAction::Open) => {
                self.revolve.open(state, None)
            }
            GuiShellAction::Revolve(crate::GuiRevolveAction::OpenEdit(f)) => {
                self.revolve.open(state, Some(f))
            }
            GuiShellAction::Coil(crate::GuiCoilAction::Open) => self.coil.open(state, None),
            GuiShellAction::Coil(crate::GuiCoilAction::OpenEdit(f)) => {
                self.coil.open(state, Some(f))
            }
            GuiShellAction::Emboss(crate::GuiEmbossAction::Open) => self.emboss.open(state, None),
            GuiShellAction::Emboss(crate::GuiEmbossAction::OpenEdit(f)) => {
                self.emboss.open(state, Some(f))
            }
            GuiShellAction::ContentCenterFeature(crate::GuiContentCenterAction::Open) => {
                self.content_center_feature.open(state, actions)
            }
            GuiShellAction::Derive(crate::GuiDeriveAction::Open) => {
                self.derive.open(state, None, actions)
            }
            GuiShellAction::Derive(crate::GuiDeriveAction::OpenEdit(f)) => {
                self.derive.open(state, Some(f), actions)
            }
            GuiShellAction::Rib(crate::GuiRibAction::Open) => self.rib.open(state, None),
            GuiShellAction::Rib(crate::GuiRibAction::OpenEdit(f)) => self.rib.open(state, Some(f)),
            GuiShellAction::Decal(crate::GuiDecalAction::Open) => self.decal.open(state, None),
            GuiShellAction::Decal(crate::GuiDecalAction::OpenEdit(f)) => {
                self.decal.open(state, Some(f))
            }
            GuiShellAction::Import(crate::GuiImportAction::Open) => {
                self.import.open(state, None, actions)
            }
            GuiShellAction::Import(crate::GuiImportAction::OpenEdit(f)) => {
                self.import.open(state, Some(f), actions)
            }
            GuiShellAction::Unwrap(crate::GuiUnwrapAction::Open) => self.unwrap.open(state, None),
            GuiShellAction::Unwrap(crate::GuiUnwrapAction::OpenEdit(f)) => {
                self.unwrap.open(state, Some(f))
            }
            GuiShellAction::Sweep(crate::GuiSweepAction::Open) => self.sweep.open(state, None),
            GuiShellAction::Sweep(crate::GuiSweepAction::OpenEdit(f)) => {
                self.sweep.open(state, Some(f))
            }
            GuiShellAction::Loft(crate::GuiLoftAction::Open) => {
                self.loft.open(state, None, actions)
            }
            GuiShellAction::Loft(crate::GuiLoftAction::OpenEdit(f)) => {
                self.loft.open(state, Some(f), actions)
            }
            GuiShellAction::Thread(crate::GuiThreadAction::Open) => {
                self.thread.open(state, None, actions)
            }
            GuiShellAction::Thread(crate::GuiThreadAction::OpenEdit(f)) => {
                self.thread.open(state, Some(f), actions)
            }
            GuiShellAction::Stitch(crate::GuiStitchAction::Open) => {
                self.stitch.open(state, None, actions)
            }
            GuiShellAction::Stitch(crate::GuiStitchAction::OpenEdit(f)) => {
                self.stitch.open(state, Some(f), actions)
            }
            GuiShellAction::SurfaceTrim(crate::GuiSurfaceTrimAction::Open) => {
                self.surface_trim.open(state, None, actions)
            }
            GuiShellAction::SurfaceTrim(crate::GuiSurfaceTrimAction::OpenEdit(f)) => {
                self.surface_trim.open(state, Some(f), actions)
            }
            GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open) => {
                self.freeform_sphere.close(actions);
                self.freeform_box.open(state, actions)
            }
            GuiShellAction::FreeformCylinder(crate::GuiFreeformCylinderAction::Open) => {
                self.freeform_cylinder.open(state, actions)
            }
            GuiShellAction::FreeformTorus(crate::GuiFreeformTorusAction::Open) => {
                self.freeform_torus.open(state, actions)
            }
            GuiShellAction::FreeformQuadball(crate::GuiFreeformQuadballAction::Open) => {
                self.freeform_quadball.open(state, actions)
            }
            GuiShellAction::FreeformPlane(crate::GuiFreeformPlaneAction::Open) => {
                self.freeform_plane.open(state, actions)
            }
            GuiShellAction::FreeformFace(crate::GuiFreeformFaceAction::Open) => {
                self.freeform_face.open(state)
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenEditForm) => {
                self.freeform_edit_form.open(state, actions)
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::AddDistance(
                crate::GuiFreeformAddDistanceAction::Open,
            )) => self.freeform_add_distance.open(state, actions),
            GuiShellAction::IMate(crate::GuiIMateAction::Open) => {
                self.imate.open(state, None, actions)
            }
            GuiShellAction::IMate(crate::GuiIMateAction::OpenEdit(feature)) => {
                self.imate.open(state, Some(feature), actions)
            }
            GuiShellAction::RepairBodies(crate::GuiRepairBodiesAction::Open) => {
                self.repair_bodies.open(state, actions)
            }
            GuiShellAction::ExportObjects(crate::GuiExportObjectsAction::Open) => {
                self.export_objects.open(state, actions)
            }
            GuiShellAction::ExtractIFeature(crate::GuiExtractIFeatureAction::Open) => {
                self.extract_ifeature.open(state, actions)
            }
            GuiShellAction::FreeformSphere(crate::GuiFreeformSphereAction::Open) => {
                self.freeform_box.close(actions);
                self.freeform_sphere.open(state, actions)
            }
            GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::Open) => {
                self.insert_ifeature.open(state, actions)
            }
            _ => {}
        }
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
        self.surface_trim.close(actions);
        self.mirror.close(actions);
        self.fit_mesh_face.close(actions);
        self.simplify.close(actions);
        self.rectangular_pattern.close(actions);
        self.circular_pattern.close(actions);
        self.sketch_driven_pattern.close(actions);
        self.copy_object.close(actions);
        self.bend_part.close(actions);
        self.freeform_box.close(actions);
        self.repair_bodies.close(actions);
        self.ipart.close();
        self.freeform_sphere.close(actions);
        self.freeform_cylinder.close(actions);
        self.freeform_torus.close(actions);
        self.freeform_quadball.close(actions);
        self.freeform_plane.close(actions);
        self.freeform_face.close(actions);
        self.freeform_edit_form.close(actions);
        self.freeform_add_distance.close(actions);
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
        self.grounded_point.panel(ui, commands, area, selected);
        self.extend_surface.panel(ui, commands, ctx, selected);
        self.boundary_patch.panel(ui, commands, ctx, selected);
        self.ruled_surface
            .panel(ui, commands, (area, icons, picked_axis), selected);
        self.replace_face.panel(ui, commands, ctx, selected);
        self.mirror.panel(ui, commands, ctx, selected);
        self.fit_mesh_face.panel(ui, commands, ctx, selected);
        self.simplify.panel(ui, commands, ctx, selected);
        self.rectangular_pattern.panel(ui, commands, ctx, selected);
        self.circular_pattern.panel(ui, commands, ctx, selected);
        self.sketch_driven_pattern
            .panel(ui, commands, ctx, selected);
        self.copy_object.panel(ui, commands, ctx, selected);
        self.bend_part.panel(ui, commands, ctx, selected);
        self.freeform_box.panel(ui, commands, ctx, selected);
        self.repair_bodies.panel(ui, commands, area, selected);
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
    }
}
