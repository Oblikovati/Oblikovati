// SPDX-License-Identifier: GPL-2.0-only
//! Wire-contract handlers for `assemblyFeatures.*`, `designReps.*`, `positionalReps.*`,
//! `lodReps.*`, `contactSets.*`, `contactSolver.*`, `dsJoints.*`, and `assemblyDrive.*`.

mod contact_ds_drive;
mod features;
mod features_edit;
mod reps;
mod reps_pos_lod;
mod state;

use oblikovati_api::{Error, wire::*};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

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
    ASSEMBLY_FEATURE_METHODS.contains(&method)
        || DESIGN_REP_METHODS.contains(&method)
        || POSITIONAL_REP_METHODS.contains(&method)
        || LOD_REP_METHODS.contains(&method)
        || CONTACT_SET_METHODS.contains(&method)
        || CONTACT_SOLVER_METHODS.contains(&method)
        || DS_JOINT_METHODS.contains(&method)
        || ASSEMBLY_DRIVE_METHODS.contains(&method)
}

/// Dispatch one Wave 3B assembly feature, representation, contact, DS-joint, or drive request.
pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if ASSEMBLY_FEATURE_METHODS.contains(&method) {
        return features::apply(files, method, request);
    }
    if DESIGN_REP_METHODS.contains(&method)
        || POSITIONAL_REP_METHODS.contains(&method)
        || LOD_REP_METHODS.contains(&method)
    {
        return reps::apply(files, method, request);
    }
    contact_ds_drive::apply(files, method, request)
}
