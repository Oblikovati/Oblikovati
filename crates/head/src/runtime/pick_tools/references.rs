// SPDX-License-Identifier: GPL-2.0-only
//! Pick Reference: the bodies that come from another file (#4405).

use super::{bodies::body_item, layers::on_same_layers};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::BodyInfo;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

/// The file of each feature that refers to one.
type ReferenceFiles = BTreeMap<u64, String>;

/// The items of the `bodies` that go together with a hit at a level of the panel. One file can be
/// in the part more than one time, and each of these is an alternative of the file.
fn at_level(
    level: &str,
    files: &ReferenceFiles,
    bodies: &[BodyInfo],
    hit: &[String],
) -> Vec<String> {
    let own = bodies.iter().filter(|body| hit.contains(&body_item(body)));
    let own: Vec<&BodyInfo> = own.collect();
    let goes_with = |body: &&BodyInfo| {
        own.iter().any(|hit| match level {
            "File" => files.get(&hit.feature_id) == files.get(&body.feature_id),
            "Alternative" => hit.feature_id == body.feature_id,
            _ => hit.key == body.key,
        })
    };
    bodies.iter().filter(goes_with).map(body_item).collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A feature without a link is a part of this document, thus it is not a reference.
    pub(super) fn reference_files(&self) -> ReferenceFiles {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let links = part.map(|part| part.document().derived_links());
        let links = links.unwrap_or_default().into_iter();
        links.map(|(feature, file)| (feature.0, file)).collect()
    }

    /// The hit of Pick Reference with all bodies of its level.
    pub(super) fn with_reference_level(&mut self, hit: Vec<String>) -> Result<Vec<String>, String> {
        let level = self.frame.pick_tools.options.level();
        let bodies = self.bodies_of(super::BodyKind::Reference)?;
        match level.as_str() {
            "Object" => self.with_groups(hit),
            "Layer" => Ok(on_same_layers(self.layers(), &bodies, &hit)),
            _ => {
                let files = self.reference_files();
                Ok(at_level(&level, &files, &bodies, &hit))
            }
        }
    }
}

#[cfg(test)]
#[path = "references_tests.rs"]
mod tests;
