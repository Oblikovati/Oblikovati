// SPDX-License-Identifier: GPL-2.0-only
//! Trimmed faces, and the edges that a trim made (#4405).

use super::cv_net::{CvNet, Place, distance};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::BSplineSurfaceDef, wire::BodyInfo};
use oblikovati_workspace::DocumentFiles;

/// tol:class-a-g0 - 0.01 mm in centimeters, as the surface tools use it.
const SAME_PLACE: f64 = 0.001;

/// A surface that is not trimmed has a corner of its face at each corner of its net.
fn is_cut(net: &CvNet, ends: &[Place]) -> bool {
    let [rows, columns] = net.size().map(|count| count - 1);
    let corners = [[0, 0], [0, columns], [rows, 0], [rows, columns]];
    let is_free = |corner: Place| ends.iter().all(|end| distance(*end, corner) > SAME_PLACE);
    corners.into_iter().any(|cell| is_free(net.place(cell)))
}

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
        Ok([spans, read.trimmed || self.is_cut_face(body, face)?])
    }

    /// The API tells that a NURBS face with one loop is not trimmed, thus its corners decide.
    fn is_cut_face(&mut self, body: &BodyInfo, face: &str) -> Result<bool, String> {
        let Some(net) = self.face_net(body, face)? else {
            return Ok(false);
        };
        let mut ends = Vec::new();
        for edge in edges_of(body) {
            let lines = self.outline_of(&edge)?;
            ends.extend([lines.first(), lines.last()].into_iter().flatten().copied());
        }
        Ok(is_cut(&net, &ends.concat()))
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

#[cfg(test)]
#[path = "trims_tests.rs"]
mod tests;
