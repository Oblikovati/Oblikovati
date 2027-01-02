// SPDX-License-Identifier: GPL-2.0-only
//! The lines that show a selected vertex, edge, or face of a form (#4405).
use super::{SubdCage, borders::face_edges};
use crate::{
    PartDocument,
    feature::{FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
};

type Lines = Vec<[[f64; 3]; 2]>;

impl PartDocument {
    /// The lines of `freeform/<id>/vertex|edge|face/<n>`, or of all edges for `freeform/<id>`. A
    /// vertex gives one line without length. None when the part has no such item.
    ///
    /// Example: `let edge = part.form_part_lines("freeform/2/edge/0");`
    pub(crate) fn form_part_lines(&self, item: &str) -> Option<Lines> {
        let mut words = item.strip_prefix("freeform/")?.splitn(2, '/');
        let cage = self.shown_cage(words.next()?.parse().ok()?)?;
        cage.part_lines(words.next())
    }

    fn shown_cage(&self, feature: u64) -> Option<SubdCage> {
        let id = FeatureId(feature);
        let found = self.features().get(id).ok()?;
        let PartFeatureDefinition::Surfacing(made) = found.definition() else {
            return self.edited_cage(feature).ok();
        };
        let made = made.resolve_with_snapshot(&self.to_eval_snapshot(), Some(id));
        let SurfacingOperation::SubdSurface {
            vertices, faces, ..
        } = made.ok()?
        else {
            return None;
        };
        SubdCage::new(vertices, faces).ok()
    }
}

impl SubdCage {
    fn part_lines(&self, part: Option<&str>) -> Option<Lines> {
        let ends = |edges: Vec<[usize; 2]>| -> Option<Lines> {
            let at = |vertex: usize| self.vertices.get(vertex).copied();
            let line = |[a, b]: [usize; 2]| Some([at(a)?, at(b)?]);
            edges.into_iter().map(line).collect()
        };
        let Some((kind, number)) = part.map(|part| part.split_once('/')).unwrap_or_default() else {
            let edges = || self.faces.iter().flat_map(|face| face_edges(face));
            return part.is_none().then(|| ends(edges().collect()))?;
        };
        let number: usize = number.parse().ok()?;
        match kind {
            "vertex" => ends(vec![[number; 2]]),
            "edge" => ends(self.edges_numbered(&[number]).ok()?),
            "face" => ends(face_edges(self.faces.get(number)?).collect()),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "part_lines_tests.rs"]
mod tests;
