// SPDX-License-Identifier: GPL-2.0-only
//! Transactional Repair environment operations (Find Errors, Unstitch, Stitch, Reverse Normal, Heal Errors, #3918).
use super::super::*;
use super::{ActiveRepairEnv, find_feature};
use oblikovati_automation::{
    RepairBodiesInputs, prepare_repair_bodies_definition, replace_repair_bodies,
};
use oblikovati_gui::GuiRepairToolKind;
use oblikovati_model::feature::{
    FeatureId,
    part::PartFeatureDefinition,
    repair_bodies::{
        RepairBodiesDefinition, RepairBodiesRecipe, RepairBodyOperation, RepairBodyStatus,
    },
};

fn build_repair_def(
    def: &RepairBodiesDefinition,
    operations: Vec<RepairBodyOperation>,
    status: RepairBodyStatus,
) -> Result<RepairBodiesDefinition, String> {
    RepairBodiesDefinition::from_recipe(RepairBodiesRecipe {
        version: 1,
        source_body: def.source_body().to_vec(),
        source_name: def.source_name().to_owned(),
        operations,
        status,
    })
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
    pub(super) fn enter_repair_environment(&mut self, feature: FeatureId) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or("repair bodies: expected an active document")?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let is_repair = find_feature(session.snapshot(), feature).is_some_and(|feat| {
            matches!(feat.definition(), PartFeatureDefinition::RepairBodies(_))
        });
        if !is_repair {
            return Err(format!(
                "feature {feature:?}: expected a Repair Bodies feature"
            ));
        }
        self.create_features.repair_bodies.dialog_active = false;
        self.create_features.repair_bodies.pick = None;
        self.create_features.repair_bodies.env = Some(ActiveRepairEnv::new(document, feature));
        Ok(true)
    }

    pub(super) fn commit_repair_bodies_entry(
        &mut self,
        document: u64,
        generation: u64,
        source_body: Vec<u8>,
        source_name: String,
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != generation {
            return Err("repair bodies: expected the current document generation".into());
        }
        let inputs = RepairBodiesInputs {
            source_body,
            source_name,
        };
        let prepared = prepare_repair_bodies_definition(session.snapshot(), &inputs)
            .map_err(|cause| cause.to_string())?;
        let (feature, _) = oblikovati_automation::edit_part_with_checkpoints(
            &mut self.files,
            &mut self.part_scenes,
            document,
            "Repair Bodies",
            |snapshot, ids| prepared.create(snapshot, ids),
        )
        .map_err(|cause| cause.to_string())?;
        self.create_features.repair_bodies.dialog_active = false;
        self.create_features.repair_bodies.pick = None;
        self.create_features.repair_bodies.env = Some(ActiveRepairEnv::new(document, feature));
        Ok(true)
    }

    pub(super) fn open_repair_tool(&mut self, tool: GuiRepairToolKind) -> Result<bool, String> {
        let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
            return Ok(false);
        };
        env.reset_tool_state();
        env.active_tool = tool;
        if tool == GuiRepairToolKind::ReverseNormal {
            env.status_prompt = Some("Select a face to reverse".into());
        }
        self.model_edges.clear();
        self.selected_edge_outlines = None;
        self.clear_extrusion_preview();
        Ok(true)
    }

    pub(super) fn close_repair_tool(&mut self) -> Result<bool, String> {
        let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
            return Ok(false);
        };
        env.reset_tool_state();
        env.active_tool = GuiRepairToolKind::None;
        self.model_edges.clear();
        self.selected_edge_outlines = None;
        Ok(true | self.clear_extrusion_preview())
    }

    fn current_repair_def(
        &self,
        document: u64,
        feature: FeatureId,
    ) -> Result<RepairBodiesDefinition, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let feat =
            find_feature(session.snapshot(), feature).ok_or("repair bodies: feature missing")?;
        match feat.definition() {
            PartFeatureDefinition::RepairBodies(def) => Ok((**def).clone()),
            _ => Err("repair bodies: expected RepairBodies feature".into()),
        }
    }

    fn update_repair_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
        label: &str,
        next: RepairBodiesDefinition,
    ) -> Result<(), String> {
        oblikovati_automation::edit_part_with_checkpoints(
            &mut self.files,
            &mut self.part_scenes,
            document,
            label,
            |snapshot, _| replace_repair_bodies(snapshot, feature, next.clone()),
        )
        .map(|_| ())
        .map_err(|cause| cause.to_string())
    }

    fn diagnose_current_issues(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<usize, String> {
        self.part_scenes.ensure_current(&mut self.files, document)?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let eval = self.part_scenes.current(session)?;
        let body = eval
            .body(feature)
            .ok_or("repair bodies: repair body missing")?;
        Ok(body.diagnose_repair_errors()?.face_orientation_issues)
    }

    pub(super) fn run_repair_find_errors(&mut self) -> Result<bool, String> {
        let Some((document, feature)) = self
            .create_features
            .repair_bodies
            .env
            .as_ref()
            .map(|env| (env.document, env.feature))
        else {
            return Ok(false);
        };
        let issues = self.diagnose_current_issues(document, feature)?;
        let status = if issues == 0 {
            RepairBodyStatus::Valid
        } else {
            RepairBodyStatus::Warning {
                orientation_issues: issues,
            }
        };
        let def = self.current_repair_def(document, feature)?;
        let next = build_repair_def(&def, def.operations().to_vec(), status)?;
        self.update_repair_feature(document, feature, "Find Errors", next)?;
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.last_find_errors_issues = Some(issues);
            env.active_tool = GuiRepairToolKind::None;
        }
        Ok(true)
    }

    pub(super) fn apply_repair_unstitch(&mut self) -> Result<bool, String> {
        let Some((document, feature, face_index)) = self
            .create_features
            .repair_bodies
            .env
            .as_ref()
            .and_then(|env| Some((env.document, env.feature, env.selected_face_index?)))
        else {
            return Ok(false);
        };
        let def = self.current_repair_def(document, feature)?;
        let mut ops = def.operations().to_vec();
        ops.push(RepairBodyOperation::UnstitchFaces {
            face_indices: vec![face_index],
        });
        let next = build_repair_def(&def, ops, RepairBodyStatus::Unchecked)?;
        self.update_repair_feature(document, feature, "Unstitch", next)?;
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.selected_face_index = None;
            env.selected_face_key = None;
        }
        Ok(true)
    }

    pub(super) fn commit_repair_stitch(&mut self) -> Result<bool, String> {
        let Some((document, feature)) = self
            .create_features
            .repair_bodies
            .env
            .as_ref()
            .map(|env| (env.document, env.feature))
        else {
            return Ok(false);
        };
        let def = self.current_repair_def(document, feature)?;
        let mut ops = def.operations().to_vec();
        ops.push(RepairBodyOperation::StitchBody {
            tolerance_cm: 0.01,
            result_name: "Base3".into(),
        });
        let next = build_repair_def(&def, ops, RepairBodyStatus::Unchecked)?;
        self.update_repair_feature(document, feature, "Stitch", next)?;
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.stitch_body_selected = false;
            env.active_tool = GuiRepairToolKind::None;
        }
        Ok(true)
    }

    pub(super) fn apply_repair_reverse_normal(&mut self) -> Result<bool, String> {
        let Some((document, feature, face_index)) = self
            .create_features
            .repair_bodies
            .env
            .as_ref()
            .and_then(|env| Some((env.document, env.feature, env.selected_face_index?)))
        else {
            return Ok(false);
        };
        let def = self.current_repair_def(document, feature)?;
        let mut ops = def.operations().to_vec();
        ops.push(RepairBodyOperation::ReverseNormalFace { face_index });
        let provisional = build_repair_def(&def, ops.clone(), RepairBodyStatus::Unchecked)?;
        self.update_repair_feature(document, feature, "Reverse Normal", provisional)?;
        let issues = self.diagnose_current_issues(document, feature)?;
        let status = if issues == 0 {
            RepairBodyStatus::Valid
        } else {
            RepairBodyStatus::Warning {
                orientation_issues: issues,
            }
        };
        let final_def = build_repair_def(&def, ops, status)?;
        self.update_repair_feature(document, feature, "Reverse Normal", final_def)?;
        Ok(true)
    }

    pub(super) fn analyze_repair_heal(&mut self, allowable_change_mm: f64) -> Result<bool, String> {
        let Some((document, feature)) = self
            .create_features
            .repair_bodies
            .env
            .as_ref()
            .map(|env| (env.document, env.feature))
        else {
            return Ok(false);
        };
        let issues = self.diagnose_current_issues(document, feature)?;
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.heal_allowable_change_mm = allowable_change_mm;
            env.heal_analyzed_fixed = Some((issues, allowable_change_mm));
        }
        Ok(true)
    }

    pub(super) fn commit_repair_heal(&mut self, allowable_change_mm: f64) -> Result<bool, String> {
        let Some((document, feature)) = self
            .create_features
            .repair_bodies
            .env
            .as_ref()
            .map(|env| (env.document, env.feature))
        else {
            return Ok(false);
        };
        let def = self.current_repair_def(document, feature)?;
        let mut ops = def.operations().to_vec();
        ops.push(RepairBodyOperation::HealErrors {
            allowable_change_cm: allowable_change_mm * 0.1,
        });
        let next = build_repair_def(&def, ops, RepairBodyStatus::Valid)?;
        self.update_repair_feature(document, feature, "Heal Errors", next)?;
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.heal_allowable_change_mm = allowable_change_mm;
            env.heal_selected_bodies = 0;
            env.heal_analyzed_fixed = None;
            env.active_tool = GuiRepairToolKind::None;
        }
        Ok(true)
    }
}
