// SPDX-License-Identifier: GPL-2.0-only
//! Detached blend construction and exact kernel history (#4045, #4046).
use super::*;
use crate::identity::ReferenceEnvelope;
use martensite_tkfillet::brep_fillet_api::BRepFilletAPIMakeChamfer;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
mod blend_helpers;
mod body_closure;
mod chamfer_v2;
pub(super) mod combine;
mod delete_face;
mod diagnostics;
mod direct_edit;
mod draft;
mod draft_fallback;
mod draft_fallback_geom;
mod extend_surface;
mod extend_surface_geom;
pub(super) mod extrusion_boolean;
mod face_chain;
mod face_offset;
mod face_shells;
mod face_volume;
mod fillet_topology;
mod fillet_v2;
pub(super) mod finish;
mod hole;
pub(in crate::kernel::prism::named) mod incremental_check;
mod input_helpers;
pub(super) mod mark;
mod refusal;
mod repair_bodies;
mod repair_bodies_diag;
mod replace_face;
mod replace_face_geom;
pub(super) mod rigid_motion;
pub(super) mod ruled_surface;
pub(super) mod sculpt;
mod shell;
mod slot;
mod solid_boolean;
mod split;
mod split_tool;
pub(super) mod stitch;
mod stitch_detach;
mod surface_trim;
mod thicken_offset;
mod thicken_offset_chain;
pub(super) mod thread;
mod thread_overlay;
mod tolerances;
mod void_fill;

#[cfg(test)]
pub use finish::finish_appearance_rgba;
pub use mark::{MarkEligibility, check_mark_eligibility};

pub(crate) use face_chain::{FaceChain, FaceGraph};
pub use refusal::BlendRefusal;
pub use rigid_motion::RigidMotion;

#[cfg(test)]
pub use sculpt::preview_sculpt_curves;
#[cfg(test)]
pub use stitch::analyze_stitch_surfaces;
pub(crate) use stitch::stitch_shapes;

mod naming;
pub(super) use delete_face::DeleteFaceRequest;
pub(super) use draft::DraftRequest;
pub(super) use hole::{HoleRequest, build_hole_tool};
pub(super) use slot::{SlotRequest, build_slot_tools};
mod queries;
use blend_helpers::{
    build_candidate, build_standalone_candidate, copy_named_sources, history_record,
    named_edge_source, validate_inputs, validate_selected_edges,
};
pub use naming::BlendNamedTopology;
pub(crate) use naming::{MirrorTopologySpec, PreservedDerivedBody};
type SplitTopologyNames = std::collections::BTreeMap<Vec<u8>, Vec<Vec<u8>>>;

/// A validated detached result and its input history, before assigning result names.
pub struct BlendCandidate {
    resolution: Option<PrismResolution>,
    achieved_tolerance: Option<PrismAchievedTolerance>,
    shape: Shape,
    history: Vec<BlendHistoryRecord>,
    source_bodies: Vec<Vec<u8>>,
    body_parent: Vec<u8>,
    primary_body: Vec<u8>,
    inherited_deleted: Vec<Vec<u8>>,
    inherited_splits: SplitTopologyNames,
    document: DocumentGuid,
    scope: EvaluationScope,
    cached_properties: Option<incremental_check::CachedBooleanProperties>,
    allow_split: bool,
}

/// The kernel history for one exact named input entity.
pub struct BlendHistoryRecord {
    name: Vec<u8>,
    source: Shape,
    generated: Vec<Shape>,
    modified: Vec<Shape>,
    deleted: bool,
    transient: bool,
}

impl BlendCandidate {
    pub(in crate::kernel::prism::named) fn standalone(
        resolution: Option<PrismResolution>,
        shape: Shape,
        named_faces: &[(Vec<u8>, Shape)],
        body_key: Vec<u8>,
        document: DocumentGuid,
        scope: EvaluationScope,
    ) -> Self {
        build_standalone_candidate(resolution, shape, named_faces, body_key, document, scope)
    }

