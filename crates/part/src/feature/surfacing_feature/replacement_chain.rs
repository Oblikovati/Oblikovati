// SPDX-License-Identifier: GPL-2.0-only
//! Find the feature that has the current shape of a body after the edits that replaced it.
use super::{OutputRole, SurfacingFeatureDefinition, SurfacingGeometryRef};
use crate::feature::{AuthoredFeature, work_geometry::WorkGeometryDefinition};

type Record = AuthoredFeature<WorkGeometryDefinition>;
type Body<'a> = (&'a Record, Option<OutputRole>);

/// One body of a surfacing feature. The first body of the feature has no role.
pub(super) struct ChainEnd<'a> {
    pub(super) record: &'a Record,
    pub(super) definition: &'a SurfacingFeatureDefinition,
    pub(super) role: Option<OutputRole>,
}

/// Follow the body `role` of the feature at `start` through the features after it.
pub(super) fn follow_surfacing_chain(
    slice: &[Record],
    start: usize,
    role: Option<OutputRole>,
) -> Option<ChainEnd<'_>> {
    let root = (&slice[start], role);
    let mut current = root;
    for later in &slice[(start + 1)..] {
        let edit = surfacing_def(later).filter(|def| def.can_replace(root.0.definition()));
        if let Some(role) = edit.and_then(|edit| role_in(edit, [current, root])) {
            current = (later, role);
        }
    }
    let (record, role) = current;
    Some(ChainEnd {
        record,
        definition: surfacing_def(record)?,
        role,
    })
}

/// The role of the output of `edit` that takes the place of one of `bodies`.
fn role_in(edit: &SurfacingFeatureDefinition, bodies: [Body<'_>; 2]) -> Option<Option<OutputRole>> {
    let mut replaced = edit.replacements();
    let found = replaced.find(|(_, source)| bodies.iter().any(|body| is_body(source, *body)));
    found.map(|(role, _)| role)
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
