// SPDX-License-Identifier: GPL-2.0-only
//! State machine, GUI snapshots, and dispatch for Part Surface Repair Bodies (#3918).
#[path = "owner_repair_bodies_ops.rs"]
mod ops;
#[path = "owner_repair_bodies_pick.rs"]
mod pick;

use super::*;
use oblikovati_gui::{
    GuiRepairBodiesAction, GuiRepairBodiesEntrySeed, GuiRepairBodiesPick,
    GuiRepairEnvironmentState, GuiRepairNormalArrow, GuiRepairReverseMode, GuiRepairStitchMode,
    GuiRepairToolKind,
};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub(in crate::owner) struct ActiveRepairEnv {
    pub(in crate::owner) document: u64,
    pub(in crate::owner) feature: FeatureId,
    pub(in crate::owner) active_tool: GuiRepairToolKind,
    pub(in crate::owner) reverse_mode: GuiRepairReverseMode,
    pub(in crate::owner) selected_face_index: Option<usize>,
    pub(in crate::owner) selected_face_key: Option<Vec<u8>>,
    pub(in crate::owner) find_errors_selected_bodies: usize,
    pub(in crate::owner) last_find_errors_issues: Option<usize>,
    pub(in crate::owner) heal_selected_bodies: usize,
    pub(in crate::owner) heal_allowable_change_mm: f64,
    pub(in crate::owner) heal_analyzed_fixed: Option<(usize, f64)>,
    pub(in crate::owner) stitch_mode: GuiRepairStitchMode,
    pub(in crate::owner) stitch_body_selected: bool,
    pub(in crate::owner) patch_edges: Vec<Vec<u8>>,
    pub(in crate::owner) patch_auto_edge_chain: bool,
    pub(in crate::owner) patch_preview_active: bool,
    pub(in crate::owner) status_prompt: Option<String>,
}

impl ActiveRepairEnv {
    pub(super) fn new(document: u64, feature: FeatureId) -> Self {
        Self {
            document,
            feature,
            active_tool: GuiRepairToolKind::None,
            reverse_mode: GuiRepairReverseMode::Face,
            selected_face_index: None,
            selected_face_key: None,
            find_errors_selected_bodies: 0,
            last_find_errors_issues: None,
            heal_selected_bodies: 0,
            heal_allowable_change_mm: 0.010,
            heal_analyzed_fixed: None,
            stitch_mode: GuiRepairStitchMode::Surface,
            stitch_body_selected: false,
            patch_edges: Vec::new(),
            patch_auto_edge_chain: true,
            patch_preview_active: false,
            status_prompt: None,
        }
    }

    pub(super) fn reset_tool_state(&mut self) {
        self.selected_face_index = None;
        self.selected_face_key = None;
        self.find_errors_selected_bodies = 0;
        self.last_find_errors_issues = None;
        self.heal_selected_bodies = 0;
        self.heal_analyzed_fixed = None;
        self.stitch_mode = GuiRepairStitchMode::Surface;
        self.stitch_body_selected = false;
        self.patch_edges.clear();
        self.patch_auto_edge_chain = true;
        self.patch_preview_active = false;
        self.reverse_mode = GuiRepairReverseMode::Face;
        self.status_prompt = None;
    }
}

#[derive(Default)]
pub(in crate::owner) struct RepairBodiesOwnerState {
    pub(in crate::owner) dialog_active: bool,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiRepairBodiesPick>,
    pub(in crate::owner) env: Option<ActiveRepairEnv>,
}

/// Collect persisted `Repaired Geometry` browser entries for a part snapshot.
pub(in crate::owner) fn browser_entries(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiRepairBodiesEntrySeed> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            let PartFeatureDefinition::RepairBodies(def) = feature.definition() else {
                return None;
            };
            Some((
                feature.id(),
                GuiRepairBodiesEntrySeed {
                    feature: feature.id(),
                    body_name: def.effective_body_name().to_owned(),
                    status: def.status(),
                },
            ))
        })
        .collect()
}

