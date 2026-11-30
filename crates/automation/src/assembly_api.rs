// SPDX-License-Identifier: GPL-2.0-only
//! Wire-contract handlers for `assembly.*`, `assemblyConstraints.*`, and `assemblyJoints.*`.

mod bom;
pub(crate) mod constraints;
mod constraints_health;
mod derive;
mod joints;
pub(crate) mod math;
mod occurrences;
mod patterns;
mod replication;
pub(crate) mod state;

use oblikovati_api::{Error, wire::*};
use oblikovati_model::identity::GuidSource;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Newly wired `assembly.*` methods beyond the core 8 placement/edit methods.
pub const ASSEMBLY_API_METHODS: [&str; 27] = [
    METHOD_ASSEMBLY_ADD_VIRTUAL,
    METHOD_ASSEMBLY_BOM_EXPORT,
    METHOD_ASSEMBLY_BOM_VIEW,
    METHOD_ASSEMBLY_COPY,
    METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
    METHOD_ASSEMBLY_DERIVE_CREATE,
    METHOD_ASSEMBLY_DERIVE_STATUS,
    METHOD_ASSEMBLY_DERIVE_UPDATE,
    METHOD_ASSEMBLY_GET_END_OF_FEATURES,
    METHOD_ASSEMBLY_MIRROR,
    METHOD_ASSEMBLY_MIRROR_INTO_PART,
    METHOD_ASSEMBLY_OPTIONS_GET,
    METHOD_ASSEMBLY_OPTIONS_SET,
    METHOD_ASSEMBLY_PATTERN_CREATE,
    METHOD_ASSEMBLY_PATTERN_DELETE,
    METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
    METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
    METHOD_ASSEMBLY_PATTERN_LIST,
    METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED,
    METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
    METHOD_ASSEMBLY_SET_END_OF_FEATURES,
    METHOD_ASSEMBLY_SET_FLEXIBLE,
    METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
    METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
    METHOD_ASSEMBLY_SET_VISIBLE,
    METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
    METHOD_ASSEMBLY_SUBSTITUTE,
];

/// All `assemblyConstraints.*` wire methods.
pub const ASSEMBLY_CONSTRAINT_METHODS: [&str; 17] = [
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
    METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
    METHOD_ASSEMBLY_CONSTRAINTS_HEALTH,
    METHOD_ASSEMBLY_CONSTRAINTS_LIST,
    METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
    METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
    METHOD_ASSEMBLY_CONSTRAINTS_SOLVE,
];

/// All `assemblyJoints.*` wire methods.
pub const ASSEMBLY_JOINT_METHODS: [&str; 12] = [
    METHOD_ASSEMBLY_JOINTS_ADD_BALL,
    METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
    METHOD_ASSEMBLY_JOINTS_ADD_PLANAR,
    METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
    METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
    METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
    METHOD_ASSEMBLY_JOINTS_DELETE,
    METHOD_ASSEMBLY_JOINTS_LIST,
    METHOD_ASSEMBLY_JOINTS_SET_FLIP,
    METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
    METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
    METHOD_ASSEMBLY_JOINTS_SET_STATE,
];

/// Report whether `method` belongs to one of the assembly API groups handled by this module.
pub(crate) fn handles(method: &str) -> bool {
    ASSEMBLY_API_METHODS.contains(&method)
        || ASSEMBLY_CONSTRAINT_METHODS.contains(&method)
        || ASSEMBLY_JOINT_METHODS.contains(&method)
}

/// Dispatch one `assembly.*`, `assemblyConstraints.*`, or `assemblyJoints.*` request.
pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    source: &mut dyn GuidSource,
    version: &str,
    observers: &mut Option<&mut dyn crate::DocumentObserverFactory<Observer = O>>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if ASSEMBLY_CONSTRAINT_METHODS.contains(&method) {
        return constraints::apply(files, method, request);
    }
    if ASSEMBLY_JOINT_METHODS.contains(&method) {
        return joints::apply(files, method, request);
    }
    match method {
        METHOD_ASSEMBLY_ADD_VIRTUAL
        | METHOD_ASSEMBLY_SET_VISIBLE
        | METHOD_ASSEMBLY_SET_OCCURRENCE_STATE
        | METHOD_ASSEMBLY_SET_FLEXIBLE
        | METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD
        | METHOD_ASSEMBLY_OPTIONS_GET
        | METHOD_ASSEMBLY_OPTIONS_SET
        | METHOD_ASSEMBLY_GET_END_OF_FEATURES
        | METHOD_ASSEMBLY_SET_END_OF_FEATURES => occurrences::apply(files, method, request),
        METHOD_ASSEMBLY_BOM_VIEW
        | METHOD_ASSEMBLY_BOM_EXPORT
        | METHOD_ASSEMBLY_SET_BOM_STRUCTURE => bom::apply(files, method, request),
        METHOD_ASSEMBLY_PATTERN_CREATE
        | METHOD_ASSEMBLY_PATTERN_LIST
        | METHOD_ASSEMBLY_PATTERN_DELETE
        | METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED
        | METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS
        | METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION => patterns::apply(files, method, request),
        METHOD_ASSEMBLY_COPY
        | METHOD_ASSEMBLY_MIRROR
        | METHOD_ASSEMBLY_MIRROR_INTO_PART
        | METHOD_ASSEMBLY_SUBSTITUTE => {
            replication::apply(files, source, version, observers, method, request)
        }
        METHOD_ASSEMBLY_DERIVE_CREATE
        | METHOD_ASSEMBLY_SHRINKWRAP_CREATE
        | METHOD_ASSEMBLY_DERIVE_STATUS
        | METHOD_ASSEMBLY_DERIVE_UPDATE
        | METHOD_ASSEMBLY_DERIVE_BREAK_LINK => derive::apply(files, method, request),
        _ => Err(Error(format!("unsupported assembly API method {method:?}"))),
    }
}
