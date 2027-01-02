// SPDX-License-Identifier: GPL-2.0-only
//! Document geometry and parameter reference types for associative Class-A surfacing features
//! with rename-resilient `(FeatureId, DocumentSketchId, ParameterId)` bindings
//! (Section 1 / S14; #4248, #4251, #4252, #4253, #4261).

#[cfg(test)]
pub use super::inputs_resolve::resolve_surface_body_ref;
pub use super::inputs_resolve::{resolve_curve_ref, resolve_surface_ref, resolve_work_plane_ref};
pub(crate) use super::inputs_resolve::{resolve_curve_ref_before, resolve_surface_body_ref_before};

use crate::document_sketch::DocumentSketchId;
use crate::expression::Expression;
use crate::feature::FeatureId;
use crate::history::DocumentSnapshot;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Stable document-local parameter identity stored in `SurfacingInputRefs::parameter_ids`.
pub type ParameterId = u64;

/// Reference to existing geometry in the active Part document (sketch curve, model edge,
/// surface body/face, or work plane) used as an associative surfacing input (Section 1 / S14).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SurfacingGeometryRef {
    /// Curve inside an existing 2D or 3D sketch (resolved by `sketch_id` first, then name).
    SketchCurve {
        sketch: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sketch_id: Option<DocumentSketchId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        entity_index: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reference_key: Option<String>,
    },
    /// Boundary edge of an existing surfacing/body feature (resolved by `feature_id` first, then name).
    ModelEdge {
        feature: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feature_id: Option<FeatureId>,
        #[serde(default)]
        edge_index: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reference_key: Option<String>,
    },
    /// Existing surface body / face produced by any Part feature (Surfacing or analytic/solid).
    SurfaceBody {
        feature: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feature_id: Option<FeatureId>,
        #[serde(default)]
        face_index: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reference_key: Option<String>,
    },
    /// Existing origin or user work plane (resolved by `feature_id` first, then name).
    WorkPlane {
        plane: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feature_id: Option<FeatureId>,
    },
}

impl SurfacingGeometryRef {
    /// Construct a `SketchCurve` ref by sketch name and optional entity index.
    pub fn sketch_curve(sketch: impl Into<String>, entity_index: Option<usize>) -> Self {
        Self::SketchCurve {
            sketch: sketch.into(),
            sketch_id: None,
            entity_index,
            reference_key: None,
        }
    }

    /// Construct a `ModelEdge` ref by feature name and edge index.
    pub fn model_edge(feature: impl Into<String>, edge_index: usize) -> Self {
        Self::ModelEdge {
            feature: feature.into(),
            feature_id: None,
            edge_index,
            reference_key: None,
        }
    }

    /// Construct a `SurfaceBody` ref by feature name and face index.
    pub fn surface_body(feature: impl Into<String>, face_index: usize) -> Self {
        Self::SurfaceBody {
            feature: feature.into(),
            feature_id: None,
            face_index,
            reference_key: None,
        }
    }

    /// Construct a `WorkPlane` ref by plane name.
    pub fn work_plane(plane: impl Into<String>) -> Self {
        Self::WorkPlane {
            plane: plane.into(),
            feature_id: None,
        }
    }

    /// Return the name of the feature that has the referenced body.
    pub(crate) fn body_feature_name(&self) -> Option<&str> {
        match self {
            Self::SurfaceBody { feature, .. } | Self::ModelEdge { feature, .. } => Some(feature),
            Self::SketchCurve { .. } | Self::WorkPlane { .. } => None,
        }
    }

    /// Return the bound `FeatureId`, if any.
    pub fn bound_feature_id(&self) -> Option<FeatureId> {
        match self {
            Self::ModelEdge { feature_id, .. }
            | Self::SurfaceBody { feature_id, .. }
            | Self::WorkPlane { feature_id, .. } => *feature_id,
            Self::SketchCurve { .. } => None,
        }
    }

    /// Return the bound `DocumentSketchId`, if any.
    pub fn bound_sketch_id(&self) -> Option<DocumentSketchId> {
        match self {
            Self::SketchCurve { sketch_id, .. } => *sketch_id,
            _ => None,
        }
    }

