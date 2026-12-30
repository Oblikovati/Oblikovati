// SPDX-License-Identifier: GPL-2.0-only
//! Identify sketches and datums that need ordered named-part recompute.
use super::PartFeatureDefinition;
use crate::{
    document_sketch::SketchPlacement, feature::work_plane::WorkPlaneReference,
    history::DocumentSnapshot,
};

impl DocumentSnapshot {
    /// Identify inputs that need named-part replay before publication.
    /// Example: `snapshot.requires_named_part_replay()` before recompute.
    pub fn requires_named_part_replay(&self) -> bool {
        self.sketches.sketches().iter().any(|s| {
            sketch_needs_named_replay(
                s.placement(),
                s.frame_edit().and_then(|e| e.origin.as_ref()),
            )
        }) || self
            .work_geometry
            .features()
            .iter()
            .any(|f| feature_requires_named_part_replay(f.definition()))
    }
}

fn sketch_needs_named_replay(
    placement: SketchPlacement,
    origin: Option<&crate::document_sketch::SketchFrameOrigin>,
) -> bool {
    matches!(
        placement,
        SketchPlacement::Face(_) | SketchPlacement::WrappedCylinder(_)
    ) || matches!(
        origin,
        Some(crate::document_sketch::SketchFrameOrigin::Topology(_))
    )
}

fn feature_requires_named_part_replay(definition: &PartFeatureDefinition) -> bool {
    match definition {
        PartFeatureDefinition::WorkPoint(d) => d.requires_named_part_replay(),
        PartFeatureDefinition::WorkAxis(d) => d.requires_topology(),
        PartFeatureDefinition::Ucs(d) => d.requires_topology(),
        PartFeatureDefinition::WorkPlaneExtended(d) => d.requires_topology(),
        PartFeatureDefinition::Offset { base, .. } => is_face_plane_ref(base),
        PartFeatureDefinition::ParallelThroughPoint(s) => is_face_plane_ref(&s.base),
        PartFeatureDefinition::AtAngleAboutAxis(s) => is_face_plane_ref(&s.base),
        _ => false,
    }
}

fn is_face_plane_ref(reference: &WorkPlaneReference) -> bool {
    matches!(
        reference,
        WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_)
    )
}
