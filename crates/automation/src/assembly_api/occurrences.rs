// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for occurrence virtual/visibility/state/flexibility, options, and end-of-features.

use super::math::matrix_or_identity;
use super::state::{
    StoredAssemblyOptions, active_assembly, commit_occurrence, locate_occurrence,
    next_occurrence_id, read_state, write_state,
};
use crate::{decode, encode, file_queries::assembly as query_assembly};
use oblikovati_api::{Error, wire::*};
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_ADD_VIRTUAL => add_virtual(files, decode(method, request)?),
        METHOD_ASSEMBLY_SET_VISIBLE => set_visible(files, decode(method, request)?),
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE => {
            set_occurrence_state(files, decode(method, request)?)
        }
        METHOD_ASSEMBLY_SET_FLEXIBLE => set_flexible(files, decode(method, request)?),
        METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD => set_flexible_child(files, decode(method, request)?),
        METHOD_ASSEMBLY_OPTIONS_GET => options_get(files),
        METHOD_ASSEMBLY_OPTIONS_SET => options_set(files, decode(method, request)?),
        METHOD_ASSEMBLY_GET_END_OF_FEATURES => get_end_of_features(files),
        METHOD_ASSEMBLY_SET_END_OF_FEATURES => set_end_of_features(files, decode(method, request)?),
        _ => Err(Error(format!("unsupported assembly method {method:?}"))),
    }
}

fn add_virtual<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddVirtualArgs,
) -> Result<Vec<u8>, Error> {
    if args.name.trim().is_empty() {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_ADD_VIRTUAL}: a virtual component needs a name"
        )));
    }
    let structure = normalize_virtual_structure(&args.structure)?;
    let owner = active_assembly(files, METHOD_ASSEMBLY_ADD_VIRTUAL)?;
    let transform = matrix_or_identity(&args.transform);
    let created = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Add Virtual Component", |snapshot, ids| {
            let rows = snapshot
                .assembly
                .as_mut()
                .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
            let id = next_occurrence_id(rows, ids)?;
            let recipe = AssemblyOccurrenceRecipe {
                session_id: id,
                name: args.name.clone(),
                transform: transform.cells.to_vec(),
                virtual_: true,
                virtual_part_number: args.part_number.clone(),
                virtual_structure: structure.into(),
                ..Default::default()
            };
            rows.push(recipe.clone());
            Ok::<AssemblyOccurrenceRecipe, Error>(recipe)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    let occurrence = query_assembly::occurrence_info(&created, None)?;
    encode(&OccurrenceResult { occurrence })
}

fn normalize_virtual_structure(raw: &str) -> Result<&'static str, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok("normal");
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "normal" => Ok("normal"),
        "phantom" => Ok("phantom"),
        "reference" => Ok("reference"),
        "purchased" => Ok("purchased"),
        "inseparable" => Ok("inseparable"),
        _ => Err(Error(format!(
            "{METHOD_ASSEMBLY_ADD_VIRTUAL}: invalid BOM structure {raw:?}"
        ))),
    }
}

fn set_visible<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetVisibleOccurrenceArgs,
) -> Result<Vec<u8>, Error> {
    let (owner, ordinal, mut candidate) =
        locate_occurrence(files, args.id, METHOD_ASSEMBLY_SET_VISIBLE)?;
    candidate.hidden = !args.visible;
    let label = if args.visible {
        "Show Component"
    } else {
        "Hide Component"
    };
    commit_occurrence(files, owner, ordinal, candidate.clone(), label)?;
    let occurrence = query_assembly::occurrence(files, owner, &candidate, 0)?;
    encode(&OccurrenceResult { occurrence })
}

fn set_occurrence_state<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetOccurrenceStateArgs,
) -> Result<Vec<u8>, Error> {
    let (owner, ordinal, mut candidate) =
        locate_occurrence(files, args.id, METHOD_ASSEMBLY_SET_OCCURRENCE_STATE)?;
    if let Some(transparent) = args.transparent {
        candidate.transparent = *transparent;
    }
    if let Some(opacity) = args.opacity {
        candidate.opacity = *opacity;
    }
    if let Some(enabled) = args.enabled {
        candidate.disabled = !*enabled;
    }
    if let Some(excluded) = args.excluded {
        candidate.excluded = *excluded;
    }
    if let Some(reference) = args.reference {
        candidate.reference = *reference;
    }
    if let Some(contact_set) = args.contact_set {
        candidate.contact_set = *contact_set;
    }
    commit_occurrence(
        files,
        owner,
        ordinal,
        candidate.clone(),
        "Set Component State",
    )?;
    let occurrence = query_assembly::occurrence(files, owner, &candidate, 0)?;
    encode(&OccurrenceResult { occurrence })
}

