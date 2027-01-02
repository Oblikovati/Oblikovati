// SPDX-License-Identifier: GPL-2.0-only
//! The geometry of evaluated bodies that a surfacing feature reads.
//!
//! A definition can promote a face of a feature again, but only the evaluated body knows which
//! curve an edge has: a full circle, for example, is not a side of a parameter rectangle. A ruled
//! surface also depends on the live edges and faces of its source (#4432).
use super::{
    SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingOperation,
    inputs_face_key::FACE_KIND,
};
use crate::{
    feature::{
        FeatureId,
        non_parametric_base::{
            BrepBodyModel, BrepFaceModel, BrepLoopModel, BsplineCurve2dModel, BsplineCurveModel,
        },
        part::PartFeatureDefinition,
        work_axis::WorkAxisLine,
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, ReferenceEnvelope},
    kernel::{
        NamedSolid,
        body_queries::{decode_hex_key, shape_to_brep_model},
        transient_brep::FaceOrder,
    },
    surfacing::NurbsCurve3D,
};
use std::{collections::BTreeMap, sync::Arc};

/// The feature that reads an edge. `None` is a feature that is not in the part yet.
pub(super) type Reader = Option<FeatureId>;

/// Geometry of evaluated bodies, as it was when a feature read it.
///
/// A later feature can replace a body. The edges thus have their reader in the key, and each sheet
/// is the result of the feature that made it.
///
/// Each checkpoint of a replay keeps the inputs of all features before it. They share the maps and
/// the geometry, because a copy for each checkpoint made the time grow with the square of the
/// number of features (#4432).
#[derive(Clone, Debug, Default)]
pub(crate) struct LiveInputs {
    edges: Arc<BTreeMap<(Reader, FeatureId, String), NurbsCurve3D>>,
    sheets: Arc<BTreeMap<FeatureId, Arc<BrepBodyModel>>>,
    /// The selected face of a body that the kernel made, with NURBS geometry.
    faces: Arc<BTreeMap<(Reader, FeatureId, String), Arc<BrepBodyModel>>>,
    /// The definition face of each face, for a body from a definition.
    orders: Arc<BTreeMap<FeatureId, FaceOrder>>,
    axes: Arc<BTreeMap<FeatureId, WorkAxisLine>>,
}

impl LiveInputs {
    /// The curve that `reader` follows for an edge reference.
    pub(crate) fn edge(
        &self,
        reader: Reader,
        reference: &SurfacingGeometryRef,
    ) -> Option<&NurbsCurve3D> {
        let (feature, key) = edge_identity(reference)?;
        self.edges.get(&(reader, feature, key))
    }

    /// The surface body that `feature` made, with NURBS faces.
    pub(crate) fn sheet(&self, feature: FeatureId) -> Option<&BrepBodyModel> {
        self.sheets.get(&feature).map(Arc::as_ref)
    }

    /// The face that `reader` selects with `key` on the body of `feature`, as a body of its own.
    pub(crate) fn face(
        &self,
        reader: Reader,
        feature: FeatureId,
        key: &str,
    ) -> Option<&BrepBodyModel> {
        let place = (reader, feature, key.to_ascii_lowercase());
        self.faces.get(&place).map(Arc::as_ref)
    }

    /// The order of the faces in the body that `feature` made from a definition.
    pub(crate) fn face_order(&self, feature: FeatureId) -> Option<&FaceOrder> {
        self.orders.get(&feature)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.edges.is_empty()
            && self.sheets.is_empty()
            && self.faces.is_empty()
            && self.orders.is_empty()
            && self.axes.is_empty()
    }

    /// The line of a work axis that a surface follows.
    pub(crate) fn axis(&self, feature: FeatureId) -> Option<WorkAxisLine> {
        self.axes.get(&feature).copied()
    }

    /// Record the line of a work axis. An axis that failed has no line.
    pub(crate) fn set_axis(&mut self, feature: FeatureId, line: Option<WorkAxisLine>) {
        let axes = Arc::make_mut(&mut self.axes);
        match line {
            Some(line) => drop(axes.insert(feature, line)),
            None => drop(axes.remove(&feature)),
        }
    }

    pub(crate) fn set_edge(
        &mut self,
        reader: Reader,
        (feature, key): (FeatureId, String),
        curve: NurbsCurve3D,
    ) {
        Arc::make_mut(&mut self.edges).insert((reader, feature, key), curve);
    }

