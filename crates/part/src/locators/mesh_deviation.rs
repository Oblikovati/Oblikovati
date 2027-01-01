// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the deviation of a mesh from a surface (#4405).

use super::{
    Locator, LocatorAnchor,
    comb_density::with_density,
    deviation::{COMB, comb_lines, limits_reading},
    measurement::{LocatorReading, Resolved, wrong_items},
};
use crate::{
    eval::EvaluatedPart,
    kernel::{
        NamedSolid,
        body_queries::{
            decode_hex_key, hex_key,
            mesh_deviation::{
                mesh_deviation,
                mesh_vertices::{is_mesh, mesh_vertices},
            },
        },
    },
};
use martensite_tkbrep::topods::Shape;

impl EvaluatedPart {
    /// The mesh with the face `key`; an error when the body of the face is not a mesh.
    pub(super) fn mesh_anchor(&self, key: &str) -> Result<LocatorAnchor, String> {
        let body = self.body_of_face(key)?;
        if !is_mesh(body.native_shape(self.scope(), self.document_guid())?)? {
            return Err("The selected body is not a mesh".into());
        }
        let key = body.body_reference_key(self.scope(), self.document_guid())?;
        Ok(LocatorAnchor::Body(hex_key(key)))
    }

    /// The full body of the face with `key`.
    pub(super) fn body_anchor(&self, key: &str) -> Result<LocatorAnchor, String> {
        let body = self.body_of_face(key)?;
        let key = body.body_reference_key(self.scope(), self.document_guid())?;
        Ok(LocatorAnchor::Body(hex_key(key)))
    }

    pub(crate) fn body_of_face(&self, key: &str) -> Result<&NamedSolid, String> {
        let face = decode_hex_key(key)?;
        let has_face = |body: &&NamedSolid| {
            let keys = body.face_reference_keys(self.scope(), self.document_guid());
            keys.is_ok_and(|keys| keys.contains(&face))
        };
        let body = self.evaluation().ordered_bodies().find(has_face);
        body.ok_or_else(|| "the surface is not in the model now".into())
    }

    pub(super) fn locator_body(&self, key: &str) -> Result<Shape, String> {
        let is_wanted = |body: &&NamedSolid| {
            let own = body.body_reference_key(self.scope(), self.document_guid());
            own.is_ok_and(|own| hex_key(own) == key)
        };
        let body = self.evaluation().ordered_bodies().find(is_wanted);
        let body = body.ok_or("the mesh is not in the model now")?;
        Ok(body
            .native_shape(self.scope(), self.document_guid())?
            .clone())
    }

    pub(super) fn mesh_deviation_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let ends: Result<Vec<_>, _> = locator.anchors.iter().map(|it| self.resolve(it)).collect();
        let [Resolved::Body(mesh), Resolved::Face(face)] = &ends?[..] else {
            return Err(wrong_items(locator.kind, &locator.anchors));
        };
        let found = mesh_deviation(&mesh_vertices(mesh)?, face)?;
        let mut found = found.ok_or("No overlap: expected a mesh near the surface")?;
        // The comb has each corner of the mesh already.
        let all = found.comb.clone();
        found.comb = with_density(&locator.options, found.comb, |_| Ok(all))?;
        let mut reading = limits_reading(locator, &found);
        if locator.kind.shows(&locator.options, COMB) {
            reading.needles = comb_lines(&locator.options, &found.comb, None)?;
            reading.notes.push(format!("Needles: {}", found.comb.len()));
        }
        Ok(reading)
    }
}
