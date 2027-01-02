// SPDX-License-Identifier: GPL-2.0-only
//! The objects of a part that can have an export status, in the order of the browser.

use crate::{
    PartDocument, eval::EvaluatedPart, feature::part::PartFeatureDefinition as Definition,
    features::PartFeatureSlice,
};
use oblikovati_foundation::DomainError;

/// The start of the key of a solid; its reference key follows.
pub(super) const SOLID: &str = "solid:";

/// Title, start of the object keys, and the status of an object that the user did not change.
pub(super) const CATEGORIES: [(&str, &str, bool); 10] = [
    ("Solid Bodies", SOLID, true),
    ("Surface Bodies", "surface:", false),
    ("Blocks", "block:", false),
    ("Sketches", "sketch:", false),
    ("3D Sketches", "sketch3d:", false),
    ("Composite Features", "composite:", false),
    ("Work Geometry", "work:", false),
    ("iMates", "imate:", false),
    ("Finishes", "finish:", false),
    ("Parameters", "parameter:", false),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ExportObject {
    pub(super) key: String,
    pub(super) name: String,
    pub(super) exported: bool,
}

pub(super) fn default_status(key: &str) -> Option<bool> {
    let mut categories = CATEGORIES.iter();
    let category = categories.find(|(_, start, _)| key.starts_with(start));
    category.map(|(_, _, standard)| *standard)
}

impl PartDocument {
    pub(super) fn exportable_objects(
        &self,
        evaluated: &EvaluatedPart,
    ) -> Result<Vec<ExportObject>, DomainError> {
        let objects = self
            .body_objects(evaluated)?
            .into_iter()
            .chain(self.sketch_objects())
            .chain(self.feature_objects())
            .chain(self.parameter_objects());
        Ok(objects
            .map(|(key, name)| self.with_status(key, name))
            .collect())
    }

    fn body_objects(
        &self,
        evaluated: &EvaluatedPart,
    ) -> Result<Vec<(String, String)>, DomainError> {
        let bodies = PartFeatureSlice::body_rows(self, evaluated)?;
        Ok(bodies
            .into_iter()
            .map(|body| {
                let start = if body.kind == "solid" {
                    SOLID
                } else {
                    "surface:"
                };
                (format!("{start}{}", body.key), body.name)
            })
            .collect())
    }

    fn parameter_objects(&self) -> impl Iterator<Item = (String, String)> {
        self.parameters().ids().iter().filter_map(|id| {
            let parameter = self.parameters().get(*id)?;
            Some((format!("parameter:{id}"), parameter.name.clone()))
        })
    }

    fn with_status(&self, key: String, name: String) -> ExportObject {
        let stored = self.export_objects().get(&key).copied();
        ExportObject {
            exported: stored.or(default_status(&key)).unwrap_or(false),
            key,
            name,
        }
    }

    fn sketch_objects(&self) -> impl Iterator<Item = (String, String)> {
        let blocks = self.sketches().block_definitions().iter();
        let blocks = blocks.map(|it| (format!("block:{}", it.name()), it.name().to_owned()));
        let flat = self.sketches().sketches().iter();
        let flat = flat.map(|it| (format!("sketch:{}", it.id().0), it.name().to_owned()));
        let spatial = self.sketches().spatial_sketches().iter();
        let spatial = (1..).zip(spatial).map(|(number, sketch)| {
            let name = sketch.name().map(str::to_owned);
            let name = name.unwrap_or_else(|| format!("3D Sketch{number}"));
            (format!("sketch3d:{}", sketch.id().0), name)
        });
        blocks.chain(flat).chain(spatial)
    }

    fn feature_objects(&self) -> impl Iterator<Item = (String, String)> {
        let features = self.features().features().iter();
        features.filter_map(|feature| {
            let start = match feature.definition() {
                Definition::CopyObject(_) => "composite:",
                Definition::IMate(_) => "imate:",
                Definition::Finish(_) => "finish:",
                other if !other.requires_plain_plane_metadata() => "work:",
                _ => return None,
            };
            let key = format!("{start}{}", feature.id().0);
            Some((key, feature.name().to_owned()))
        })
    }
}