    /// Record the surface body of `feature`. The surfacing operations sample their inputs from
    /// 0 to 1, but a kernel face keeps the parameters of its construction, thus they change here.
    pub(crate) fn set_sheet(&mut self, feature: FeatureId, mut sheet: BrepBodyModel) {
        sheet.faces.iter_mut().for_each(use_unit_parameters);
        Arc::make_mut(&mut self.sheets).insert(feature, Arc::new(sheet));
    }

    /// Record a selected face, with the domain from 0 to 1 as in [`Self::set_sheet`].
    pub(crate) fn set_face(
        &mut self,
        reader: Reader,
        (feature, key): (FeatureId, String),
        mut face: BrepBodyModel,
    ) {
        face.faces.iter_mut().for_each(use_unit_parameters);
        Arc::make_mut(&mut self.faces).insert((reader, feature, key), Arc::new(face));
    }

    /// Record the order of the faces in the first body of `feature`.
    pub(crate) fn set_face_order(&mut self, feature: FeatureId, order: FaceOrder) {
        Arc::make_mut(&mut self.orders).insert(feature, order);
    }

    /// Take the inputs that `feature` read and made, for a replay that does not compute it again.
    ///
    /// # Example
    /// `inputs.carry_forward(&earlier, FeatureId(4));`
    pub(crate) fn carry_forward(&mut self, earlier: &Self, feature: FeatureId) {
        let by_reader = |(reader, ..): &(Reader, FeatureId, String)| *reader == Some(feature);
        carry(&mut self.edges, &earlier.edges, by_reader);
        carry(&mut self.faces, &earlier.faces, by_reader);
        carry(&mut self.sheets, &earlier.sheets, |made_by| {
            *made_by == feature
        });
        carry(&mut self.orders, &earlier.orders, |made_by| {
            *made_by == feature
        });
    }
}

/// Copy the entries of `earlier` whose key is `wanted`. The map stays shared when there are none.
fn carry<Key: Ord + Clone, Value: Clone>(
    present: &mut Arc<BTreeMap<Key, Value>>,
    earlier: &BTreeMap<Key, Value>,
    wanted: impl Fn(&Key) -> bool,
) {
    let found: Vec<_> = earlier.iter().filter(|(key, _)| wanted(key)).collect();
    if !found.is_empty() {
        let found = found
            .into_iter()
            .map(|(key, value)| (key.clone(), value.clone()));
        Arc::make_mut(present).extend(found);
    }
}

/// Give a NURBS face the domain [0, 1] x [0, 1], with the same shape and the same trims.
fn use_unit_parameters(face: &mut BrepFaceModel) {
    let Some(surface) = face.surface.bspline.as_mut() else {
        return;
    };
    let margins = surface.outer_knots();
    let along = unit_scale(&mut surface.knots_u, margins[0]);
    let across = unit_scale(&mut surface.knots_v, margins[1]);
    // Untrim gives an earlier boundary back, thus the earlier boundaries change with the face.
    let earlier = face.trim_stages.iter_mut().map(|stage| &mut stage.loops);
    let loops = std::iter::once(&mut face.loops).chain(earlier).flatten();
    let trims = loops.flat_map(boundary_curves);
    for curve in trims.chain(&mut face.curves_on_surface) {
        for pole in &mut curve.poles {
            pole.x = (pole.x - along.0) / along.1;
            pole.y = (pole.y - across.0) / across.1;
        }
    }
}

fn boundary_curves(trim: &mut BrepLoopModel) -> impl Iterator<Item = &mut BsplineCurve2dModel> {
    trim.uses.iter_mut().filter_map(|side| side.pcurve.as_mut())
}

/// Move the valid domain of `knots` to [0, 1], and give the old start and length. `first` knots are
/// before the domain, and as many are after it.
fn unit_scale(knots: &mut [f64], first: usize) -> (f64, f64) {
    let last = knots.len().checked_sub(first + 1);
    let ends = last.and_then(|last| Some((*knots.get(first)?, *knots.get(last)?)));
    let Some((start, end)) = ends.filter(|(start, end)| end > start) else {
        return (0.0, 1.0);
    };
    let length = end - start;
    for knot in knots {
        *knot = (*knot - start) / length;
    }
    (start, length)
}

/// The feature and the reference key of an edge reference that is bound to both.
pub(crate) fn edge_identity(reference: &SurfacingGeometryRef) -> Option<(FeatureId, String)> {
    let SurfacingGeometryRef::ModelEdge {
        feature_id: Some(feature),
        reference_key: Some(key),
        ..
    } = reference
    else {
        return None;
    };
    Some((*feature, key.to_ascii_lowercase()))
}

