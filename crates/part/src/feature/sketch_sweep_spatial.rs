// SPDX-License-Identifier: GPL-2.0-only
//! Spatial 3D sketch validation and read-footprint helpers for `SketchSweepDefinition` (#4190).
use super::{FeatureReadKey, SketchDirectedCurve, SketchSweepError};
use crate::{history::DocumentSnapshot, sketch::SketchEntityId, spatial_sketch::SpatialSketch};
use std::collections::BTreeSet;

/// Append linked parent 2D sketch read keys for a spatial sketch.
pub(crate) fn extend_spatial_reads(
    snapshot: &DocumentSnapshot,
    spatial: &SpatialSketch,
    keys: &mut BTreeSet<FeatureReadKey>,
    unattributed: &mut bool,
) {
    for parent_id in spatial.linked_planar_sketches() {
        keys.insert(FeatureReadKey::Sketch(parent_id.0));
        if let Ok(parent) = snapshot.sketches.get(parent_id) {
            keys.extend(parent.read_footprint().keys());
            *unattributed |= parent.read_footprint().has_unattributed_reads();
        }
    }
}

/// Validate that every directed curve in `curves` names a non-construction 3D curve in `spatial`.
pub(super) fn validate_spatial_path(
    spatial: &SpatialSketch,
    curves: &[SketchDirectedCurve],
) -> Result<(), SketchSweepError> {
    for member in curves {
        if !is_regular_spatial_sweep_curve(spatial, member.curve) {
            return Err(SketchSweepError::Definition(format!(
                "sweep spatial sketch {:?} entity {:?}: expected a non-construction 3D curve",
                spatial.id(),
                member.curve
            )));
        }
    }
    Ok(())
}

/// Check if `id` resolves to any non-construction 3D path curve in `spatial`.
pub(super) fn is_regular_spatial_sweep_curve(spatial: &SpatialSketch, id: SketchEntityId) -> bool {
    is_analytic_or_freeform_curve(spatial, id) || is_derived_spatial_curve(spatial, id)
}

fn is_analytic_or_freeform_curve(spatial: &SpatialSketch, id: SketchEntityId) -> bool {
    spatial.helix(id).is_some()
        || spatial
            .lines()
            .iter()
            .any(|l| l.id == id && !l.construction)
        || spatial.arcs().iter().any(|a| a.id == id && !a.construction)
        || spatial
            .splines()
            .iter()
            .any(|s| s.id == id && !s.construction)
        || spatial
            .equation_curves()
            .iter()
            .any(|e| e.id == id && !e.construction)
}

fn is_derived_spatial_curve(spatial: &SpatialSketch, id: SketchEntityId) -> bool {
    spatial
        .included_curves()
        .iter()
        .any(|c| c.id == id && !c.construction)
        || spatial.projected_curves().iter().any(|c| c.id == id)
        || spatial
            .intersection_curves()
            .iter()
            .any(|c| c.id == id && !c.construction)
        || spatial
            .curves_on_face()
            .iter()
            .any(|c| c.id == id && !c.construction)
}
