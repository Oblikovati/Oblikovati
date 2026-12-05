// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `features.dependencies` (G13, #4251): reports typed upstream
//! feature/sketch/parameter/work-plane IDs from `feature.reads()` and downstream
//! dependent feature/sketch IDs across `work_geometry` and `sketches`.

use crate::{Error, decode, encode, part_owner::active_part};
pub use oblikovati_api::wire::METHOD_FEATURES_DEPENDENCIES;
use oblikovati_api::wire::{FeatureDependenciesArgs, FeatureDependenciesResult};
use oblikovati_model::feature::{FeatureId, FeatureReadKey};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeSet;

pub(crate) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: FeatureDependenciesArgs = decode(METHOD_FEATURES_DEPENDENCIES, encoded)?;
    let document = if args.document > 0 {
        args.document
    } else {
        active_part(files)?
    };
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let target_id = FeatureId(args.id);
    let feature = snapshot
        .work_geometry
        .get(target_id)
        .map_err(|cause| Error(format!("features.dependencies id {}: {cause}", args.id)))?;

    let mut feature_ids = BTreeSet::new();
    let mut sketch_ids = BTreeSet::new();
    let mut parameter_ids = BTreeSet::new();
    let mut work_plane_ids = BTreeSet::new();

    for key in feature.reads().keys() {
        match *key {
            FeatureReadKey::Feature(fid) => {
                if fid == target_id {
                    continue;
                }
                let is_plane = snapshot
                    .work_geometry
                    .get(fid)
                    .is_ok_and(|f| f.definition().kind() == "work-plane");
                if is_plane {
                    work_plane_ids.insert(fid.0);
                } else {
                    feature_ids.insert(fid.0);
                }
            }
            FeatureReadKey::Sketch(sid) => {
                sketch_ids.insert(sid);
            }
            FeatureReadKey::Parameter(pid) => {
                parameter_ids.insert(pid);
            }
        }
    }

    let target_key = FeatureReadKey::Feature(target_id);
    let mut dependent_feature_ids = BTreeSet::new();
    for other in snapshot.work_geometry.features() {
        if other.id() != target_id && other.reads().keys().contains(&target_key) {
            dependent_feature_ids.insert(other.id().0);
        }
    }

    let mut dependent_sketch_ids = BTreeSet::new();
    for sketch in snapshot.sketches.sketches() {
        if sketch.read_footprint().keys().contains(&target_key) {
            dependent_sketch_ids.insert(sketch.id().0);
        }
    }

    let non_empty = |set: BTreeSet<u64>| (!set.is_empty()).then(|| set.into_iter().collect());
    encode(&FeatureDependenciesResult {
        id: args.id,
        feature_i_ds: non_empty(feature_ids),
        sketch_i_ds: non_empty(sketch_ids),
        parameter_i_ds: non_empty(parameter_ids),
        work_plane_i_ds: non_empty(work_plane_ids),
        dependent_feature_i_ds: non_empty(dependent_feature_ids),
        dependent_sketch_i_ds: non_empty(dependent_sketch_ids),
    })
}
