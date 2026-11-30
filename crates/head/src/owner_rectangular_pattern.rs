// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, live B-rep preview, and commit for Part Rectangular Pattern (#3918).
#[path = "owner_rectangular_pattern_pick.rs"]
mod pick;
#[path = "owner_rectangular_pattern_seed.rs"]
mod seed;

use super::*;
use oblikovati_automation::{
    PreparedRectangularPattern, build_rectangular_pattern_definition,
    prepare_rectangular_pattern_definition, replace_rectangular_pattern,
};
use oblikovati_gui::{
    GuiPatternDirectionIndicator, GuiPatternSelectionTarget, GuiRectangularPatternAction,
    GuiRectangularPatternEditSeed, GuiRectangularPatternPick, GuiRectangularPatternPickPayload,
    GuiRectangularPatternPreview, GuiRectangularPatternPreviewState, GuiRectangularPatternRequest,
};
use oblikovati_model::{
    feature::{
        FeatureId,
        move_body::ResolvedBodyMotion,
        rectangular_pattern::{PatternDirectionRef, PatternPointRef, RectangularPatternDefinition},
        work_axis::WorkAxisReference,
    },
    history::DocumentSnapshot,
    identity::ReferenceEnvelope,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum PatternCommit {
    Create(Box<PreparedRectangularPattern>),
    Edit(FeatureId, Box<RectangularPatternDefinition>),
}

enum PatternOutcome {
    Ready {
        commit: PatternCommit,
        occurrence_count: usize,
        directions: [Option<GuiPatternDirectionIndicator>; 2],
    },
    Incomplete,
}

pub(in crate::owner) struct RectangularPatternPreview {
    request: GuiRectangularPatternRequest,
    result: Result<PatternOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct RectangularPatternOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) target: GuiPatternSelectionTarget,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiRectangularPatternPick>,
    pub(in crate::owner) preview: Option<RectangularPatternPreview>,
    pub(in crate::owner) preview_occurrences: Vec<([i64; 2], [f64; 3])>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiRectangularPatternEditSeed> {
    seed::edit_seeds(snapshot)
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
    pub(in crate::owner) fn gui_rectangular_pattern_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiRectangularPatternPreviewState> {
        let preview = self.create_features.rectangular_pattern.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiRectangularPatternPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(PatternOutcome::Ready {
                        occurrence_count,
                        directions,
                        ..
                    }) => GuiRectangularPatternPreview::Ready {
                        occurrence_count: *occurrence_count,
                        directions: *directions,
                    },
                    Ok(PatternOutcome::Incomplete) => GuiRectangularPatternPreview::Incomplete,
                    Err(cause) => GuiRectangularPatternPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_rectangular_pattern_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiRectangularPatternPick> {
        self.create_features
            .rectangular_pattern
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn rectangular_pattern_command(
        &mut self,
        action: GuiRectangularPatternAction,
    ) -> Result<bool, String> {
        match action {
            GuiRectangularPatternAction::Open | GuiRectangularPatternAction::OpenEdit(_) => {
                self.create_features.rectangular_pattern.active = true;
                Ok(false)
            }
            GuiRectangularPatternAction::SetSelectionTarget(target) => {
                self.create_features.rectangular_pattern.target = target;
                Ok(false)
            }
            GuiRectangularPatternAction::PickOriginAxis(axis) => {
                let Some(document) = self.files.workspace().active_document() else {
                    return Ok(false);
                };
                let dir = match axis {
                    WorkAxisReference::OriginX => PatternDirectionRef::OriginX,
                    WorkAxisReference::OriginY => PatternDirectionRef::OriginY,
                    WorkAxisReference::OriginZ => PatternDirectionRef::OriginZ,
                    WorkAxisReference::Feature(id) => PatternDirectionRef::WorkAxis(id),
                };
                let target = match self.create_features.rectangular_pattern.target {
                    GuiPatternSelectionTarget::DirectionB => GuiPatternSelectionTarget::DirectionB,
                    _ => GuiPatternSelectionTarget::DirectionA,
                };
                self.publish_rectangular_pattern_pick(
                    document,
                    target,
                    GuiRectangularPatternPickPayload::Direction(dir),
                )?;
                Ok(true)
            }
            GuiRectangularPatternAction::PickOriginCenter => {
                let Some(document) = self.files.workspace().active_document() else {
                    return Ok(false);
                };
                self.publish_rectangular_pattern_pick(
                    document,
                    GuiPatternSelectionTarget::OccurrenceBase,
                    GuiRectangularPatternPickPayload::OccurrenceBase(PatternPointRef::OriginCenter),
                )?;
                Ok(true)
            }
            GuiRectangularPatternAction::Clear => {
                let had_state = self.create_features.rectangular_pattern.active
                    | self
                        .create_features
                        .rectangular_pattern
                        .preview
                        .take()
                        .is_some()
                    | self
                        .create_features
                        .rectangular_pattern
                        .pick
                        .take()
                        .is_some();
                self.create_features.rectangular_pattern.active = false;
                self.create_features
                    .rectangular_pattern
                    .preview_occurrences
                    .clear();
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiRectangularPatternAction::Preview(request) => {
                let request = *request;
                self.require_rectangular_pattern_generation(&request)?;
                self.create_features.rectangular_pattern.active = true;
                let result = self.preview_rectangular_pattern(&request);
                self.create_features.rectangular_pattern.preview =
                    Some(RectangularPatternPreview { request, result });
                Ok(true)
            }
            GuiRectangularPatternAction::Commit(request) => {
                let request = *request;
                self.require_rectangular_pattern_generation(&request)?;
                let commit = self
                    .create_features
                    .rectangular_pattern
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        PatternOutcome::Ready { commit, .. } => Some(commit),
                        PatternOutcome::Incomplete => None,
                    })
                    .ok_or("Edit rectangular pattern failed")?
                    .clone();
                self.commit_rectangular_pattern(request.document, commit)?;
                self.create_features.rectangular_pattern.preview = None;
                self.create_features.rectangular_pattern.pick = None;
                self.create_features.rectangular_pattern.active = false;
                self.create_features
                    .rectangular_pattern
                    .preview_occurrences
                    .clear();
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_rectangular_pattern_generation(
        &self,
        request: &GuiRectangularPatternRequest,
    ) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("rectangular pattern: expected the current document generation".into());
        }
        Ok(())
    }

    fn preview_rectangular_pattern(
        &mut self,
        request: &GuiRectangularPatternRequest,
    ) -> Result<PatternOutcome, String> {
        if request.sources.is_empty() || request.direction_axes[0].is_none() {
            self.clear_extrusion_preview();
            self.create_features
                .rectangular_pattern
                .preview_occurrences
                .clear();
            return Ok(PatternOutcome::Incomplete);
        }
        let snapshot = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?
            .snapshot();
        let inputs = seed::request_to_inputs(snapshot, request)?;
        let (commit, definition) = match request.feature {
            None => {
                let prepared = prepare_rectangular_pattern_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                let def = prepared.definition().clone();
                (PatternCommit::Create(Box::new(prepared)), def)
            }
            Some(id) => {
                let edited = build_rectangular_pattern_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                (PatternCommit::Edit(id, Box::new(edited.clone())), edited)
            }
        };
        let seed_center = self.rectangular_pattern_seed_center(request.document, &request.sources);
        let occurrences = definition.occurrences()?;
        let occurrence_count = occurrences.len();
        self.create_features.rectangular_pattern.preview_occurrences = occurrences
            .iter()
            .map(|occ| {
                let delta = match occ.motion {
                    ResolvedBodyMotion::Translation(t) => t,
                    _ => [0.0; 3],
                };
                (
                    occ.offset,
                    [
                        seed_center[0] + delta[0],
                        seed_center[1] + delta[1],
                        seed_center[2] + delta[2],
                    ],
                )
            })
            .collect();
        let steps = definition.recipe().steps;
        let directions = std::array::from_fn(|axis| {
            let s = steps[axis];
            let len = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
            (len > 1.0e-9).then_some(GuiPatternDirectionIndicator {
                start: seed_center,
                end: [
                    seed_center[0] + s[0],
                    seed_center[1] + s[1],
                    seed_center[2] + s[2],
                ],
            })
        });
        match self.evaluate_rectangular_pattern_preview_scene(request, &commit) {
            Ok(scene) => {
                if request.preview_hidden {
                    self.clear_extrusion_preview();
                } else {
                    self.extrusion_preview = Some((
                        request.document,
                        request.generation,
                        scene,
                        super::super::owner_extrusion_preview::PreviewKind::Additive,
                    ));
                    self.part_scenes.invalidate_presentation();
                }
                Ok(PatternOutcome::Ready {
                    commit,
                    occurrence_count,
                    directions,
                })
            }
            Err(cause) => {
                self.clear_extrusion_preview();
                Err(cause)
            }
        }
    }

    fn rectangular_pattern_seed_center(&self, document: u64, sources: &[FeatureId]) -> [f64; 3] {
        let Ok(session) = self.files.workspace().session(document) else {
            return [0.0; 3];
        };
        let Ok(guid) = self
            .files
            .workspace()
            .identity(document)
            .map(|i| i.internal_name)
        else {
            return [0.0; 3];
        };
        let Ok(eval) = self.part_scenes.current(session) else {
            return [0.0; 3];
        };
        let mut matched: Vec<(usize, [f64; 3])> = Vec::new();
        for (_, body) in eval.ordered_body_outputs() {
            let Ok(keys) = body.face_reference_keys(session.history(), guid) else {
                continue;
            };
            for key in keys {
                if ReferenceEnvelope::decode(&key)
                    .ok()
                    .is_some_and(|env| sources.iter().any(|s| s.0 == env.context))
                    && let Ok(center) = body.face_bounds_center(session.history(), guid, &key)
                {
                    matched.push((key.len(), center));
                }
            }
        }
        if let Some(min_len) = matched.iter().map(|(len, _)| *len).min() {
            let mut sum = [0.0; 3];
            let mut count = 0usize;
            for (len, center) in matched {
                if len <= min_len + 4 {
                    for i in 0..3 {
                        sum[i] += center[i];
                    }
                    count += 1;
                }
            }
            if count > 0 {
                let n = count as f64;
                return [sum[0] / n, sum[1] / n, sum[2] / n];
            }
        }
        [0.0; 3]
    }

    fn evaluate_rectangular_pattern_preview_scene(
        &mut self,
        request: &GuiRectangularPatternRequest,
        commit: &PatternCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        match commit {
            PatternCommit::Create(prepared) => {
                let cloned = (**prepared).clone();
                let projection = session
                    .preview_projected(
                        |candidate, ids| cloned.create(candidate, ids),
                        |candidate, id| {
                            Ok(self.part_scenes.project_feature_edit(
                                &self.files,
                                request.document,
                                candidate,
                                id,
                            ))
                        },
                    )
                    .map_err(|cause| cause.to_string())?;
                projection.map_err(|cause| cause.to_string())
            }
            PatternCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                let projection = session
                    .preview_projected(
                        |candidate, _| replace_rectangular_pattern(candidate, id, edited.clone()),
                        |candidate, ()| {
                            Ok(self.part_scenes.project_feature_edit(
                                &self.files,
                                request.document,
                                candidate,
                                id,
                            ))
                        },
                    )
                    .map_err(|cause| cause.to_string())?;
                projection.map_err(|cause| cause.to_string())
            }
        }
    }

    fn commit_rectangular_pattern(
        &mut self,
        document: u64,
        commit: PatternCommit,
    ) -> Result<(), String> {
        match commit {
            PatternCommit::Create(prepared) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Rectangular Pattern",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            PatternCommit::Edit(id, definition) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Edit Rectangular Pattern",
                    |snapshot, _| replace_rectangular_pattern(snapshot, id, *definition),
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        Ok(())
    }
}
