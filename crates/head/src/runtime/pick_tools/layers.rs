// SPDX-License-Identifier: GPL-2.0-only
//! Pick by Layer: one hit takes each body with faces on the layer of the clicked one (#4405).

use super::{BodyKind, Takes, bodies::body_item};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{BodyCollectionInfo, BodyInfo};
use oblikovati_workspace::DocumentFiles;

/// The place of the layer of `body` in `layers`. A body without a layer is on the default one.
fn layer_of(layers: &[BodyCollectionInfo], body: &BodyInfo) -> Option<usize> {
    let has_body = |layer: &BodyCollectionInfo| {
        let mut keys = layer.body_keys.iter().flatten();
        keys.any(|key| key.eq_ignore_ascii_case(&body.key))
    };
    layers.iter().position(has_body)
}

/// The items of the `bodies` that are on a layer of one of the `hit` items.
pub(super) fn on_same_layers(
    layers: &[BodyCollectionInfo],
    bodies: &[BodyInfo],
    hit: &[String],
) -> Vec<String> {
    let is_hit = |body: &&BodyInfo| hit.contains(&body_item(body));
    let wanted = bodies.iter().filter(is_hit);
    let wanted: Vec<_> = wanted.map(|body| layer_of(layers, body)).collect();
    let own = bodies
        .iter()
        .filter(|body| wanted.contains(&layer_of(layers, body)));
    own.map(body_item).collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The hit of Pick by Layer with the other bodies of its layers; the hit of another tool stays
    /// as it is. A locked layer gives nothing.
    pub(super) fn with_layers(&mut self, hit: Vec<String>) -> Result<Vec<String>, String> {
        if self.frame.pick_tools.takes() != Some(Takes::Bodies(BodyKind::Layer)) {
            return Ok(hit);
        }
        let mut bodies = self.bodies_of(BodyKind::Layer)?;
        self.leave_out_locked_layers(&mut bodies);
        Ok(on_same_layers(self.layers(), &bodies, &hit))
    }

    pub(super) fn layers(&self) -> &[BodyCollectionInfo] {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        part.map_or(&[][..], |part| part.document().collections())
    }

    pub(super) fn leave_out_locked_layers(&self, bodies: &mut Vec<BodyInfo>) {
        let layers = self.layers();
        bodies.retain(|body| layer_of(layers, body).is_none_or(|at| !layers[at].reference_lock));
    }
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
