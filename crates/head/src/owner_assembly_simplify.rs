// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner preview, viewport picking, commit, and deferred save for Assembly Simplify (#4207).
use super::SimplifyPreview;
use super::assembly_geometry::{
    bounds_diagonal, bounds_edges_and_volume, green_box_triangles, green_cylinder_triangles,
    merge_bounds, placeholder_part_request, ray_hits_bounds, resolve_output_path, scene_bounds,
};
use super::*;
use oblikovati_api::{client::Client, wire::CreateDocumentArgs};
use oblikovati_automation::{DeriveInputs, prepare_derived_part_definition};
use oblikovati_gui::{
    GuiAssemblySimplifyRequest, GuiAssemblySimplifySummary, GuiSimplifyAction,
    GuiSimplifyBodySummary, GuiSimplifyPick,
};
use oblikovati_model::feature::{
    derived_part::{DeriveMirrorPlane, DeriveStyle},
    simplify::{SimplifyEnvelopeMode, SimplifyEnvelopeType},
};
use oblikovati_viewport::ViewportScene;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(in crate::owner) struct AssemblySimplifyOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_active: bool,
    pub(in crate::owner) lingering_status: bool,
    pub(in crate::owner) excluded_occurrences: Vec<usize>,
    pub(in crate::owner) cached_bounds: Vec<(usize, [f64; 3], [f64; 3])>,
    pub(in crate::owner) pending_output_paths: BTreeMap<u64, PathBuf>,
}

