// SPDX-License-Identifier: GPL-2.0-only
//! The features that a new name of another feature can change. A rename does not change a body, thus
//! a part with a large mesh must not be computed again for it (#4405).
use super::{PartFeatureDefinition, replay_boundary::feature_read_keys};
use crate::{
    feature::{
        AuthoredFeature, FeatureId, FeatureReadKey, FeatureSequence,
        surfacing_feature::SurfacingFeatureDefinition,
    },
    history::DocumentSnapshot,
};
use std::collections::{BTreeMap, BTreeSet};

type Part = FeatureSequence<PartFeatureDefinition>;
type Feature = AuthoredFeature<PartFeatureDefinition>;

/// The features with another name in the new sequence, and the old and the new names of them.
#[derive(Default)]
pub(super) struct RenamedFeatures<'a> {
    ids: BTreeSet<FeatureId>,
    names: BTreeSet<&'a str>,
}

impl<'a> RenamedFeatures<'a> {
    pub(super) fn between(old: &'a Part, new: &'a Part) -> Self {
        let before = old.features().iter().map(|it| (it.id(), it.name()));
        let before: BTreeMap<_, _> = before.collect();
        let mut renamed = Self::default();
        for feature in new.features() {
            let was = before.get(&feature.id()).copied();
            if let Some(was) = was.filter(|was| *was != feature.name()) {
                renamed.ids.insert(feature.id());
                renamed.names.extend([was, feature.name()]);
            }
        }
        renamed
    }

    pub(super) fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// Whether the result of `feature`, or the text of its defect, can have one of the names in it.
    pub(super) fn can_change(&self, document: &DocumentSnapshot, feature: &Feature) -> bool {
        if self.is_empty() {
            return false;
        }
        let by_name = match feature.definition() {
            PartFeatureDefinition::Surfacing(surface) => {
                self.is_in(surface) || self.is_before(document, feature.id()) && surface.is_reader()
            }
            other => !finds_features_by_identity(other),
        };
        by_name || self.is_read_by(document, feature)
    }

    /// A reference that has no identity finds its feature by the name.
    fn is_in(&self, surface: &SurfacingFeatureDefinition) -> bool {
        let mut references = surface.feature_references();
        let mut expressions = surface.input_refs().parameter_expressions.values();
        references.any(|name| self.names.contains(name))
            || expressions.any(|text| self.names.iter().any(|name| text.contains(name)))
    }

    /// A surface reads the newest body of its source, and the feature that made that body can be
    /// each one between the two.
    fn is_before(&self, document: &DocumentSnapshot, reader: FeatureId) -> bool {
        let features = document.work_geometry.features().iter();
        let mut earlier = features.map(|it| it.id()).take_while(|id| *id != reader);
        earlier.any(|id| self.ids.contains(&id))
    }

    fn is_read_by(&self, document: &DocumentSnapshot, feature: &Feature) -> bool {
        let Some(keys) = feature_read_keys(document, feature) else {
            return true;
        };
        let mut renamed = self.ids.iter().map(|id| FeatureReadKey::Feature(*id));
        renamed.any(|key| keys.contains(&key))
    }
}

/// The kinds that are known to have an identity in each reference to a feature. A kind that is
/// absent here is computed again after each rename.
fn finds_features_by_identity(definition: &PartFeatureDefinition) -> bool {
    makes_a_body(definition) || changes_a_body(definition)
}

fn makes_a_body(definition: &PartFeatureDefinition) -> bool {
    use PartFeatureDefinition as D;
    matches!(
        definition,
        D::SketchPrism(_)
            | D::SketchRevolve(_)
            | D::SketchLoft(_)
            | D::SketchSweep(_)
            | D::SketchCoil(_)
            | D::BoundaryPatch(_)
            | D::RuledSurface(_)
            | D::NonParametricBase(_)
            | D::Fixed(_)
            | D::Offset { .. }
    )
}

fn changes_a_body(definition: &PartFeatureDefinition) -> bool {
    use PartFeatureDefinition as D;
    matches!(
        definition,
        D::SketchRib(_)
            | D::SketchEmboss(_)
            | D::Fillet(_)
            | D::Chamfer(_)
            | D::Hole(_)
            | D::Shell(_)
            | D::Draft(_)
            | D::Combine(_)
            | D::Stitch(_)
            | D::ThickenOffset(_)
    )
}

#[cfg(test)]
#[path = "renamed_tests.rs"]
mod tests;