/// The feature and the key of a reference that selects one face with a key.
pub(crate) fn face_identity(reference: &SurfacingGeometryRef) -> Option<(FeatureId, String)> {
    let (_, key) = reference.face_selection()?;
    let (feature, key) = (reference.bound_feature_id()?, key?);
    is_face_key(key).then(|| (feature, key.to_ascii_lowercase()))
}

/// Whether the key names a face, and not a complete body.
pub(super) fn is_face_key(key: &str) -> bool {
    let bytes = decode_hex_key(key).unwrap_or_default();
    ReferenceEnvelope::decode(&bytes).is_ok_and(|envelope| envelope.kind == FACE_KIND)
}

/// The face with this key as a body of its own with NURBS geometry, or nothing when the body has no
/// such face. A body from a definition gives nothing, because its definition has the exact face.
pub(crate) fn face_nurbs(
    solid: &NamedSolid,
    (history, document): (&DocumentEditHistory, DocumentGuid),
    key: &str,
) -> Option<BrepBodyModel> {
    if solid.face_order().is_some() {
        return None;
    }
    let face = solid.resolve_face_by_wire_key(history, document, key);
    shape_to_brep_model(&face.ok()?, false, true).ok()
}

/// The exact curve of the edge with this key, or nothing when the body has no such edge.
pub(crate) fn edge_nurbs(
    solid: &NamedSolid,
    (history, document): (&DocumentEditHistory, DocumentGuid),
    key: &str,
) -> Option<NurbsCurve3D> {
    let edge = solid
        .body_edge_geometry(history, document, key, true)
        .ok()?;
    nurbs_from_bspline_curve(edge.curve.bspline.as_ref()?).ok()
}

impl SurfacingGeometryRef {
    /// Whether the key of this reference is a key of `solid`, or of an edge or a face of it.
    pub(crate) fn names_body(
        &self,
        solid: &NamedSolid,
        (history, document): (&DocumentEditHistory, DocumentGuid),
    ) -> bool {
        let (Self::ModelEdge { reference_key, .. } | Self::SurfaceBody { reference_key, .. }) =
            self
        else {
            return false;
        };
        let Some(key) = reference_key.as_deref().filter(|key| !key.is_empty()) else {
            return false;
        };
        let found = solid.resolve_any_shape_by_wire_key(history, document, key);
        found.is_ok()
    }
}

pub(crate) fn nurbs_from_bspline_curve(spline: &BsplineCurveModel) -> Result<NurbsCurve3D, String> {
    let degree = usize::try_from(spline.degree)
        .map_err(|_| format!("curve degree {}: expected zero or more", spline.degree))?;
    let points = spline.poles.iter().map(|p| [p.x, p.y, p.z]).collect();
    NurbsCurve3D::from_explicit(degree, points, spline.weights.clone(), spline.knots.clone())
}

impl SurfacingFeatureDefinition {
    /// The names of the features, as the author picked them, whose geometry this feature reads.
    pub(crate) fn feature_references(&self) -> impl Iterator<Item = &str> {
        self.references().filter_map(|reference| match reference {
            SurfacingGeometryRef::WorkPlane { plane, .. } => Some(plane.as_str()),
            other => other.body_feature_name(),
        })
    }

    /// All references of this feature to other geometry.
    pub(crate) fn references(&self) -> impl Iterator<Item = &SurfacingGeometryRef> {
        let refs = self.input_refs();
        let boundary = self.boundary_options().into_iter();
        let boundary = boundary.flat_map(|options| {
            let masters = options.constraints.iter();
            let masters = masters.filter_map(|side| side.master_ref.as_ref());
            let sides = options.side_curve_refs.iter().map(|side| &side.curve_ref);
            masters.chain(&options.guide_rail_refs).chain(sides)
        });
        refs.geometry().chain(boundary)
    }

    /// Whether the feature reads the geometry of another feature.
    pub(crate) fn is_reader(&self) -> bool {
        self.feature_references().next().is_some()
    }

    /// Whether the result can take the place of the body of `target`. A curve replaces only a
    /// curve: the solid whose edge it follows stays in the part.
    pub(crate) fn can_replace(&self, target: &PartFeatureDefinition) -> bool {
        curve_kind(self).is_none()
            || matches!(target, PartFeatureDefinition::Surfacing(source) if curve_kind(source).is_some())
    }
}

fn curve_kind(definition: &SurfacingFeatureDefinition) -> Option<SurfacingCurveKind> {
    match definition.operation() {
        SurfacingOperation::Curve3D { kind, .. } => Some(*kind),
        _ => None,
    }
}

#[cfg(test)]
#[path = "live_inputs_tests.rs"]
mod tests;
