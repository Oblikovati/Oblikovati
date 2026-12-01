// SPDX-License-Identifier: GPL-2.0-only
//! Preview and commit blends from exact desktop edge selections (#4045, #4046).
use super::*;
#[path = "owner_assembly_constraint.rs"]
pub(super) mod owner_assembly_constraint;
#[path = "owner_assembly_constraint_commit.rs"]
pub(super) mod owner_assembly_constraint_commit;
#[path = "owner_assembly_constraint_drive.rs"]
pub(super) mod owner_assembly_constraint_drive;
#[path = "owner_assembly_constraint_ops.rs"]
pub(super) mod owner_assembly_constraint_ops;
#[path = "owner_assembly_constraint_view.rs"]
pub(super) mod owner_assembly_constraint_view;
#[path = "owner_assembly_free_move.rs"]
pub(super) mod owner_assembly_free_move;
#[path = "owner_assembly_in_place.rs"]
pub(super) mod owner_assembly_in_place;
#[path = "owner_assembly_joint/mod.rs"]
pub(super) mod owner_assembly_joint;
#[path = "owner_assembly_mirror.rs"]
pub(super) mod owner_assembly_mirror;
#[path = "owner_assembly_pattern.rs"]
pub(super) mod owner_assembly_pattern;
#[path = "owner_assembly_placement.rs"]
pub(super) mod owner_assembly_placement;
#[path = "owner_assembly_selection.rs"]
pub(super) mod owner_assembly_selection;
#[path = "owner_bend_part.rs"]
pub(super) mod owner_bend_part;
#[path = "owner_blend_commit.rs"]
mod owner_blend_commit;
#[path = "owner_boundary_patch.rs"]
pub(super) mod owner_boundary_patch;
#[path = "owner_chamfer_v2.rs"]
pub(super) mod owner_chamfer_v2;
#[path = "owner_circular_pattern.rs"]
pub(super) mod owner_circular_pattern;
#[path = "owner_coil.rs"]
pub(super) mod owner_coil;
#[path = "owner_combine.rs"]
pub(super) mod owner_combine;
#[path = "owner_copy_components.rs"]
pub(super) mod owner_copy_components;
#[path = "owner_copy_components_place.rs"]
pub(super) mod owner_copy_components_place;
#[path = "owner_copy_object.rs"]
pub(super) mod owner_copy_object;
#[path = "owner_decal.rs"]
pub(super) mod owner_decal;
#[path = "owner_delete_face.rs"]
pub(super) mod owner_delete_face;
#[path = "owner_derive.rs"]
pub(super) mod owner_derive;
#[path = "owner_direct_edit.rs"]
pub(super) mod owner_direct_edit;
#[path = "owner_draft.rs"]
pub(super) mod owner_draft;
#[path = "owner_emboss.rs"]
pub(super) mod owner_emboss;
#[path = "owner_export_objects.rs"]
pub(super) mod owner_export_objects;
#[path = "owner_extend_surface.rs"]
pub(super) mod owner_extend_surface;
#[path = "owner_extract_ifeature.rs"]
pub(super) mod owner_extract_ifeature;
#[path = "owner_fillet_v2.rs"]
pub(super) mod owner_fillet_v2;
#[path = "owner_finish.rs"]
pub(super) mod owner_finish;
#[path = "owner_fit_mesh_face.rs"]
pub(super) mod owner_fit_mesh_face;
#[path = "owner_freeform.rs"]
pub(super) mod owner_freeform;
#[path = "owner_hole.rs"]
pub(super) mod owner_hole;
#[path = "owner_imate.rs"]
pub(super) mod owner_imate;
#[path = "owner_import.rs"]
pub(super) mod owner_import;
#[path = "owner_insert_ifeature.rs"]
pub(super) mod owner_insert_ifeature;
#[path = "owner_ipart.rs"]
pub(super) mod owner_ipart;
#[path = "owner_mark.rs"]
pub(super) mod owner_mark;
#[path = "owner_mirror.rs"]
pub(super) mod owner_mirror;
#[path = "owner_move_body.rs"]
pub(super) mod owner_move_body;
#[path = "owner_rectangular_pattern.rs"]
pub(super) mod owner_rectangular_pattern;
#[path = "owner_repair_bodies.rs"]
pub(super) mod owner_repair_bodies;
#[path = "owner_replace_face.rs"]
pub(super) mod owner_replace_face;
#[path = "owner_revolve.rs"]
pub(super) mod owner_revolve;
#[path = "owner_rib.rs"]
pub(super) mod owner_rib;
#[path = "owner_ruled_surface.rs"]
pub(super) mod owner_ruled_surface;
#[path = "owner_sculpt.rs"]
pub(super) mod owner_sculpt;
#[path = "owner_section_view.rs"]
pub(super) mod owner_section_view;
#[path = "owner_shape_generator.rs"]
pub(super) mod owner_shape_generator;
#[path = "owner_shell_face_body.rs"]
mod owner_shell_face_body;
#[path = "owner_shell_feature.rs"]
mod owner_shell_feature;
#[path = "owner_shell_v2.rs"]
pub(super) mod owner_shell_v2;
#[path = "owner_simplify.rs"]
pub(super) mod owner_simplify;
#[path = "owner_sketch_coordinate_system.rs"]
pub(super) mod owner_sketch_coordinate_system;
#[path = "owner_sketch_driven_pattern.rs"]
pub(super) mod owner_sketch_driven_pattern;
#[path = "owner_slot.rs"]
pub(super) mod owner_slot;
#[path = "owner_spatial_sketch.rs"]
pub(super) mod owner_spatial_sketch;
#[path = "owner_split.rs"]
pub(super) mod owner_split;
#[path = "owner_stitch.rs"]
pub(super) mod owner_stitch;
#[path = "owner_surface_trim.rs"]
pub(super) mod owner_surface_trim;
#[path = "owner_sweep.rs"]
pub(super) mod owner_sweep;
#[path = "owner_thicken_offset.rs"]
pub(super) mod owner_thicken_offset;
#[path = "owner_thread.rs"]
pub(super) mod owner_thread;
#[path = "owner_ucs.rs"]
pub(super) mod owner_ucs;
#[path = "owner_unwrap.rs"]
pub(super) mod owner_unwrap;
#[path = "owner_view_visibility.rs"]
pub(super) mod owner_view_visibility;
#[path = "owner_work_axis.rs"]
pub(super) mod owner_work_axis;
#[path = "owner_work_plane.rs"]
pub(super) mod owner_work_plane;
#[path = "owner_work_point.rs"]
pub(super) mod owner_work_point;
use oblikovati_automation::{PreparedChamfer, PreparedFillet, prepare_chamfer, prepare_fillet};