fn set_flexible<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetFlexibleOccurrenceArgs,
) -> Result<Vec<u8>, Error> {
    let (owner, ordinal, mut candidate) =
        locate_occurrence(files, args.id, METHOD_ASSEMBLY_SET_FLEXIBLE)?;
    candidate.flexible = args.flexible;
    if args.flexible {
        candidate.adaptive = false;
    }
    commit_occurrence(files, owner, ordinal, candidate.clone(), "Set Flexible")?;
    let occurrence = query_assembly::occurrence(files, owner, &candidate, 0)?;
    encode(&OccurrenceResult { occurrence })
}

fn set_flexible_child<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetFlexibleChildArgs,
) -> Result<Vec<u8>, Error> {
    let (owner, ordinal, mut candidate) =
        locate_occurrence(files, args.occurrence, METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD)?;
    if !candidate.flexible {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD}: occurrence {} is not flexible",
            args.occurrence
        )));
    }
    if !sub_assembly_has_child(files, owner, &candidate, &args.child)? {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD}: flexible occurrence {} has no child named {:?}",
            args.occurrence, args.child
        )));
    }
    let transform = matrix_or_identity(&args.transform);
    candidate
        .child_transforms
        .insert(args.child, transform.cells.to_vec());
    commit_occurrence(files, owner, ordinal, candidate.clone(), "Set Flexible")?;
    let occurrence = query_assembly::occurrence(files, owner, &candidate, 0)?;
    encode(&OccurrenceResult { occurrence })
}

fn sub_assembly_has_child<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    occ: &AssemblyOccurrenceRecipe,
    child_name: &str,
) -> Result<bool, Error> {
    let Some(component) = occ.component_reference() else {
        return Ok(false);
    };
    let Some(target) = files.document_reference(owner, component) else {
        return Ok(false);
    };
    let session = files
        .workspace()
        .session(target)
        .map_err(|cause| Error(cause.to_string()))?;
    let Some(children) = session.snapshot().assembly.as_deref() else {
        return Ok(false);
    };
    Ok(children.iter().any(|child| child.name == child_name))
}

fn options_get<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_OPTIONS_GET)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_state(session.snapshot())?;
    encode(&AssemblyOptionsResult {
        options: options_to_wire(&state.options),
    })
}

fn options_set<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetAssemblyOptionsArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_OPTIONS_SET)?;
    let stored = options_from_wire(&args.options);
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Set Assembly Options", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            state.options = stored.clone();
            write_state(snapshot, &state)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyOptionsResult {
        options: options_to_wire(&stored),
    })
}

fn get_end_of_features<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_GET_END_OF_FEATURES)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_state(session.snapshot())?;
    encode(&EndOfFeaturesResult {
        position: state.end_of_features,
        rolled_back: state.end_of_features >= 0,
    })
}

fn set_end_of_features<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetEndOfFeaturesArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_SET_END_OF_FEATURES)?;
    let position = if args.position < 0 { -1 } else { args.position };
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Set End of Features", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            state.end_of_features = position;
            write_state(snapshot, &state)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyFeaturesResult {
        features: Some(Vec::new()),
        end_of_features: position,
        rolled_back: position >= 0,
    })
}

fn options_to_wire(o: &StoredAssemblyOptions) -> AssemblyOptions {
    AssemblyOptions {
        part_features_initially_adaptive: o.part_features_initially_adaptive,
        defer_update: o.defer_update,
        only_active_component_is_opaque: o.only_active_component_is_opaque,
        place_and_ground_first_component_at_origin: o.place_and_ground_first_component_at_origin,
        enable_constraint_redundancy_analysis: o.enable_constraint_redundancy_analysis,
        delete_component_pattern_sources: o.delete_component_pattern_sources,
        section_all_parts: o.section_all_parts,
        use_last_occurrence_orientation_for_placement: o
            .use_last_occurrence_orientation_for_placement,
        default_level_of_detail: o.default_level_of_detail.clone(),
        default_design_view: o.default_design_view.clone(),
    }
}

fn options_from_wire(o: &AssemblyOptions) -> StoredAssemblyOptions {
    StoredAssemblyOptions {
        part_features_initially_adaptive: o.part_features_initially_adaptive,
        defer_update: o.defer_update,
        only_active_component_is_opaque: o.only_active_component_is_opaque,
        place_and_ground_first_component_at_origin: o.place_and_ground_first_component_at_origin,
        enable_constraint_redundancy_analysis: o.enable_constraint_redundancy_analysis,
        delete_component_pattern_sources: o.delete_component_pattern_sources,
        section_all_parts: o.section_all_parts,
        use_last_occurrence_orientation_for_placement: o
            .use_last_occurrence_orientation_for_placement,
        default_level_of_detail: o.default_level_of_detail.clone(),
        default_design_view: o.default_design_view.clone(),
    }
}
