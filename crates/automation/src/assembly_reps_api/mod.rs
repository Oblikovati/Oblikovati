// SPDX-License-Identifier: GPL-2.0-only
//! Delegation shim for Wave 3B assembly wire methods onto `oblikovati_assembly::AssemblyCommandSlice` (#4308).

use crate::assembly_api::state::{active_assembly, read_state, write_state};
use oblikovati_api::{Error, wire::*};
use oblikovati_assembly::AssemblyCommandSlice;
use oblikovati_model::{
    history::DocumentSnapshot,
    resource::{DocumentResource, ResourceContents},
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

const ASSEMBLY_REPS_STATE_KEY: &str = "__oblikovati_assembly_reps_state__";

/// All 14 `assemblyFeatures.*` wire methods.
pub const ASSEMBLY_FEATURE_METHODS: [&str; 14] = [
    METHOD_ASSEMBLY_FEATURES_ADD,
    METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
    METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
    METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
    METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
    METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
    METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
    METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
    METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
    METHOD_ASSEMBLY_FEATURES_EDIT,
    METHOD_ASSEMBLY_FEATURES_LIST,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
    METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED,
];

/// All 7 `designReps.*` wire methods.
pub const DESIGN_REP_METHODS: [&str; 7] = [
    METHOD_DESIGN_REPS_ACTIVATE,
    METHOD_DESIGN_REPS_ADD_SECTION,
    METHOD_DESIGN_REPS_CAPTURE,
    METHOD_DESIGN_REPS_DELETE,
    METHOD_DESIGN_REPS_LIST,
    METHOD_DESIGN_REPS_SET_APPEARANCE,
    METHOD_DESIGN_REPS_SET_VISIBILITY,
];

/// All 6 `positionalReps.*` wire methods.
pub const POSITIONAL_REP_METHODS: [&str; 6] = [
    METHOD_POSITIONAL_REPS_ACTIVATE,
    METHOD_POSITIONAL_REPS_CAPTURE,
    METHOD_POSITIONAL_REPS_DELETE,
    METHOD_POSITIONAL_REPS_LIST,
    METHOD_POSITIONAL_REPS_SET_FLEXIBLE,
    METHOD_POSITIONAL_REPS_SET_OVERRIDE,
];

/// All 5 `lodReps.*` wire methods.
pub const LOD_REP_METHODS: [&str; 5] = [
    METHOD_LOD_REPS_ACTIVATE,
    METHOD_LOD_REPS_CAPTURE,
    METHOD_LOD_REPS_DELETE,
    METHOD_LOD_REPS_LIST,
    METHOD_LOD_REPS_SET_SUPPRESSED,
];

/// All 5 `contactSets.*` wire methods.
pub const CONTACT_SET_METHODS: [&str; 5] = [
    METHOD_CONTACT_SETS_ADD_MEMBER,
    METHOD_CONTACT_SETS_CREATE,
    METHOD_CONTACT_SETS_DELETE,
    METHOD_CONTACT_SETS_LIST,
    METHOD_CONTACT_SETS_REMOVE_MEMBER,
];

/// All 2 `contactSolver.*` wire methods.
pub const CONTACT_SOLVER_METHODS: [&str; 2] = [
    METHOD_CONTACT_SOLVER_SET_ENABLED,
    METHOD_CONTACT_SOLVER_STATUS,
];

/// All 4 `dsJoints.*` wire methods.
pub const DS_JOINT_METHODS: [&str; 4] = [
    METHOD_DS_JOINTS_ADD,
    METHOD_DS_JOINTS_DELETE,
    METHOD_DS_JOINTS_LIST,
    METHOD_DS_JOINTS_SET_IMPOSED_MOTION,
];

/// The `assemblyDrive.*` wire method.
pub const ASSEMBLY_DRIVE_METHODS: [&str; 1] = [METHOD_ASSEMBLY_DRIVE_PREVIEW];

/// Report whether `method` belongs to one of the 8 Wave 3B assembly API namespaces.
pub(crate) fn handles(method: &str) -> bool {
    AssemblyCommandSlice::handles_reps_method(method)
}

/// Dispatch one Wave 3B assembly feature, representation, contact, DS-joint, or drive request.
pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, method)?;
    let req_str = if request.is_empty() {
        "{}"
    } else {
        std::str::from_utf8(request).map_err(|e| Error(format!("{method}: invalid UTF-8: {e}")))?
    };
    let Some(label) = AssemblyCommandSlice::reps_tx_label(method) else {
        let session = files
            .workspace()
            .session(owner)
            .map_err(|cause| Error(cause.to_string()))?;
        return run_on_snapshot(&mut session.snapshot().clone(), owner, method, req_str);
    };
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run(label, |snapshot, _| {
            run_on_snapshot(snapshot, owner, method, req_str)
        })
        .map_err(|cause| Error(cause.to_string()))
}

fn run_on_snapshot(
    snapshot: &mut DocumentSnapshot,
    owner: u64,
    method: &str,
    request_json: &str,
) -> Result<Vec<u8>, Error> {
    let mut state_json = read_reps_json(snapshot)?;
    let mut api = read_state(snapshot)?;
    let mut constraints: Vec<(u64, f64)> =
        api.constraints.iter().map(|c| (c.id, c.value)).collect();
    let mut joints: Vec<(u64, String, u64, f64, f64)> = api
        .joints
        .iter()
        .map(|j| {
            (
                j.id,
                j.kind.clone(),
                j.b.occurrence,
                j.linear_position,
                j.angular_position,
            )
        })
        .collect();
    let rows = snapshot
        .assembly
        .as_mut()
        .ok_or_else(|| Error(format!("{method}: document {owner} is not an assembly")))?;
    let reply = AssemblyCommandSlice::dispatch_reps_json(
        &mut state_json,
        rows.as_mut_slice(),
        api.end_of_features,
        constraints.as_mut_slice(),
        joints.as_mut_slice(),
        method,
        request_json,
    )
    .map_err(|e| Error(e.to_string()))?;
    if AssemblyCommandSlice::reps_tx_label(method).is_some() {
        for (c, (_, value)) in api.constraints.iter_mut().zip(constraints.iter()) {
            c.value = *value;
        }
        for (j, (_, _, _, linear, angular)) in api.joints.iter_mut().zip(joints.iter()) {
            j.linear_position = *linear;
            j.angular_position = *angular;
        }
        write_state(snapshot, &api)?;
        if let Some(json) = state_json {
            snapshot.resources.insert(
                ASSEMBLY_REPS_STATE_KEY.into(),
                DocumentResource {
                    kind: "OblikovatiAssemblyRepsState".into(),
                    origin: String::new(),
                    contents: ResourceContents::Utf8(json),
                },
            );
        }
    }
    Ok(reply.into_bytes())
}

fn read_reps_json(snapshot: &DocumentSnapshot) -> Result<Option<String>, Error> {
    let Some(resource) = snapshot.resources.get(ASSEMBLY_REPS_STATE_KEY) else {
        return Ok(None);
    };
    let ResourceContents::Utf8(json) = &resource.contents else {
        return Err(Error(
            "assembly reps state resource: expected UTF-8 JSON".into(),
        ));
    };
    Ok(Some(json.clone()))
}
