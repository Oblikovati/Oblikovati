// SPDX-License-Identifier: GPL-2.0-only
//! Action dispatch for opening Create, Surface, Pattern, Author, and Freeform feature dialogs.
use super::CreateFeatureDialogs;
use crate::{GuiCommandState, GuiShellAction};

impl CreateFeatureDialogs {
    pub(in crate::engine) fn open_surface_or_pattern(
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
            GuiShellAction::AssemblyMirror(crate::GuiAssemblyMirrorAction::Open) => {
                self.assembly_mirror.open(state, actions)
            }
            GuiShellAction::AssemblyPattern(crate::GuiAssemblyPatternAction::Open) => {
                self.assembly_pattern.open(state, None, actions)
            }
            GuiShellAction::AssemblyPattern(crate::GuiAssemblyPatternAction::OpenEdit(id)) => {
                self.assembly_pattern.open(state, Some(id), actions)
            }
            GuiShellAction::AssemblyPattern(crate::GuiAssemblyPatternAction::PickOriginAxis(
                axis,
            )) => self
                .assembly_pattern
                .handle_origin_pick(crate::GuiAssemblyPatternOriginPick::Axis(axis), actions),
            GuiShellAction::AssemblyPattern(crate::GuiAssemblyPatternAction::PickOriginCenter) => {
                self.assembly_pattern
                    .handle_origin_pick(crate::GuiAssemblyPatternOriginPick::CenterPoint, actions)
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
            GuiShellAction::OpenAssemblyBom => {
                self.assembly_bom.open(state);
            }
            GuiShellAction::AssemblyInPlace(crate::GuiAssemblyInPlaceAction::Open) => {
                self.assembly_in_place.open(state);
            }
            GuiShellAction::Ipart(crate::GuiIpartAction::Open) => {
                self.ipart.open(state);
            }
            GuiShellAction::ShapeGenerator(ref sg_action) => {
                self.shape_generator
                    .handle_open_action(state, sg_action, actions);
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
            GuiShellAction::Sculpt(crate::GuiSculptAction::Open) => {
                self.sculpt.open(state, None, actions)
            }
            GuiShellAction::Sculpt(crate::GuiSculptAction::OpenEdit(f)) => {
                self.sculpt.open(state, Some(f), actions)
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
            GuiShellAction::FreeformThicken(crate::GuiFreeformThickenAction::Open) => {
                self.freeform_thicken.open(state, actions)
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
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenCrease) => self
                .freeform_crease
                .open(state, crate::GuiFreeformCreaseMode::Crease, actions),
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenUncrease) => self
                .freeform_crease
                .open(state, crate::GuiFreeformCreaseMode::Uncrease, actions),
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenBridge) => {
                self.freeform_bridge.open(state, actions)
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::Convert(
                crate::GuiFreeformConvertAction::Open,
            )) => self.freeform_convert.open(state, actions),
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenMergeEdges) => {
                self.freeform_merge_edges.open(state)
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::InsertEdge(
                crate::GuiFreeformInsertEdgeAction::Open,
            )) => self.freeform_insert_edge.open(state, actions),
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenSymmetry) => {
                self.freeform_symmetry.open(state, actions)
            }
            GuiShellAction::FreeformFlatten(crate::GuiFreeformFlattenAction::Open) => {
                self.freeform_flatten.open(state, actions)
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::Subdivide(
                crate::GuiFreeformSubdivideAction::Open,
            )) => self.freeform_subdivide.open(state, actions),
            GuiShellAction::Freeform(crate::GuiFreeformAction::MatchEdge(
                crate::GuiFreeformMatchEdgeAction::Open,
            )) => self.freeform_match_edge.open(state, actions),
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenWeldVertices) => {
                self.freeform_weld_vertices.open(state, actions)
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenMakeUniform) => {
                self.freeform_make_uniform.open(state, actions)
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenAlignForm) => {
                self.freeform_align.open(state, actions)
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::Mirror(
                crate::GuiFreeformMirrorAction::Open,
            )) => self.freeform_mirror.open(state, actions),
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
            GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::OpenCatalog(name)) => {
                self.insert_ifeature.open_catalog(state, &name, actions)
            }
            _ => {}
        }
    }
}