pub(super) fn find_feature(
    snapshot: &DocumentSnapshot,
    id: FeatureId,
) -> Option<&oblikovati_model::feature::AuthoredFeature<PartFeatureDefinition>> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .find(|feat| feat.id() == id)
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
    pub(in crate::owner) fn gui_repair_bodies_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiRepairBodiesPick> {
        self.create_features
            .repair_bodies
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn gui_repair_environment_state(
        &self,
        document: u64,
    ) -> Option<GuiRepairEnvironmentState> {
        let env = self
            .create_features
            .repair_bodies
            .env
            .as_ref()
            .filter(|env| env.document == document)?;
        let workspace = self.files.workspace();
        let session = workspace.session(document).ok()?;
        let guid = workspace.identity(document).ok()?.internal_name;
        let feature = find_feature(session.snapshot(), env.feature)?;
        let PartFeatureDefinition::RepairBodies(def) = feature.definition() else {
            return None;
        };
        let eval = self.part_scenes.current(session).ok()?;
        let body = eval.body(env.feature)?;
        let body_key = body
            .body_reference_key(session.history(), guid)
            .ok()?
            .to_vec();
        let normal_arrow = (env.active_tool == GuiRepairToolKind::ReverseNormal)
            .then_some(env.selected_face_index)
            .flatten()
            .and_then(|idx| body.repair_face_normal_arrow_by_index(idx).ok())
            .map(|arrow| GuiRepairNormalArrow {
                origin_3d: arrow.origin,
                origin_px: [0.0, 0.0],
                tip_px: [0.0, 0.0],
                normal_3d: arrow.normal,
            });
        Some(GuiRepairEnvironmentState {
            document,
            feature: env.feature,
            feature_name: feature.name().to_owned(),
            body_name: def.effective_body_name().to_owned(),
            body_key,
            is_surface: body.is_surface(),
            status: def.status(),
            active_tool: env.active_tool,
            reverse_mode: env.reverse_mode,
            selected_face_index: env.selected_face_index,
            selected_face_key: env.selected_face_key.clone(),
            normal_arrow,
            find_errors_selected_bodies: env.find_errors_selected_bodies,
            last_find_errors_issues: env.last_find_errors_issues,
            heal_selected_bodies: env.heal_selected_bodies,
            heal_allowable_change_mm: env.heal_allowable_change_mm,
            heal_analyzed_fixed: env.heal_analyzed_fixed,
            stitch_mode: env.stitch_mode,
            stitch_body_selected: env.stitch_body_selected,
            patch_edges: env.patch_edges.clone(),
            patch_auto_edge_chain: env.patch_auto_edge_chain,
            patch_preview_active: env.patch_preview_active,
            status_prompt: env.status_prompt.clone(),
        })
    }

    pub(in crate::owner) fn repair_bodies_command(
        &mut self,
        action: GuiRepairBodiesAction,
    ) -> Result<bool, String> {
        match action {
            GuiRepairBodiesAction::Open => {
                self.create_features.repair_bodies.dialog_active = true;
                self.create_features.repair_bodies.pick = None;
                Ok(true)
            }
            GuiRepairBodiesAction::Clear => {
                let had = self.create_features.repair_bodies.dialog_active
                    || self.create_features.repair_bodies.pick.is_some();
                self.create_features.repair_bodies.dialog_active = false;
                self.create_features.repair_bodies.pick = None;
                Ok(had)
            }
            GuiRepairBodiesAction::TrySelectBody { document, feature } => {
                self.try_select_repair_body_feature(document, feature)
            }
            GuiRepairBodiesAction::Commit {
                document,
                generation,
                source_body,
                source_name,
            } => self.commit_repair_bodies_entry(document, generation, source_body, source_name),
            GuiRepairBodiesAction::EnterEnvironment(feature) => {
                self.enter_repair_environment(feature)
            }
            GuiRepairBodiesAction::FinishRepair => {
                let had = self.create_features.repair_bodies.env.take().is_some();
                self.model_edges.clear();
                self.selected_edge_outlines = None;
                Ok(had | self.clear_extrusion_preview())
            }
            GuiRepairBodiesAction::OpenTool(tool) => self.open_repair_tool(tool),
            GuiRepairBodiesAction::CloseTool | GuiRepairBodiesAction::PatchCancel => {
                self.close_repair_tool()
            }
            GuiRepairBodiesAction::FindErrorsSelectAll => {
                let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
                    return Ok(false);
                };
                env.find_errors_selected_bodies = 1;
                Ok(true)
            }
            GuiRepairBodiesAction::FindErrorsRun => self.run_repair_find_errors(),
            GuiRepairBodiesAction::UnstitchApply => self.apply_repair_unstitch(),
            GuiRepairBodiesAction::StitchSetMode(mode) => {
                let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
                    return Ok(false);
                };
                env.stitch_mode = mode;
                Ok(true)
            }
            GuiRepairBodiesAction::StitchSelectBody => {
                let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
                    return Ok(false);
                };
                env.stitch_body_selected = true;
                Ok(true)
            }
            GuiRepairBodiesAction::StitchCommit => self.commit_repair_stitch(),
            GuiRepairBodiesAction::ReverseSetMode(mode) => {
                let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
                    return Ok(false);
                };
                env.reverse_mode = mode;
                env.status_prompt = Some(match mode {
                    GuiRepairReverseMode::Face => "Select a face to reverse".into(),
                    GuiRepairReverseMode::Lump => "Select a lump to reverse".into(),
                });
                Ok(true)
            }
            GuiRepairBodiesAction::ReverseApply => self.apply_repair_reverse_normal(),
            GuiRepairBodiesAction::HealSelectBody => {
                let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
                    return Ok(false);
                };
                env.heal_selected_bodies = 1;
                Ok(true)
            }
            GuiRepairBodiesAction::HealAnalyze {
                allowable_change_mm,
            } => self.analyze_repair_heal(allowable_change_mm),
            GuiRepairBodiesAction::HealCommit {
                allowable_change_mm,
            } => self.commit_repair_heal(allowable_change_mm),
            GuiRepairBodiesAction::PatchSetAutoEdgeChain(enabled) => {
                let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
                    return Ok(false);
                };
                env.patch_auto_edge_chain = enabled;
                Ok(true)
            }
        }
    }
}
