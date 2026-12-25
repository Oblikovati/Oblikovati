// SPDX-License-Identifier: GPL-2.0-only
//! Ordered evaluation of named prism and fillet bodies (#4045).
use super::*;
use crate::feature::{part::PartFeatureFailure, sketch_prism::ResolvedSketchPrism};
use std::collections::BTreeSet;
type NameLists = (Vec<Vec<u8>>, Vec<Vec<u8>>);

/// A named current solid produced by ordered Part replay.
#[derive(Clone)]
pub enum NamedSolid {
    Prism(Box<NamedPrismSnapshot>),
    Derived(Box<BlendNamedTopology>),
}

impl NamedSolid {
    /// Identify an uncapped surface result. Example: `body.is_surface()` before computing mass.
    pub fn is_surface(&self) -> bool {
        matches!(self, Self::Derived(body) if body.is_surface())
    }

    /// Capture a body without changing its document and generation guards.
    /// Example: `body.capture_current(&history, document)?` before a transaction.
    pub fn capture_current(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Self, String> {
        match self {
            Self::Prism(body) => Ok(Self::Prism(Box::new(
                body.capture_current(history, document)?,
            ))),
            Self::Derived(body) => Ok(Self::Derived(Box::new(
                body.capture_current(history, document)?,
            ))),
        }
    }
    /// Borrow the source prism when this result is a prism; example: `body.as_prism()`.
    pub fn as_prism(&self) -> Option<&NamedPrismSnapshot> {
        match self {
            Self::Prism(body) => Some(body),
            Self::Derived(_) => None,
        }
    }

    /// Resolve the supporting plane of a named planar face; example: `body.face_plane(&history, document, key)?`.
    pub fn face_plane(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<crate::sketch::SketchPlane, String> {
        match self {
            Self::Prism(body) => body.face_plane(history, document, key),
            Self::Derived(body) => body.face_plane(history, document, key),
        }
    }
    /// List the primary body and exact face keys; example: `body.reference_keys(&history, document)?`.
    pub fn reference_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut keys = self.face_reference_keys(history, document)?;
        keys.push(self.body_reference_key(history, document)?.to_vec());
        keys.sort();
        Ok(keys)
    }
    /// Compute visible face outlines from exact face names; example: `body.face_outlines(&history, document, None, options)?`.
    pub fn face_outlines(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        only: Option<&[u8]>,
        options: PrismMeshOptions,
    ) -> Result<Vec<[[f64; 3]; 2]>, String> {
        let keys = match only {
            Some(key) => vec![key.to_vec()],
            None => self.face_reference_keys(history, document)?,
        };
        let faces = keys
            .iter()
            .map(|key| self.native_face(history, document, key).cloned())
            .collect::<Result<Vec<_>, _>>()?;
        super::super::mesh::named_face_boundaries(
            self.native_shape(history, document)?,
            &faces,
            options,
        )
    }

    pub(crate) fn native_face<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<&'a Shape, String> {
        match self {
            Self::Prism(body) => {
                let role = body
                    .bindings
                    .bind(history, document, key, 1)?
                    .ok_or_else(|| format!("face {key:?}: expected a face role"))?;
                unique_face(&body.snapshot, role)
            }
            Self::Derived(body) => body.native_face(history, document, key),
        }
    }
    pub(crate) fn native_shape<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<&'a Shape, String> {
        match self {
            Self::Prism(body) => {
                body.body_reference_key(history, document)?;
                Ok(&body.snapshot.shape)
            }
            Self::Derived(body) => body.native_shape(history, document),
        }
    }
    /// Read analytic body bounds center; example: `body.body_bounds_center(&history, document, key)?`.
    pub fn body_bounds_center(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<[f64; 3], String> {
        match self {
            Self::Prism(body) => body.body_bounds_center(history, document, key),
            Self::Derived(body) => body.body_bounds_center(history, document, key),
        }
    }

    /// Read analytic face bounds center; example: `body.face_bounds_center(&history, document, key)?`.
    pub fn face_bounds_center(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<[f64; 3], String> {
        match self {
            Self::Prism(body) => body.face_bounds_center(history, document, key),
            Self::Derived(body) => body.face_bounds_center(history, document, key),
        }
    }
    /// Read analytic face information; example: `body.face_topology(&history, document, key)?`.
    pub fn face_topology(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<PrismFaceTopology, String> {
        match self {
            Self::Prism(body) => body.face_topology(history, document, key),
            Self::Derived(body) => body.face_topology(history, document, key),
        }
    }

    /// Read an analytic cylindrical face radius in model units. Example: `body.face_cylinder_radius(history, guid, key)?`.
    pub fn face_cylinder_radius(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Option<f64>, String> {
        match self {
            Self::Prism(body) => body.face_cylinder_radius(history, document, key),
            Self::Derived(body) => body.face_cylinder_radius(history, document, key),
        }
    }

    /// Count a named face's loops; example: `body.face_loop_count(&history, document, key)?`.
    pub fn face_loop_count(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<usize, String> {
        match self {
            Self::Prism(body) => body
                .face_report(history, document, key)
                .map(|report| report.loops),
            Self::Derived(body) => body.face_loop_count(history, document, key),
        }
    }
    /// Enumerate exact face names; example: `body.face_reference_keys(&history, document)?`.
    pub fn face_reference_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<Vec<u8>>, String> {
        match self {
            Self::Prism(body) => body
                .reference_keys(history, document)?
                .into_iter()
                .filter_map(
                    |key| match crate::identity::ReferenceEnvelope::decode(&key) {
                        Ok(envelope) if envelope.kind == 1 => Some(Ok(key)),
                        Ok(_) => None,
                        Err(cause) => Some(Err(cause.to_string())),
                    },
                )
                .collect(),
            Self::Derived(body) => body.keys_of_kinds(history, document, &[1]),
        }
    }
    /// Count exact body topology; example: `body.topology_summary(&history, document, key)?`.
    pub fn topology_summary(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<PrismTopologySummary, String> {
        match self {
            Self::Prism(body) => body
                .body_report(history, document, key)
                .map(|report| report.topology.clone()),
            Self::Derived(body) => body.topology_summary(history, document, key),
        }
    }

    /// Integrate a named face; example: `body.face_area(&history, document, key)?`.
    pub fn face_area(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<f64, String> {
        match self {
            Self::Prism(body) => body
                .face_report(history, document, key)
                .map(|report| report.area),
            Self::Derived(body) => body.face_area(history, document, key),
        }
    }

    /// Enumerate named edges and vertices; example: `body.subentity_reference_keys(&history, document)?`.
    pub fn subentity_reference_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<Vec<u8>>, String> {
        match self {
            Self::Prism(body) => body.subentity_reference_keys(history, document),
            Self::Derived(body) => body.keys_of_kinds(history, document, &[2, 3]),
        }
    }

    /// Integrate a named edge; example: `body.edge_length(&history, document, key)?`.
    pub fn edge_length(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<f64, String> {
        match self {
            Self::Prism(body) => body.edge_length(history, document, key),
            Self::Derived(body) => body.edge_length(history, document, key),
        }
    }

    /// Resolve an exact named vertex or circular-edge center; example: `body.frame_origin(history, document, key)?`.
    pub fn frame_origin(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<[f64; 3], String> {
        match self {
            Self::Prism(body) => body.frame_origin(history, document, key),
            Self::Derived(body) => body.frame_origin(history, document, key),
        }
    }
    /// Read an exact edge or vertex's analytic bounds center; example: `body.subentity_point(&history, document, key)?`.
    pub fn subentity_point(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<[f64; 3], String> {
        match self {
            Self::Prism(body) => body
                .subentity_provenance(history, document, key)
                .map(|record| record.point),
            Self::Derived(body) => body.subentity_point(history, document, key),
        }
    }
    /// Resolve the primary body key; example: `body.body_reference_key(&history, document)?`.
    pub fn body_reference_key<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<&'a [u8], String> {
        match self {
            Self::Prism(body) => body.body_reference_key(history, document),
            Self::Derived(body) => body.body_reference_key(history, document),
        }
    }

    /// Resolve the active feature-produced body key; example: `body.active_body_reference_key(&history, document)?`.
    pub fn active_body_reference_key<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<&'a [u8], String> {
        match self {
            Self::Prism(body) => body.body_reference_key(history, document),
            Self::Derived(body) => body.active_body_reference_key(history, document),
        }
    }

    /// Inspect split parent-to-child reference lineage when this solid is derived.
    pub fn split_topology_keys(
        &self,
    ) -> Option<&std::collections::BTreeMap<Vec<u8>, Vec<Vec<u8>>>> {
        match self {
            Self::Prism(_) => None,
            Self::Derived(body) => Some(body.split_keys()),
        }
    }

    /// Integrate properties for an exact body name; example: `body.physical_properties(&history, document, key)?`.
    pub fn physical_properties(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<crate::kernel::AnalyticBodyProperties, String> {
        match self {
            Self::Prism(body) => body.physical_properties(history, document, key),
            Self::Derived(body) => body.physical_properties(history, document, key),
        }
    }
    /// Integrate the current body; example: `body.volume(&history, document)?`.
    pub fn volume(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<f64, String> {
        match self {
            Self::Prism(body) => body
                .physical_properties(
                    history,
                    document,
                    body.body_reference_key(history, document)?,
                )
                .map(|properties| properties.geometry.volume),
            Self::Derived(body) => body.volume(history, document),
        }
    }

    /// Return the cached or analytic centroid of the current body.
    pub fn centroid(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<[f64; 3], String> {
        if let Self::Derived(body) = self
            && let Some(cached) = body.cached_properties()
        {
            return Ok(cached.centroid);
        }
        let key = self.body_reference_key(history, document)?;
        self.physical_properties(history, document, key)
            .map(|properties| properties.geometry.centroid)
    }

    fn names(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<NameLists, String> {
        match self {
            Self::Prism(body) => {
                let mut live = body.reference_keys(history, document)?;
                live.extend(body.subentity_reference_keys(history, document)?);
                Ok((live, Vec::new()))
            }
            Self::Derived(body) => Ok((body.live_keys().to_vec(), body.deleted_keys().to_vec())),
        }
    }
}

/// Integrate current named solids as one unit-density system, reusing cached per-body
/// analytic integrals (#4366).
/// Example: `named_solid_part_properties(&history, document, replay.ordered_bodies())?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn named_solid_part_properties<'a>(
    history: &'a DocumentEditHistory,
    document: DocumentGuid,
    bodies: impl IntoIterator<Item = &'a NamedSolid>,
) -> Result<Option<crate::kernel::AnalyticBodyProperties>, String> {
    let mut properties = Vec::new();
    for body in bodies {
        let key = body.body_reference_key(history, document)?;
        properties.push(body.physical_properties(history, document, key)?);
    }
    crate::kernel::analytic_body::compose_body_properties(&properties)
}

impl crate::kernel::BodyPresentationSource for NamedSolid {
    fn body_face_triangles(
        &self,
        options: PrismMeshOptions,
    ) -> Result<Vec<Vec<[[f64; 3]; 3]>>, String> {
        match self {
            Self::Prism(body) => {
                super::super::BodyPresentationSource::body_face_triangles(body.as_ref(), options)
            }
            Self::Derived(body) => body.display_face_triangles(options),
        }
    }
    fn body_face_display_triangles(
        &self,
        options: PrismMeshOptions,
    ) -> Result<Vec<Vec<crate::kernel::DisplayTriangle>>, String> {
        match self {
            Self::Prism(body) => super::super::BodyPresentationSource::body_face_display_triangles(
                body.as_ref(),
                options,
            ),
            Self::Derived(body) => body.display_face_shaded(options),
        }
    }
}

/// Single concrete Part B-Rep kernel evaluator (replaces `PartFeatureEvaluator` and prism shims).
pub struct PartKernelEvaluator<'a> {
    pub(crate) resolution: Option<PrismResolutionPolicy>,
    pub(crate) scope: EvaluationScope,
    pub(crate) history: &'a DocumentEditHistory,
    pub(crate) document: DocumentGuid,
    pub(crate) derived_sources: std::sync::Arc<crate::document::DerivedSources>,
    pub(crate) eval_counts: PartEvalCounts,
}
/// Legacy transitional alias for `PartKernelEvaluator`.
pub type CertifiedNamedSolidEvaluator<'a> = PartKernelEvaluator<'a>;

mod blend_evaluation;
mod circular_pattern_evaluation;
mod combine_evaluation;
mod delete_face_evaluation;
mod direct_edit_evaluation;
mod display_marks;
mod draft_evaluation;
mod dressup_pattern;
pub(crate) mod eval_helpers;
mod evaluator;
mod extend_surface_evaluation;
mod extrude_surface_offset;
mod extrude_trim_helpers;
pub(crate) use extrude_trim_helpers::fuse_shapes;
mod extrusion_boolean;
mod extrusion_pattern;
mod extrusion_span;
mod feature_pattern;
mod feature_pattern_tool_eval;
mod finish_evaluation;
mod hole_evaluation;
mod hole_placement;
mod imate_evaluation;
mod loft_revolve;
mod mark_evaluation;
mod mirror_evaluation;
mod move_body_evaluation;
mod multibody_extrude;
mod multibody_merge;
mod pattern_boundary;
mod pattern_flip_cut;
mod prism_naming;
pub use prism_naming::PartEvalCounts;
#[cfg(test)]
pub use prism_naming::retain_certified_named_sketch_prism;
mod repair_bodies_evaluation;
mod replace_face_evaluation;
mod ruled_surface_evaluation;
mod sculpt_evaluation;
mod shell_evaluation;
mod simplify_evaluation;
mod sketch_driven_pattern_evaluation;
mod slot_evaluation;
mod split_evaluation;
mod stitch_evaluation;
mod surface_extrude;
mod surface_trim_evaluation;
mod surfacing_evaluation;
mod symmetric_taper;
mod thicken_offset_evaluation;
mod thread_evaluation;