    /// Bind stable document IDs from `snapshot` onto this reference if not already bound.
    pub fn bind_ids<S: crate::eval_source::PartEvalSource + ?Sized>(&mut self, snapshot: &S) {
        let part = snapshot.to_part_eval_snapshot();
        if let Self::SketchCurve {
            sketch, sketch_id, ..
        } = self
        {
            *sketch_id = sketch_id.or_else(|| find_sketch_id_by_name(&part, sketch));
            return;
        }
        if let Some((name, fid)) = self.feature_name_and_id_mut() {
            *fid = fid.or_else(|| find_feature_id_by_name(&part, name));
        }
    }

    fn feature_name_and_id_mut(&mut self) -> Option<(&str, &mut Option<FeatureId>)> {
        match self {
            Self::ModelEdge {
                feature,
                feature_id,
                ..
            }
            | Self::SurfaceBody {
                feature,
                feature_id,
                ..
            }
            | Self::WorkPlane {
                plane: feature,
                feature_id,
            } => Some((feature.as_str(), feature_id)),
            Self::SketchCurve { .. } => None,
        }
    }
}

/// Optional associative input geometry and parameter references persisted alongside a `SurfacingFeatureRecipe`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfacingInputRefs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sketch_curve_refs: Vec<SurfacingGeometryRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub body_refs: Vec<SurfacingGeometryRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub face_refs: Vec<SurfacingGeometryRef>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parameter_expressions: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameter_ids: Vec<ParameterId>,
    /// The parameter that gives each size, by the name of the argument. An identity stays correct
    /// when the user gives the parameter a new name (#4405).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parameter_links: BTreeMap<String, ParameterId>,
}

impl SurfacingInputRefs {
    /// The curves, the bodies, and the faces that the feature reads.
    ///
    /// # Example
    /// `let count = refs.geometry().count();`
    pub(crate) fn geometry(&self) -> impl Iterator<Item = &SurfacingGeometryRef> {
        let lists = self.sketch_curve_refs.iter().chain(&self.body_refs);
        lists.chain(&self.face_refs)
    }

    /// True when the feature reads a curve, a body, or a face.
    pub(super) fn has_geometry(&self) -> bool {
        self.geometry().next().is_some()
    }

    /// Return `true` when no document geometry or parameter references are attached.
    pub fn is_empty(&self) -> bool {
        self.sketch_curve_refs.is_empty()
            && self.body_refs.is_empty()
            && self.face_refs.is_empty()
            && self.parameter_expressions.is_empty()
            && self.parameter_ids.is_empty()
            && self.parameter_links.is_empty()
    }

    /// Populate `feature_id`, `sketch_id`, and `parameter_ids` from `snapshot` so subsequent
    /// renames and parameter edits automatically keep this feature associative.
    pub fn bind_ids<S: crate::eval_source::PartEvalSource + ?Sized>(&mut self, snapshot: &S) {
        let part = snapshot.to_part_eval_snapshot();
        let refs = self
            .sketch_curve_refs
            .iter_mut()
            .chain(&mut self.body_refs)
            .chain(&mut self.face_refs);
        for r in refs {
            r.bind_ids(&*part);
        }
        let mut param_set: BTreeSet<ParameterId> = self.parameter_ids.iter().copied().collect();
        collect_expression_param_ids(&self.parameter_expressions, &part, &mut param_set);
        self.parameter_ids = param_set.into_iter().collect();
    }
}

fn collect_expression_param_ids(
    exprs: &BTreeMap<String, String>,
    snapshot: &DocumentSnapshot,
    out: &mut BTreeSet<ParameterId>,
) {
    for expr_src in exprs.values() {
        if let Ok(expr) = Expression::parse(expr_src, snapshot.parameters.units()) {
            out.extend(
                expr.references()
                    .iter()
                    .filter_map(|n| snapshot.parameters.find(n)),
            );
        }
    }
}

fn find_feature_id_by_name(snapshot: &DocumentSnapshot, name: &str) -> Option<FeatureId> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == name)
        .map(|f| f.id())
}

fn find_sketch_id_by_name(snapshot: &DocumentSnapshot, name: &str) -> Option<DocumentSketchId> {
    if let Some(s) = snapshot
        .sketches
        .sketches()
        .iter()
        .find(|s| s.name() == name)
    {
        return Some(s.id());
    }
    snapshot
        .sketches
        .spatial_sketches()
        .iter()
        .find(|s| s.name() == Some(name))
        .map(|s| s.id())
}