/// Bundled preview and session state for Part Create feature dialogs on `DesktopOwner`.
#[derive(Default)]
pub(super) struct CreateFeatureState {
    pub(super) derive: owner_derive::DeriveOwnerState,
    pub(super) rib: Option<owner_rib::RibPreview>,
    pub(super) decal: Option<owner_decal::DecalPreview>,
    pub(super) import: owner_import::ImportOwnerState,
    pub(super) unwrap: owner_unwrap::UnwrapOwnerState,
    pub(super) hole: owner_hole::HoleOwnerState,
    pub(super) slot: owner_slot::SlotOwnerState,
    pub(super) combine: owner_combine::CombineOwnerState,
    pub(super) copy_object: owner_copy_object::CopyObjectOwnerState,
    pub(super) direct_edit: owner_direct_edit::DirectEditOwnerState,
    pub(super) draft: owner_draft::DraftOwnerState,
    pub(super) thread: owner_thread::ThreadOwnerState,
    pub(super) delete_face: owner_delete_face::DeleteFaceOwnerState,
    pub(super) replace_face: owner_replace_face::ReplaceFaceOwnerState,
    pub(super) thicken_offset: owner_thicken_offset::ThickenOffsetOwnerState,
    pub(super) stitch: owner_stitch::StitchOwnerState,
    pub(super) split: owner_split::SplitOwnerState,
    pub(super) surface_trim: owner_surface_trim::SurfaceTrimOwnerState,
    pub(super) sculpt: owner_sculpt::SculptOwnerState,
    pub(super) mark: owner_mark::MarkOwnerState,
    pub(super) finish: owner_finish::FinishOwnerState,
    pub(super) imate: owner_imate::IMateOwnerState,
    pub(super) export_objects: owner_export_objects::ExportObjectsOwnerState,
    pub(super) extract_ifeature: owner_extract_ifeature::ExtractIFeatureOwnerState,
    pub(super) insert_ifeature: owner_insert_ifeature::InsertIFeatureOwnerState,
    pub(super) ruled_surface: owner_ruled_surface::RuledSurfaceOwnerState,
    pub(super) ucs: owner_ucs::UcsOwnerState,
    pub(super) sketch_coord: owner_sketch_coordinate_system::SketchCoordOwnerState,
    pub(super) extend_surface: owner_extend_surface::ExtendSurfaceOwnerState,
    pub(super) boundary_patch: owner_boundary_patch::BoundaryPatchOwnerState,
    pub(super) mirror: owner_mirror::MirrorOwnerState,
    pub(super) assembly_constraint: owner_assembly_constraint::AssemblyConstraintOwnerState,
    pub(super) assembly_joint: owner_assembly_joint::AssemblyJointOwnerState,
    pub(super) assembly_in_place: owner_assembly_in_place::AssemblyInPlaceOwnerState,
    pub(super) assembly_mirror: owner_assembly_mirror::AssemblyMirrorOwnerState,
    pub(super) assembly_pattern: owner_assembly_pattern::AssemblyPatternOwnerState,
    pub(super) move_body: owner_move_body::MoveBodyOwnerState,
    pub(super) fit_mesh_face: owner_fit_mesh_face::FitMeshFaceOwnerState,
    pub(super) simplify: owner_simplify::SimplifyOwnerState,
    pub(super) rectangular_pattern: owner_rectangular_pattern::RectangularPatternOwnerState,
    pub(super) circular_pattern: owner_circular_pattern::CircularPatternOwnerState,
    pub(super) sketch_driven_pattern: owner_sketch_driven_pattern::SketchDrivenPatternOwnerState,
    pub(super) bend_part: owner_bend_part::BendPartOwnerState,
    pub(super) freeform: owner_freeform::FreeformOwnerState,
    pub(super) spatial_sketch: owner_spatial_sketch::SpatialSketchOwnerState,
    pub(super) repair_bodies: owner_repair_bodies::RepairBodiesOwnerState,
    pub(super) shape_generator: owner_shape_generator::ShapeGeneratorOwnerState,
    pub(super) fillet_v2: owner_fillet_v2::FilletV2OwnerState,
    pub(super) chamfer_v2: owner_chamfer_v2::ChamferV2OwnerState,
    pub(super) shell_v2: owner_shell_v2::ShellV2OwnerState,
    pub(super) work_axis: owner_work_axis::WorkAxisOwnerState,
    pub(super) work_point: owner_work_point::WorkPointOwnerState,
    pub(super) work_plane: owner_work_plane::WorkPlaneOwnerState,
    pub(super) view_visibility: owner_view_visibility::ViewVisibilityStore,
    pub(super) section_view: owner_section_view::SectionViewOwnerState,
    pub(super) copy_components: owner_copy_components::CopyComponentsOwnerState,
    pub(super) assembly_placement: owner_assembly_placement::AssemblyPlacementSession,
    pub(super) assembly_free_move: owner_assembly_free_move::AssemblyFreeMoveSession,
    pub(super) assembly_selection: owner_assembly_selection::AssemblySelectionState,
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn require_blend_selection(
        &self,
        request: &oblikovati_gui::GuiFilletRequest,
    ) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        let edges: Vec<_> = self
            .chosen_model_edges(request.document)
            .iter()
            .map(|edge| edge.key.clone())
            .collect();
        if session.generation() != request.generation || edges != request.edges {
            return Err(format!(
                "blend selection generation {}, edges {}: expected the current document selection",
                request.generation,
                request.edges.len()
            ));
        }
        Ok(())
    }
    fn selected_fillet(&self, document: u64, radius: &str) -> Result<PreparedFillet, String> {
        let (body, edges) = self.selected_blend_inputs(document)?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        prepare_fillet(session.snapshot(), body, edges, radius).map_err(|cause| cause.to_string())
    }

    fn selected_chamfer(&self, document: u64, distance: &str) -> Result<PreparedChamfer, String> {
        let (body, edges) = self.selected_blend_inputs(document)?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        prepare_chamfer(session.snapshot(), body, edges, distance)
            .map_err(|cause| cause.to_string())
    }

    fn selected_blend_inputs(&self, document: u64) -> Result<(Vec<u8>, Vec<Vec<u8>>), String> {
        self.require_browser_document(document)?;
        let selected = self.chosen_model_edges(document);
        let first = selected
            .first()
            .ok_or("blend edges: expected at least one selected edge")?;
        if selected.iter().any(|edge| edge.feature != first.feature) {
            return Err("blend edges: expected edges from one body".into());
        }
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let body = self
            .part_scenes
            .current(session)?
            .body(first.feature)
            .ok_or_else(|| format!("blend feature {:?}: expected a current body", first.feature))?;
        let key = body.body_reference_key(session.history(), guid)?.to_vec();
        Ok((key, selected.iter().map(|edge| edge.key.clone()).collect()))
    }

    pub(super) fn preview_selected_fillet(
        &mut self,
        document: u64,
        radius: &str,
    ) -> Result<bool, String> {
        self.clear_extrusion_preview();
        let prepared = self.selected_fillet(document, radius)?;
        self.preview_selected_blend(document, |candidate, ids| prepared.create(candidate, ids))
    }

    pub(super) fn preview_selected_chamfer(
        &mut self,
        document: u64,
        distance: &str,
    ) -> Result<bool, String> {
        self.clear_extrusion_preview();
        let prepared = self.selected_chamfer(document, distance)?;
        self.preview_selected_blend(document, |candidate, ids| prepared.create(candidate, ids))
    }

    pub(super) fn preview_selected_blend(
        &mut self,
        document: u64,
        create: impl FnOnce(
            &mut oblikovati_model::history::DocumentSnapshot,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        )
            -> Result<oblikovati_model::feature::FeatureId, oblikovati_api::Error>,
    ) -> Result<bool, String> {
        self.preview_added_replacement(
            document,
            super::owner_extrusion_preview::PreviewKind::BlendInput,
            create,
        )
    }

    pub(super) fn preview_added_replacement(
        &mut self,
        document: u64,
        kind: super::owner_extrusion_preview::PreviewKind,
        create: impl FnOnce(
            &mut oblikovati_model::history::DocumentSnapshot,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        )
            -> Result<oblikovati_model::feature::FeatureId, oblikovati_api::Error>,
    ) -> Result<bool, String> {
        self.clear_extrusion_preview();
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let generation = session.generation();
        let scene = session
            .preview_projected(create, |candidate, feature| {
                self.part_scenes
                    .preview_feature_edit(&self.files, document, candidate, feature)
                    .map_err(oblikovati_api::Error)
            })
            .map_err(|cause| cause.to_string())?;
        self.extrusion_preview = Some((document, generation, scene, kind));
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn commit_selected_fillet(
        &mut self,
        document: u64,
        radius: &str,
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        let edges = self
            .chosen_model_edges(document)
            .iter()
            .map(|edge| edge.key.iter().map(|byte| format!("{byte:02x}")).collect())
            .collect();
        let request = oblikovati_api::wire::featureargs::Fillet {
            edge_refs: Some(edges),
            radius: radius.into(),
            ..Default::default()
        };
        oblikovati_api::client::Client::new(self.document_host())
            .features()
            .add_feature(&request)
            .map_err(|cause| cause.to_string())?;
        self.model_edges.clear();
        self.create_features.fillet_v2.seed_edges.clear();
        self.clear_extrusion_preview();
        Ok(true)
    }

    pub(super) fn commit_selected_chamfer(
        &mut self,
        document: u64,
        distance: &str,
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        let edges = self
            .chosen_model_edges(document)
            .iter()
            .map(|edge| edge.key.iter().map(|byte| format!("{byte:02x}")).collect())
            .collect();
        let request = oblikovati_api::wire::featureargs::Chamfer {
            edge_refs: Some(edges),
            distance: distance.into(),
            ..Default::default()
        };
        oblikovati_api::client::Client::new(self.document_host())
            .features()
            .add_feature(&request)
            .map_err(|cause| cause.to_string())?;
        self.model_edges.clear();
        self.create_features.fillet_v2.seed_edges.clear();
        self.clear_extrusion_preview();
        Ok(true)
    }

    fn require_blend_edit(
        &self,
        request: &oblikovati_gui::GuiFilletEditRequest,
    ) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err(format!(
                "blend edit generation {}: expected current generation {}",
                request.generation,
                session.generation()
            ));
        }
        Ok(())
    }

    pub(super) fn preview_edited_fillet(
        &mut self,
        request: &oblikovati_gui::GuiFilletEditRequest,
    ) -> Result<bool, String> {
        self.preview_edited_blend(request, oblikovati_automation::apply_fillet_radius_edit)
    }

    pub(super) fn preview_edited_chamfer(
        &mut self,
        request: &oblikovati_gui::GuiFilletEditRequest,
    ) -> Result<bool, String> {
        self.preview_edited_blend(request, oblikovati_automation::apply_chamfer_distance_edit)
    }

    fn preview_edited_blend(
        &mut self,
        request: &oblikovati_gui::GuiFilletEditRequest,
        apply: fn(
            &mut oblikovati_model::history::DocumentSnapshot,
            &oblikovati_api::wire::EditFeatureArgs,
        ) -> Result<oblikovati_model::feature::FeatureId, oblikovati_api::Error>,
    ) -> Result<bool, String> {
        self.require_blend_edit(request)?;
        self.clear_extrusion_preview();
        let requires_ordered_recompute = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .sketches
            .requires_part_dependency_recompute();
        if !requires_ordered_recompute {
            self.part_scenes
                .ensure_edit_checkpoints(&mut self.files, request.document)?;
        }
        self.require_blend_edit(request)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        let edit = super::owner_extrusion_preview::feature_distance_request(
            request.feature.0,
            &request.radius,
        );
        let scene = session
            .preview_projected(
                |candidate, _| apply(candidate, &edit),
                |candidate, feature| {
                    self.part_scenes
                        .preview_feature_edit(&self.files, request.document, candidate, feature)
                        .map_err(oblikovati_api::Error)
                },
            )
            .map_err(|cause| cause.to_string())?;
        self.extrusion_preview = Some((
            request.document,
            request.generation,
            scene,
            super::owner_extrusion_preview::PreviewKind::Replacement,
        ));
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}