    pub(in crate::kernel::prism::named) fn with_body_parent(mut self, key: &[u8]) -> Self {
        self.body_parent = key.to_vec();
        self
    }
    /// Read input records in name order; example: `candidate.history()`.
    pub fn history(&self) -> &[BlendHistoryRecord] {
        &self.history
    }
    /// Integrate the detached result analytically; example: `candidate.volume()?`.
    pub fn volume(&self) -> Result<f64, String> {
        crate::kernel::checked_shape::analytic_properties(&self.shape, "fillet candidate")
            .map(|properties| properties.volume)
            .map_err(|cause| cause.to_string())
    }
}

impl BlendHistoryRecord {
    /// Read the input name; example: `record.name()`.
    pub fn name(&self) -> &[u8] {
        &self.name
    }
    /// Count generated entities; example: `record.generated_count()`.
    pub fn generated_count(&self) -> usize {
        self.generated.len()
    }
    /// Count modified entities; example: `record.modified_count()`.
    pub fn modified_count(&self) -> usize {
        self.modified.len()
    }
    /// Report kernel deletion; example: `record.is_deleted()`.
    pub fn is_deleted(&self) -> bool {
        self.deleted
    }
}

impl NamedPrismSnapshot {
    /// Construct a detached candidate from exact current edge names.
    /// Example: `body.fillet_candidate(&history, document, &[edge_key], 0.1)?`.
    pub fn fillet_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: &[Vec<u8>],
        radius: f64,
    ) -> Result<BlendCandidate, BlendRefusal> {
        self.blend_candidate(history, document, edges, BlendOperation::Fillet(radius))
    }

    /// Construct a detached equal-distance chamfer from current named edges.
    /// Example: `body.chamfer_candidate(&history, document, &[edge_key], 0.1)?`.
    pub fn chamfer_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: &[Vec<u8>],
        distance: f64,
    ) -> Result<BlendCandidate, BlendRefusal> {
        self.blend_candidate(history, document, edges, BlendOperation::Chamfer(distance))
    }

    fn blend_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: &[Vec<u8>],
        operation: BlendOperation,
    ) -> Result<BlendCandidate, BlendRefusal> {
        validate_inputs(edges, operation.distance())?;
        let input = self.blend_input_topology(history, document)?;
        build_candidate(input, history, document, edges, operation)
    }

    pub(in crate::kernel::prism::named) fn blend_sources(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<(Vec<u8>, Shape)>, String> {
        let mut sources = self.blend_face_sources(history, document)?;
        sources.extend(self.blend_lower_sources(history, document)?);
        sources.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(sources)
    }

    fn blend_face_sources(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<(Vec<u8>, Shape)>, String> {
        let mut sources = Vec::new();
        for key in self.bindings.encoded_keys(history, document)? {
            let kind = ReferenceEnvelope::decode(key)
                .map_err(|e| e.to_string())?
                .kind;
            if let Some(role) = self.bindings.bind(history, document, key, kind)? {
                sources.push((key.to_vec(), unique_face(&self.snapshot, *role)?.clone()));
            }
        }
        Ok(sources)
    }

    fn blend_lower_sources(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<(Vec<u8>, Shape)>, String> {
        let sub = self
            .subentity_bindings
            .as_ref()
            .ok_or("blend input: expected certified named edges and vertices")?;
        let mut sources = Vec::new();
        for key in sub.encoded_keys(history, document)? {
            let kind = decode_reference_kind(key)?;
            sources.push((
                key.to_vec(),
                sub.bind(history, document, key, kind)?.shape.clone(),
            ));
        }
        Ok(sources)
    }
}

fn decode_reference_kind(key: &[u8]) -> Result<u32, String> {
    Ok(ReferenceEnvelope::decode(key)
        .map_err(|e| e.to_string())?
        .kind)
}

struct BlendInputTopology<'a> {
    resolution: Option<PrismResolution>,
    body: &'a Shape,
    source: Vec<(Vec<u8>, Shape)>,
    source_bodies: Vec<Vec<u8>>,
    body_parent: Vec<u8>,
    primary_body: Vec<u8>,
    inherited_deleted: Vec<Vec<u8>>,
    inherited_splits: SplitTopologyNames,
}

#[derive(Clone, Copy)]
enum BlendOperation {
    Fillet(f64),
    Chamfer(f64),
}

impl BlendOperation {
    fn distance(self) -> f64 {
        match self {
            Self::Fillet(value) | Self::Chamfer(value) => value,
        }
    }
}
