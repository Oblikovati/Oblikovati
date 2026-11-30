// SPDX-License-Identifier: GPL-2.0-only
//! Host-side sketch extensions: custom `.lin` line types, format modes, fill regions,
//! and two-phase `planMove` / `commitMove`.
use super::*;
use oblikovati_api::types::SketchFormatModes;
use oblikovati_model::sketch::{SketchEntityId, SketchSelectionTransform};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
struct LoadedLineType {
    line_type_name: String,
    full_file_name: String,
    pattern: Vec<f64>,
}

#[derive(Clone, Debug)]
struct PendingSketchMove {
    document: u64,
    sketch: DocumentSketchId,
    entities: Vec<SketchEntityId>,
    vector: [f64; 2],
    requires_dim_approval: bool,
    requires_geom_approval: bool,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
struct FillRegionEntry {
    entity_id: u64,
    seed: [f64; 2],
    style: String,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct SketchExtState {
    format_modes: SketchFormatModes,
    line_types: BTreeMap<(u64, u64), LoadedLineType>,
    fill_regions: BTreeMap<(u64, u64), Vec<FillRegionEntry>>,
    move_plans: BTreeMap<String, PendingSketchMove>,
    next_token: u64,
}

impl SketchExtState {
    pub(crate) fn get_format_modes(&self) -> Result<Vec<u8>, Error> {
        encode(&SketchFormatModesView {
            modes: self.format_modes.clone(),
        })
    }

    pub(crate) fn set_format_modes(
        &mut self,
        request: SketchFormatModesView,
    ) -> Result<Vec<u8>, Error> {
        self.format_modes = request.modes;
        self.get_format_modes()
    }

    pub(crate) fn get_custom_line_type<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &self,
        files: &FileWorkspace<O, W, F>,
        request: SketchArgs,
    ) -> Result<Vec<u8>, Error> {
        let (doc, sketch) = active_sketch(files, request.sketch_index)?;
        let key = (doc, sketch.0);
        let result = match self.line_types.get(&key) {
            Some(loaded) => SketchCustomLineTypeResult {
                loaded: true,
                line_type_name: loaded.line_type_name.clone(),
                full_file_name: loaded.full_file_name.clone(),
                pattern: Some(loaded.pattern.clone()),
            },
            None => SketchCustomLineTypeResult {
                loaded: false,
                line_type_name: String::new(),
                full_file_name: String::new(),
                pattern: None,
            },
        };
        encode(&result)
    }

