// SPDX-License-Identifier: GPL-2.0-only
//! Find the feature that has the current shape of a body after the edits that replaced it.
use super::{
    OutputRole, SurfacingFeatureDefinition, SurfacingGeometryRef,
    inputs_face_key::{FacePlace, face_order_of, producer_of_key},
    inputs_resolve::feature_prefix_slice,
};
use crate::{
    feature::{AuthoredFeature, FeatureId, work_geometry::WorkGeometryDefinition},
    history::DocumentSnapshot,
    kernel::transient_brep::FaceOrder,
};

type Record = AuthoredFeature<WorkGeometryDefinition>;
type Body<'a> = (&'a Record, Option<OutputRole>);

/// One body of a surfacing feature. The first body of the feature has no role.
pub(super) struct ChainEnd<'a> {
    pub(super) record: &'a Record,
    pub(super) definition: &'a SurfacingFeatureDefinition,
    pub(super) role: Option<OutputRole>,
    /// The body came from a body with other surfaces, and has only the edited one.
    is_separated: bool,
}

impl ChainEnd<'_> {
    /// The number and the key that select a face of this body, from those of the first body. They do
    /// not select a face here when the edit took one surface out of a body with several (#4405).
    pub(super) fn face<'k>(&self, index: usize, key: Option<&'k str>) -> (usize, Option<&'k str>) {
        let is_own = key.is_some_and(|key| producer_of_key(key) == Some(self.record.id()));
        match self.is_separated && !is_own {
            true => (0, None),
            false => (index, key),
        }
    }
}

/// Follow the body of the feature at `start` that `reader` reads through the features after it.
pub(super) fn follow_surfacing_chain<'a>(
    snapshot: &DocumentSnapshot,
    slice: &'a [Record],
    start: usize,
    reader: &SurfacingGeometryRef,
) -> Option<ChainEnd<'a>> {
    let (record, role) = last_body(snapshot, slice, start, reader);
    Some(ChainEnd {
        record,
        definition: surfacing_def(record)?,
        role,
        is_separated: has_separate_surfaces(&slice[start]),
    })
}

/// The feature and the output that have the body of `source` before the feature `before`. The
/// feature `first` made the body.
///
/// # Example
/// `let (feature, role) = current_body(&snapshot, &source, first, edit);`
pub(crate) fn current_body(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    first: FeatureId,
    before: FeatureId,
) -> (FeatureId, Option<OutputRole>) {
    let slice = feature_prefix_slice(snapshot, Some(before));
    match slice.iter().position(|record| record.id() == first) {
        Some(start) => {
            let (record, role) = last_body(snapshot, slice, start, source);
            (record.id(), role)
        }
        None => (first, OutputRole::of_reference(source)),
    }
}

fn last_body<'a>(
    snapshot: &DocumentSnapshot,
    slice: &'a [Record],
    start: usize,
    reader: &SurfacingGeometryRef,
) -> Body<'a> {
    let root = (&slice[start], OutputRole::of_reference(reader));
    let order = face_order_of_base(snapshot, root.0);
    let mut current = root;
    for later in &slice[(start + 1)..] {
        let edit = surfacing_def(later).filter(|def| def.can_replace(root.0.definition()));
        if let Some(role) = edit.and_then(|edit| role_in(edit, [current, root], (reader, &order))) {
            current = (later, role);
        }
    }
    current
}

/// The role of the output of `edit` that takes the place of one of `bodies`.
fn role_in(
    edit: &SurfacingFeatureDefinition,
    [current, root]: [Body<'_>; 2],
    (reader, order): (&SurfacingGeometryRef, &FaceOrder),
) -> Option<Option<OutputRole>> {
    let is_other_surface = |source: &SurfacingGeometryRef| {
        has_separate_surfaces(root.0) && !FacePlace::may_be_same(source, reader, order)
    };
    let mut replaced = edit.replacements();
    let found = replaced.find(|(_, source)| {
        (current.0.id() != root.0.id() && is_body(source, current))
            || (is_body(source, root) && !is_other_surface(source))
    });
    found.map(|(role, _)| role)
}

/// The order of the faces of a base feature. The other bodies with several surfaces do not have a
/// definition, thus a number and a key do not tell there if they are the same face.
fn face_order_of_base(snapshot: &DocumentSnapshot, record: &Record) -> FaceOrder {
    let WorkGeometryDefinition::NonParametricBase(base) = record.definition() else {
        return FaceOrder::default();
    };
    // A base feature that has no valid shape has no later edit of its faces.
    face_order_of(&snapshot.live_inputs, record.id(), base.body_definition()).unwrap_or_default()
}

/// The faces of a surface tool or of a form are parts of one shape, thus its body changes as one.
fn has_separate_surfaces(record: &Record) -> bool {
    !matches!(
        record.definition(),
        WorkGeometryDefinition::Surfacing(_) | WorkGeometryDefinition::Freeform(_)
    )
}

fn surfacing_def(feature: &Record) -> Option<&SurfacingFeatureDefinition> {
    match feature.definition() {
        WorkGeometryDefinition::Surfacing(def) => Some(def.as_ref()),
        _ => None,
    }
}

fn is_body(reference: &SurfacingGeometryRef, (record, role): Body<'_>) -> bool {
    let is_feature = match reference.bound_feature_id() {
        Some(id) => id == record.id(),
        None => reference.body_feature_name() == Some(record.name()),
    };
    is_feature && OutputRole::of_reference(reference) == role
}
