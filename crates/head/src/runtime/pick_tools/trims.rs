// SPDX-License-Identifier: GPL-2.0-only
//! Trimmed faces, and the edges that a trim made (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::BSplineSurfaceDef, wire::BodyInfo};
use oblikovati_workspace::DocumentFiles;

fn has_spans(surface: &BSplineSurfaceDef) -> bool {
    surface.poles_u > surface.degree_u + 1 || surface.poles_v > surface.degree_v + 1
}

fn edges_of(body: &BodyInfo) -> Vec<String> {
    let keys = body.edge_keys.iter().flatten();
    keys.map(|key| format!("edge:{key}")).collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Whether the surface of a face has more than one span, and whether the face is trimmed.
    pub(super) fn face_type(&mut self, body: &BodyInfo, face: &str) -> Result<[bool; 2], String> {
        let read = self.read_face(body, face)?;
        let spans = read.surface.b_spline.as_deref().is_some_and(has_spans);
        Ok([spans, read.trimmed])
    }

    /// The edges of a surface with one trimmed face. A shell has no segments, because its edges do
    /// not tell their face.
    pub(super) fn trim_segments(&mut self, body: &BodyInfo) -> Result<Vec<String>, String> {
        let Some([face]) = body.face_keys.as_deref() else {
            return Ok(Vec::new());
        };
        let [_, is_trimmed] = self.face_type(body, face)?;
        if is_trimmed {
            Ok(edges_of(body))
        } else {
            Ok(Vec::new())
        }
    }
}