struct EvaluatedOccurrence {
    index: usize,
    name: String,
    component: String,
    scene: ViewportScene,
    bounds: Option<([f64; 3], [f64; 3])>,
    diagonal_cm: f64,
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
    pub(in crate::owner) fn assembly_simplify_command(
        &mut self,
        action: GuiSimplifyAction,
    ) -> Result<bool, String> {
        match action {
            GuiSimplifyAction::AssemblyOpen => {
                let asm = &mut self.create_features.simplify.assembly;
                asm.active = true;
                asm.pick_active = false;
                asm.lingering_status = false;
                asm.excluded_occurrences.clear();
                asm.cached_bounds.clear();
                Ok(false)
            }
            GuiSimplifyAction::AssemblySetPickMode(on) => {
                self.create_features.simplify.assembly.pick_active = on;
                if on {
                    self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
                        message: "Select parts to exclude".into(),
                    });
                }
                Ok(false)
            }
            GuiSimplifyAction::AssemblyCancel(status) => {
                let had_preview = self.create_features.simplify.preview.take().is_some()
                    | self.create_features.simplify.pick.take().is_some();
                let asm = &mut self.create_features.simplify.assembly;
                let had_active = asm.active;
                asm.active = false;
                asm.pick_active = false;
                asm.excluded_occurrences.clear();
                asm.cached_bounds.clear();
                if let Some(message) = status {
                    asm.lingering_status = true;
                    self.command_notice = Some(DesktopCommandNotice::PlacementPrompt { message });
                } else {
                    asm.lingering_status = false;
                }
                Ok(had_active | had_preview | self.clear_extrusion_preview())
            }
            GuiSimplifyAction::AssemblyPreview(request) => self.preview_assembly_simplify(*request),
            GuiSimplifyAction::AssemblyCommit(request) => self.commit_assembly_simplify(*request),
            _ => Ok(false),
        }
    }

    pub(in crate::owner) fn pick_assembly_simplify_occurrence(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        let asm = &self.create_features.simplify.assembly;
        if !asm.active || !asm.pick_active {
            return Ok(None);
        }
        let mut best: Option<(usize, f64)> = None;
        for &(idx, min, max) in &asm.cached_bounds {
            if asm.excluded_occurrences.contains(&idx) {
                continue;
            }
            if let Some(t) = ray_hits_bounds(line, min, max)
                && best.is_none_or(|(_, best_t)| t < best_t)
            {
                best = Some((idx, t));
            }
        }
        let Some((occ_idx, _)) = best else {
            return Ok(Some(false));
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        self.create_features
            .simplify
            .assembly
            .excluded_occurrences
            .push(occ_idx);
        self.create_features.simplify.pick_seq =
            self.create_features.simplify.pick_seq.saturating_add(1);
        self.create_features.simplify.pick = Some(GuiSimplifyPick {
            document,
            generation,
            sequence: self.create_features.simplify.pick_seq,
            body: (occ_idx as u64).to_le_bytes().to_vec(),
        });
        Ok(Some(true))
    }

    pub(in crate::owner) fn clear_assembly_simplify_status_on_escape(&mut self) -> bool {
        if !self.create_features.simplify.assembly.lingering_status {
            return false;
        }
        self.create_features.simplify.assembly.lingering_status = false;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        true
    }

    pub(in crate::owner) fn take_pending_simplify_output_path(
        &mut self,
        document: u64,
    ) -> Option<PathBuf> {
        self.create_features
            .simplify
            .assembly
            .pending_output_paths
            .get(&document)
            .cloned()
    }

    pub(in crate::owner) fn clear_pending_simplify_output_path(&mut self, document: u64) {
        self.create_features
            .simplify
            .assembly
            .pending_output_paths
            .remove(&document);
    }

    fn evaluate_assembly_occurrences(
        &mut self,
        document: u64,
    ) -> Result<Vec<EvaluatedOccurrence>, String> {
        let rows = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .assembly
            .clone()
            .ok_or_else(|| format!("document {document}: expected an assembly"))?;
        let mut evaluated = Vec::new();
        for (index, row) in rows.into_iter().enumerate() {
            if row.suppressed || row.hidden || row.virtual_ {
                continue;
            }
            let Some(comp_id) = self.files.document_reference(document, &row.component) else {
                continue;
            };
            let placement = row.placement()?;
            let raw = self.part_scenes.component_preview_tinted(
                &mut self.files,
                comp_id,
                &placement,
                [0.62, 0.66, 0.72, 1.0],
            )?;
            let bounds = scene_bounds(&raw);
            let diagonal_cm = bounds.map_or(0.0, |(lo, hi)| bounds_diagonal(lo, hi));
            evaluated.push(EvaluatedOccurrence {
                index,
                name: row.name,
                component: row.component,
                scene: raw,
                bounds,
                diagonal_cm,
            });
        }
        Ok(evaluated)
    }

    fn preview_assembly_simplify(
        &mut self,
        request: GuiAssemblySimplifyRequest,
    ) -> Result<bool, String> {
        let evaluated = self.evaluate_assembly_occurrences(request.document)?;
        let threshold = request.exclude_by_size.then_some(request.max_diagonal_cm);
        let mut summary = GuiAssemblySimplifySummary::default();
        let mut cached_bounds = Vec::new();
        let mut included = Vec::new();
        for occ in evaluated {
            summary
                .occurrences
                .push((occ.index, occ.name.clone(), occ.diagonal_cm));
            if let Some((lo, hi)) = occ.bounds {
                cached_bounds.push((occ.index, lo, hi));
            }
            let excluded_by_size = threshold.is_some_and(|limit| occ.diagonal_cm <= limit + 1e-9);
            let excluded_manual = request.excluded_occurrences.contains(&occ.index);
            if !excluded_by_size && !excluded_manual {
                included.push(occ);
            }
        }
        let excluded_any = included.len() < summary.occurrences.len();
        let mut combined_bounds = None;
        for occ in &included {
            if let Some(b) = occ.bounds {
                combined_bounds = Some(merge_bounds(combined_bounds, b));
            }
        }
        if request.envelope_mode == SimplifyEnvelopeMode::AllInOne
            && let Some((lo, hi)) = combined_bounds
        {
            let (edges, vol) = bounds_edges_and_volume(lo, hi);
            summary.envelope_edges_cm = Some(edges);
            summary.envelope_volume_cm3 = Some(vol);
        }
        self.apply_assembly_preview_scene(&request, &included, combined_bounds, excluded_any);
        let asm = &mut self.create_features.simplify.assembly;
        asm.active = true;
        asm.excluded_occurrences = request.excluded_occurrences.clone();
        asm.cached_bounds = cached_bounds;
        self.create_features.simplify.preview = Some(SimplifyPreview::for_assembly(
            placeholder_part_request(request.document, request.generation),
            GuiSimplifyBodySummary {
                bodies: Vec::new(),
                assembly: Some(summary),
            },
        ));
        Ok(true)
    }

    fn apply_assembly_preview_scene(
        &mut self,
        request: &GuiAssemblySimplifyRequest,
        included: &[EvaluatedOccurrence],
        combined_bounds: Option<([f64; 3], [f64; 3])>,
        excluded_any: bool,
    ) {
        if request.preview_hidden {
            self.clear_extrusion_preview();
            return;
        }
        let background = [0.0, 0.0, 1.0];
        if included.is_empty() {
            self.extrusion_preview = Some((
                request.document,
                request.generation,
                ViewportScene {
                    background,
                    triangles: Vec::new(),
                },
                super::super::owner_extrusion_preview::PreviewKind::Replacement,
            ));
            self.part_scenes.invalidate_presentation();
            return;
        }
        if request.envelope_mode != SimplifyEnvelopeMode::None {
            let triangles = build_envelope_triangles(
                request.envelope_mode,
                request.envelope_type,
                included,
                combined_bounds,
            );
            self.extrusion_preview = Some((
                request.document,
                request.generation,
                ViewportScene {
                    background,
                    triangles,
                },
                super::super::owner_extrusion_preview::PreviewKind::Replacement,
            ));
            self.part_scenes.invalidate_presentation();
            return;
        }
        if excluded_any {
            let mut triangles = Vec::new();
            for occ in included {
                triangles.extend_from_slice(&occ.scene.triangles);
            }
            self.extrusion_preview = Some((
                request.document,
                request.generation,
                ViewportScene {
                    background,
                    triangles,
                },
                super::super::owner_extrusion_preview::PreviewKind::Replacement,
            ));
            self.part_scenes.invalidate_presentation();
            return;
        }
        self.clear_extrusion_preview();
    }

    fn commit_assembly_simplify(
        &mut self,
        request: GuiAssemblySimplifyRequest,
    ) -> Result<bool, String> {
        let source_path = self
            .files
            .path(request.document)
            .map_err(|cause| cause.to_string())?
            .to_path_buf();
        let source_name = source_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Assembly.oad")
            .to_string();
        let evaluated = self.evaluate_assembly_occurrences(request.document)?;
        let threshold = request.exclude_by_size.then_some(request.max_diagonal_cm);
        let included: Vec<EvaluatedOccurrence> = evaluated
            .into_iter()
            .filter(|occ| {
                let by_size = threshold.is_some_and(|limit| occ.diagonal_cm <= limit + 1e-9);
                !by_size && !request.excluded_occurrences.contains(&occ.index)
            })
            .collect();
        if included.is_empty() {
            return Err("simplify: expected at least one included component".into());
        }
        let output_path = resolve_output_path(&request, &source_path);
        let doc_name = output_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Simplified.opd")
            .to_string();
        let created = Client::new(self.document_host())
            .documents()
            .create(&CreateDocumentArgs {
                type_: "part".into(),
                name: doc_name,
                sub_type: String::new(),
            })
            .map_err(|cause| format!("simplify output part: {cause}"))?
            .id;
        let source_dir = source_path.parent().unwrap_or_else(|| Path::new(""));
        for (idx, occ) in included.iter().enumerate() {
            let abs_comp = source_dir.join(&occ.component);
            let stored_path = abs_comp.display().to_string();
            let feature_source_name = if idx == 0 {
                source_name.clone()
            } else {
                format!("{source_name}:{}", idx + 1)
            };
            let inputs = DeriveInputs {
                source_path: &stored_path,
                source_name: &feature_source_name,
                style: DeriveStyle::MaintainSolids,
                include_bodies: true,
                include_sketches: false,
                include_work_geometry: false,
                include_parameters: false,
                scale: "1",
                mirror: false,
                mirror_plane: DeriveMirrorPlane::XY,
                link_face_color: request.use_color_override,
                link_sketch_format: false,
                show_all_objects: false,
                linked: !request.break_link,
                model_state: &request.model_state,
                design_view: &request.design_view,
            };
            let prepared = {
                let snapshot = self
                    .files
                    .workspace()
                    .session(created)
                    .map_err(|cause| cause.to_string())?
                    .snapshot();
                prepare_derived_part_definition(snapshot, inputs)
                    .map_err(|cause| cause.to_string())?
            };
            self.files.sync_derived_sources(created, &[&stored_path])?;
            oblikovati_automation::edit_part_with_checkpoints(
                &mut self.files,
                &mut self.part_scenes,
                created,
                "Simplify",
                |snapshot, ids| prepared.create(snapshot, ids),
            )
            .map_err(|cause| cause.to_string())?;
        }
        let asm = &mut self.create_features.simplify.assembly;
        asm.active = false;
        asm.pick_active = false;
        asm.lingering_status = false;
        asm.excluded_occurrences.clear();
        asm.cached_bounds.clear();
        asm.pending_output_paths.insert(created, output_path);
        self.create_features.simplify.preview = None;
        self.create_features.simplify.pick = None;
        self.clear_extrusion_preview();
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }
}

fn build_envelope_triangles(
    mode: SimplifyEnvelopeMode,
    kind: SimplifyEnvelopeType,
    included: &[EvaluatedOccurrence],
    combined_bounds: Option<([f64; 3], [f64; 3])>,
) -> Vec<oblikovati_viewport::ViewportTriangle> {
    let make = |lo: [f64; 3], hi: [f64; 3]| match kind {
        SimplifyEnvelopeType::OrientedMinimumBoundingCylinder => {
            green_cylinder_triangles(lo, hi, 24)
        }
        SimplifyEnvelopeType::OrthogonalBoundingBox
        | SimplifyEnvelopeType::OrientedMinimumBoundingBox => green_box_triangles(lo, hi),
    };
    if mode == SimplifyEnvelopeMode::AllInOne {
        return combined_bounds.map_or_else(Vec::new, |(lo, hi)| make(lo, hi));
    }
    let mut out = Vec::new();
    for occ in included {
        if let Some((lo, hi)) = occ.bounds {
            out.extend(make(lo, hi));
        }
    }
    out
}