    pub(crate) fn set_custom_line_type<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        request: SetSketchCustomLineTypeArgs,
    ) -> Result<Vec<u8>, Error> {
        let (doc, sketch) = active_sketch(files, request.sketch_index)?;
        let key = (doc, sketch.0);
        if request.line_type_name.trim().is_empty() {
            return Err(Error(format!(
                "sketch.setCustomLineType: lineTypeName is empty (want a definition name from {:?})",
                request.full_file_name
            )));
        }
        if let Some(existing) = self.line_types.get(&key)
            && !request.replace_existing
            && existing.line_type_name == request.line_type_name
        {
            return Err(Error(format!(
                "sketch.setCustomLineType: {:?} is already loaded and replaceExisting is false",
                request.line_type_name
            )));
        }
        let src = std::fs::read_to_string(&request.full_file_name).map_err(|cause| {
            Error(format!(
                "sketch.setCustomLineType: reading {:?}: {cause}",
                request.full_file_name
            ))
        })?;
        let defs = parse_lin(&src)?;
        let (name, pattern) = defs
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(&request.line_type_name))
            .ok_or_else(|| {
                Error(format!(
                    "sketch.setCustomLineType: {:?} has no definition named {:?} ({} definitions)",
                    request.full_file_name,
                    request.line_type_name,
                    defs.len()
                ))
            })?;
        let loaded = LoadedLineType {
            line_type_name: name.clone(),
            full_file_name: request.full_file_name,
            pattern: pattern.clone(),
        };
        self.line_types.insert(key, loaded.clone());
        encode(&SketchCustomLineTypeResult {
            loaded: true,
            line_type_name: loaded.line_type_name,
            full_file_name: loaded.full_file_name,
            pattern: Some(loaded.pattern),
        })
    }

    pub(crate) fn add_fill_region<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        request: AddFillRegionArgs,
    ) -> Result<Vec<u8>, Error> {
        let (document, sketch) = active_sketch(files, request.sketch_index)?;
        let seed = {
            let session = files.workspace().session(document).map_err(api_error)?;
            coordinates::working_pair(
                request.seed.as_deref().unwrap_or_default(),
                session.snapshot().parameters.units().working_scale(),
                "sketch.addFillRegion seed",
            )?
        };
        let entity_id = files
            .commands(document)
            .map_err(api_error)?
            .run("Add Sketch Fill Region", |_snapshot, ids| {
                ids.allocate_sketch_entity().map_err(api_error)
            })
            .map_err(api_error)?;
        self.fill_regions
            .entry((document, sketch.0))
            .or_default()
            .push(FillRegionEntry {
                entity_id: entity_id.0,
                seed,
                style: request.style,
            });
        encode(&AddEntityIDResult {
            entity_id: entity_id.0,
        })
    }

    pub(crate) fn plan_move<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        request: PlanSketchMoveArgs,
    ) -> Result<Vec<u8>, Error> {
        let (document, sketch) = active_sketch(files, request.sketch_index)?;
        let raw_entities = request.entities.unwrap_or_default();
        if raw_entities.is_empty() {
            return Err(Error("sketch.planMove: entities list is empty".into()));
        }
        let session = files.workspace().session(document).map_err(api_error)?;
        let snapshot = session.snapshot();
        let vector = coordinates::working_pair(
            request.vector.as_deref().unwrap_or_default(),
            snapshot.parameters.units().working_scale(),
            "sketch.planMove vector",
        )?;
        let entities: Vec<SketchEntityId> = raw_entities.into_iter().map(SketchEntityId).collect();
        let dim_policy = request.dimension_policy.0.as_ref();
        let geom_policy = request.geometric_policy.0.as_ref();
        if !matches!(dim_policy, "" | "always" | "never" | "prompt") {
            return Err(Error(format!(
                "sketch.planMove: unknown dimensionPolicy {dim_policy:?}"
            )));
        }
        if !matches!(geom_policy, "" | "always" | "never" | "prompt") {
            return Err(Error(format!(
                "sketch.planMove: unknown geometricPolicy {geom_policy:?}"
            )));
        }
        let requires_dim_approval = dim_policy == "prompt";
        let requires_geom_approval = geom_policy == "prompt";
        self.next_token = self.next_token.saturating_add(1);
        let token = format!("move-{}", self.next_token);
        self.move_plans.insert(
            token.clone(),
            PendingSketchMove {
                document,
                sketch,
                entities,
                vector,
                requires_dim_approval,
                requires_geom_approval,
            },
        );
        encode(&PlanSketchMoveResult {
            token,
            dimensions: Some(Vec::new()),
            geometric: Some(Vec::new()),
        })
    }

    pub(crate) fn commit_move<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        request: CommitSketchMoveArgs,
    ) -> Result<Vec<u8>, Error> {
        let plan = self.move_plans.remove(&request.token).ok_or_else(|| {
            Error(format!(
                "sketch.commitMove: unknown or expired move token {:?}",
                request.token
            ))
        })?;
        if (plan.requires_dim_approval && !request.approve_dimensions)
            || (plan.requires_geom_approval && !request.approve_geometric)
        {
            return encode(&CommitSketchMoveResult { committed: false });
        }
        let mut commands = files.commands(plan.document).map_err(api_error)?;
        commands
            .transform_sketch_entities_projected(
                plan.sketch,
                &plan.entities,
                SketchSelectionTransform::Move(plan.vector),
                |res| res.map_err(api_error),
            )
            .map_err(api_error)?;
        encode(&CommitSketchMoveResult { committed: true })
    }
}

fn parse_lin(src: &str) -> Result<Vec<(String, Vec<f64>)>, Error> {
    let mut defs = Vec::new();
    let mut current_name: Option<String> = None;
    for raw_line in src.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('*') {
            let name = rest.split(',').next().unwrap_or("").trim().to_string();
            if !name.is_empty() {
                current_name = Some(name);
            }
            continue;
        }
        if let Some(name) = current_name.take() {
            let mut pattern = Vec::new();
            let mut parts = line.split(',');
            let first = parts.next().unwrap_or("").trim();
            if !first.eq_ignore_ascii_case("A")
                && let Ok(val) = first.parse::<f64>()
                && val.is_finite()
            {
                pattern.push(val);
            }
            for part in parts {
                let trimmed = part.trim();
                if let Ok(val) = trimmed.parse::<f64>()
                    && val.is_finite()
                {
                    pattern.push(val);
                }
            }
            defs.push((name, pattern));
        }
    }
    if defs.is_empty() {
        return Err(Error(
            "sketch.setCustomLineType: no linetype definitions found in .lin file".into(),
        ));
    }
    Ok(defs)
}
